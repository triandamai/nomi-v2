import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import {
	buildDisagreementSpotlight,
	buildRejectionCoachDigest,
	computeLeaderboard,
	loadAllVotes,
	recordVote,
	sanitizeExpertId,
	summarizeExpertsForGate,
} from './expert-votes.mjs';
import { evaluatePromotion } from './gate.mjs';

describe('sanitizeExpertId', () => {
	it('lowercases, trims, and replaces disallowed characters with dashes', () => {
		assert.equal(sanitizeExpertId('  Alice.Smith@Nomi.Design '), 'alice-smith-nomi-design');
		assert.equal(sanitizeExpertId('Mario_Prasetyo-01'), 'mario_prasetyo-01');
		assert.equal(sanitizeExpertId('  ../etc/passwd  '), '---etc-passwd');
	});

	it('rejects empty, whitespace-only, non-string, and punctuation-only IDs', () => {
		assert.throws(() => sanitizeExpertId(''));
		assert.throws(() => sanitizeExpertId('   '));
		assert.throws(() => sanitizeExpertId(null));
		assert.throws(() => sanitizeExpertId(undefined));
		assert.throws(() => sanitizeExpertId('...///'));
	});
});

describe('recordVote & loadAllVotes', () => {
	it('writes immutable JSONL vote events per sanitized expert and loads deterministically', () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-expert-votes-'));
		try {
			const e1 = recordVote(tmpDir, {
				expert_id: 'Alice.Lead',
				expert_role: 'design_director',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				scenario_id: 'APP-01',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
				reason_tags: ['hierarchy', 'typography_scale'],
				comment: 'Clearer KPI focal point.',
			});

			const e2 = recordVote(tmpDir, {
				expert_id: 'Bob Senior',
				mode: 'single_swipe',
				subject_type: 'reference',
				scenario_id: 'APP-02',
				candidate_id: 'ref-linear-01',
				verdict: 'super_like',
				reason_tags: ['spacing_rhythm'],
				comment: 'Crisp density.',
			});

			assert.ok(e1.event_id);
			assert.ok(e1.timestamp);
			assert.equal(e1.expert_id, 'alice-lead');
			assert.equal(e1.expert_role, 'design_director');
			assert.equal(Object.isFrozen(e1), true);
			assert.equal(Object.isFrozen(e1.reason_tags), true);

			assert.equal(
				fs.existsSync(path.join(tmpDir, 'alice-lead.votes.jsonl')),
				true,
			);
			assert.equal(
				fs.existsSync(path.join(tmpDir, 'bob-senior.votes.jsonl')),
				true,
			);

			fs.appendFileSync(path.join(tmpDir, 'alice-lead.votes.jsonl'), '\n   \n', 'utf8');

			const loaded = loadAllVotes(tmpDir);
			assert.equal(loaded.length, 2);
			assert.deepEqual(
				loaded.map((v) => v.event_id).sort(),
				[e1.event_id, e2.event_id].sort(),
			);
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});

	it('returns empty array when votesDir does not exist and rejects invalid vote inputs', () => {
		const missingDir = path.join(os.tmpdir(), `nonexistent-votes-${Date.now()}`);
		assert.deepEqual(loadAllVotes(missingDir), []);

		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-expert-invalid-'));
		try {
			assert.throws(() =>
				recordVote(tmpDir, {
					expert_id: 'alice',
					mode: 'invalid_mode',
					subject_type: 'sora_gen',
					verdict: 'approve',
					candidate_id: 'gen-001',
				}),
			);
			assert.throws(() =>
				recordVote(tmpDir, {
					expert_id: 'alice',
					mode: 'single_swipe',
					subject_type: 'invalid_subject',
					verdict: 'approve',
					candidate_id: 'gen-001',
				}),
			);
			assert.throws(() =>
				recordVote(tmpDir, {
					expert_id: 'alice',
					mode: 'pairwise',
					subject_type: 'sora_gen',
					verdict: 'left',
					winner_id: 'gen-001',
				}),
			);
			assert.throws(() =>
				recordVote(tmpDir, {
					expert_id: 'alice',
					mode: 'single_swipe',
					subject_type: 'sora_gen',
					verdict: 'approve',
				}),
			);
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});

	it('sorts loaded votes deterministically by (timestamp, event_id)', () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-expert-sort-'));
		try {
			const fileA = path.join(tmpDir, 'a.votes.jsonl');
			const fileB = path.join(tmpDir, 'b.votes.jsonl');
			fs.writeFileSync(
				fileA,
				[
					JSON.stringify({ event_id: 'id-z', timestamp: '2026-01-01T00:00:02.000Z' }),
					JSON.stringify({ event_id: 'id-b', timestamp: '2026-01-01T00:00:01.000Z' }),
				].join('\n') + '\n',
			);
			fs.writeFileSync(
				fileB,
				JSON.stringify({ event_id: 'id-a', timestamp: '2026-01-01T00:00:01.000Z' }) + '\n',
			);
			const loaded = loadAllVotes(tmpDir);
			assert.deepEqual(
				loaded.map((v) => v.event_id),
				['id-a', 'id-b', 'id-z'],
			);
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});

describe('computeLeaderboard (Glicko-2)', () => {
	it('computes Glicko-2 mu, phi, CI, win_rate, and Taste tiers for pairwise + single_swipe', () => {
		const votes = [
			{
				event_id: 'e1',
				timestamp: '2026-01-01T00:00:01.000Z',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
			},
			{
				event_id: 'e2',
				timestamp: '2026-01-01T00:00:02.000Z',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'right',
			},
			{
				event_id: 'e3',
				timestamp: '2026-01-01T00:00:03.000Z',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'tie',
			},
			{
				event_id: 'e4',
				timestamp: '2026-01-01T00:00:04.000Z',
				mode: 'single_swipe',
				subject_type: 'reference',
				candidate_id: 'ref-hero',
				verdict: 'super_like',
			},
			{
				event_id: 'e5',
				timestamp: '2026-01-01T00:00:05.000Z',
				mode: 'single_swipe',
				subject_type: 'reference',
				candidate_id: 'ref-hero',
				verdict: 'approve',
			},
			{
				event_id: 'e6',
				timestamp: '2026-01-01T00:00:06.000Z',
				mode: 'single_swipe',
				subject_type: 'reference',
				candidate_id: 'ref-bad',
				verdict: 'reject',
			},
			{
				event_id: 'e7',
				timestamp: '2026-01-01T00:00:07.000Z',
				mode: 'single_swipe',
				subject_type: 'reference',
				candidate_id: 'ref-bad',
				verdict: 'reject',
			},
		];

		const board = computeLeaderboard(votes);
		assert.equal(board.length, 4);

		const byId = new Map(board.map((row) => [row.id, row]));
		const cand = byId.get('gen-001');
		const base = byId.get('gen-000');
		const hero = byId.get('ref-hero');
		const bad = byId.get('ref-bad');

		assert.ok(cand.mu > 1580);
		assert.equal(cand.tier, 'strong');
		assert.equal(cand.wins, 2);
		assert.equal(cand.losses, 0);
		assert.equal(cand.ties, 1);
		assert.equal(cand.total_matches, 3);
		assert.ok(Math.abs(cand.win_rate - 2.5 / 3) < 1e-3);
		assert.equal(cand.ci_low, Math.round(cand.mu - 1.96 * cand.phi));
		assert.equal(cand.ci_high, Math.round(cand.mu + 1.96 * cand.phi));
		assert.ok(cand.phi < 350);

		assert.ok(base.mu < 1420);
		assert.equal(base.tier, 'discovery');
		assert.equal(base.wins, 0);
		assert.equal(base.losses, 2);
		assert.equal(base.ties, 1);

		assert.ok(hero.mu > 1580);
		assert.equal(hero.tier, 'strong');
		assert.equal(hero.super_likes, 1);
		assert.equal(hero.approvals, 1);
		assert.equal(hero.rejections, 0);
		assert.equal(hero.total_matches, 2);
		assert.equal(hero.win_rate, 1);

		assert.ok(bad.mu < 1420);
		assert.equal(bad.tier, 'discovery');
		assert.equal(bad.rejections, 2);
		assert.equal(bad.win_rate, 0);

		for (let i = 1; i < board.length; i++) {
			assert.ok(board[i - 1].mu >= board[i].mu);
		}
	});

	it('assigns good and related Taste tiers at threshold boundaries', () => {
		const votes = [
			{
				event_id: 's1',
				timestamp: '2026-01-01T00:00:01.000Z',
				mode: 'single_swipe',
				subject_type: 'sora_gen',
				candidate_id: 'single-super',
				verdict: 'super_like',
			},
			{
				event_id: 's2',
				timestamp: '2026-01-01T00:00:02.000Z',
				mode: 'single_swipe',
				subject_type: 'sora_gen',
				candidate_id: 'mid-related',
				verdict: 'reject',
			},
			{
				event_id: 's3',
				timestamp: '2026-01-01T00:00:03.000Z',
				mode: 'single_swipe',
				subject_type: 'sora_gen',
				candidate_id: 'mid-related',
				verdict: 'approve',
			},
		];
		const board = computeLeaderboard(votes);
		const byId = new Map(board.map((r) => [r.id, r]));

		assert.equal(byId.get('single-super').total_matches, 1);
		assert.equal(byId.get('single-super').tier, 'good');

		const mid = byId.get('mid-related');
		assert.ok(mid.mu >= 1420 && mid.mu < 1500, `expected mid-related mu in [1420,1500), got ${mid.mu}`);
		assert.equal(mid.tier, 'related');
	});
});

describe('buildRejectionCoachDigest', () => {
	it('aggregates reason tags from rejections and pairwise losses with coach hints', () => {
		const votes = [
			{
				mode: 'single_swipe',
				verdict: 'reject',
				candidate_id: 'gen-001',
				scenario_id: 'APP-01',
				reason_tags: ['contrast', 'custom_blur'],
			},
			{
				mode: 'pairwise',
				verdict: 'left',
				winner_id: 'gen-002',
				loser_id: 'gen-001',
				scenario_id: 'APP-02',
				reason_tags: ['contrast', 'typography_scale'],
			},
			{
				mode: 'single_swipe',
				verdict: 'approve',
				candidate_id: 'gen-002',
				scenario_id: 'APP-03',
				reason_tags: ['contrast'],
			},
		];

		const digest = buildRejectionCoachDigest(votes);
		assert.equal(digest[0].tag, 'contrast');
		assert.equal(digest[0].count, 2);
		assert.deepEqual(digest[0].affected_subjects, ['gen-001']);
		assert.deepEqual(digest[0].scenarios, ['APP-01', 'APP-02']);
		assert.ok(digest[0].hint.length > 10);

		const custom = digest.find((d) => d.tag === 'custom_blur');
		assert.ok(custom);
		assert.equal(custom.count, 1);
		assert.match(custom.hint, /custom_blur/);
	});
});

describe('buildDisagreementSpotlight', () => {
	it('surfaces scenarios where majority expert pairwise winner disagrees with LLM winner', () => {
		const votes = [
			{
				mode: 'pairwise',
				scenario_id: 'APP-01',
				winner_id: 'gen-000',
				loser_id: 'gen-001',
				verdict: 'left',
				reason_tags: ['color_slop'],
			},
			{
				mode: 'pairwise',
				scenario_id: 'APP-01',
				winner_id: 'gen-000',
				loser_id: 'gen-001',
				verdict: 'right',
				reason_tags: ['spacing_rhythm'],
			},
			{
				mode: 'pairwise',
				scenario_id: 'APP-01',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
				reason_tags: ['hierarchy'],
			},
			{
				mode: 'pairwise',
				scenario_id: 'DECK-01',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
				reason_tags: [],
			},
		];

		const llmResults = [
			{
				scenario_id: 'APP-01',
				candidate_id: 'gen-001',
				baseline_id: 'gen-000',
				winner_side: 'candidate',
			},
			{
				scenario_id: 'DECK-01',
				winner_id: 'gen-001',
			},
		];

		const spotlight = buildDisagreementSpotlight(votes, llmResults);
		assert.equal(spotlight.length, 1);
		assert.equal(spotlight[0].scenario_id, 'APP-01');
		assert.equal(spotlight[0].expert_winner, 'gen-000');
		assert.equal(spotlight[0].llm_winner, 'gen-001');
		assert.deepEqual(spotlight[0].reason_tags, ['color_slop', 'hierarchy', 'spacing_rhythm']);
		assert.ok(spotlight[0].expert_votes);
	});
});

describe('summarizeExpertsForGate & evaluatePromotion integration', () => {
	const basePromotionInput = () => ({
		baseline: { trainMean: 18.0, holdoutMean: 18.0, zeroDiagRate: 0.9, zeroWeedRate: 1.0 },
		candidate: { trainMean: 18.6, holdoutMean: 18.1, zeroDiagRate: 0.95, zeroWeedRate: 1.0, tokenRatio: 1.02 },
		blindSummary: { winRate: 0.7 },
		staticGatesOk: true,
		budget: { passed: true },
	});

	it('summarizes baseline and candidate Glicko-2 scores and enforces >= 3 votes', () => {
		const twoVotes = [
			{
				event_id: '1',
				timestamp: '2026-01-01T00:00:01Z',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
			},
			{
				event_id: '2',
				timestamp: '2026-01-01T00:00:02Z',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
			},
		];
		const underMin = summarizeExpertsForGate(twoVotes, 'gen-000', 'gen-001');
		assert.equal(underMin.totalVotes, 2);
		assert.equal(underMin.passed, false);
		assert.ok(underMin.candidate.mu > underMin.baseline.mu);

		const threeVotes = [
			...twoVotes,
			{
				event_id: '3',
				timestamp: '2026-01-01T00:00:03Z',
				mode: 'pairwise',
				subject_type: 'sora_gen',
				winner_id: 'gen-001',
				loser_id: 'gen-000',
				verdict: 'left',
			},
		];
		const passing = summarizeExpertsForGate(threeVotes, 'gen-000', 'gen-001');
		assert.equal(passing.totalVotes, 3);
		assert.equal(passing.passed, true);
		assert.equal(passing.baseline.matches, 3);
		assert.equal(passing.candidate.matches, 3);
	});

	it('extends evaluatePromotion with Tier-1 team expert check while preserving legacy behavior when omitted', () => {
		const legacy = evaluatePromotion(basePromotionInput());
		assert.equal(legacy.decision, 'KEEP');
		assert.deepEqual(Object.keys(legacy.checks), [
			'staticGates',
			'zeroRegression',
			'trainOrBlindUplift',
			'holdoutNonRegression',
			'budgetAndTokens',
		]);

		const withPassExperts = evaluatePromotion({
			...basePromotionInput(),
			expertSummary: {
				baseline: { id: 'gen-000', mu: 1410, phi: 210, matches: 3 },
				candidate: { id: 'gen-001', mu: 1590, phi: 210, matches: 3 },
				totalVotes: 3,
			},
		});
		assert.equal(withPassExperts.decision, 'KEEP');
		assert.equal(withPassExperts.checks.teamExperts, true);

		const withTooFewVotes = evaluatePromotion({
			...basePromotionInput(),
			expertSummary: {
				baseline: { id: 'gen-000', mu: 1450, phi: 250, matches: 2 },
				candidate: { id: 'gen-001', mu: 1550, phi: 250, matches: 2 },
				totalVotes: 2,
			},
		});
		assert.equal(withTooFewVotes.decision, 'REVERT');
		assert.equal(withTooFewVotes.checks.teamExperts, false);

		const withLowerMu = evaluatePromotion({
			...basePromotionInput(),
			expertSummary: {
				baseline: { id: 'gen-000', mu: 1540, phi: 200, matches: 4 },
				candidate: { id: 'gen-001', mu: 1460, phi: 200, matches: 4 },
				totalVotes: 4,
			},
		});
		assert.equal(withLowerMu.decision, 'REVERT');
		assert.equal(withLowerMu.checks.teamExperts, false);
	});
});
