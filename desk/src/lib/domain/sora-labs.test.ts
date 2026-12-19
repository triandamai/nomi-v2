import { describe, expect, it } from 'vitest';
import {
	buildGolden10DeckFromData,
	buildHumanVsAiDisagreements,
	buildPairwiseDeckFromData,
	buildRejectionCoach,
	buildSingleDeckFromData,
	COACH_HINTS,
	computeGlickoLeaderboard,
	detectImageMime,
	isLightHex,
	isSafeSlug,
	normalizeIncomingVote,
	sanitizeExpertId,
	SORA_REJECTION_TAGS,
	type SoraReferenceSummary,
	type SoraVoteEvent,
} from './sora-labs';

function makeVote(overrides: Partial<SoraVoteEvent> & Pick<SoraVoteEvent, 'event_id'>): SoraVoteEvent {
	return {
		voter_user_id: 1,
		expert_id: 'mario',
		expert_name: 'Mario',
		expert_role: 'founder',
		vote_source: 'human_expert',
		mode: 'pairwise',
		subject_type: 'reference',
		scenario_id: 'golden10',
		pair_id: null,
		winner_id: null,
		loser_id: null,
		candidate_id: null,
		verdict: 'left',
		reason_tags: [],
		comment: '',
		voted_at: '2026-12-19T00:00:00.000Z',
		...overrides,
	};
}

function makeRef(slug: string, overrides: Partial<SoraReferenceSummary> = {}): SoraReferenceSummary {
	return {
		id: `ref:${slug}`,
		slug,
		name: slug.replace(/-/g, ' '),
		title: slug.replace(/-/g, ' '),
		source_url: `https://example.com/${slug}`,
		vertical: 'fintech',
		tier: 'gold',
		mode: 'dark',
		summary: 'Clean editorial layout',
		best_for: 'SaaS dashboards',
		ground_hex: '#0b0f14',
		surface_hex: '#141a22',
		ink_hex: '#f5f7fa',
		accent_hex: '#10b981',
		tags: ['minimal', 'editorial'],
		hero_image_url: `/api/sora-labs/media/${slug}?v=deadbeef`,
		is_golden: false,
		updated_at: '2026-12-19T00:00:00.000Z',
		...overrides,
	};
}

describe('constants', () => {
	it('exports rejection tags and matching coach hints', () => {
		expect(SORA_REJECTION_TAGS).toContain('typography_scale');
		expect(SORA_REJECTION_TAGS).toContain('mobile_fit');
		expect(SORA_REJECTION_TAGS.length).toBe(8);
		for (const tag of SORA_REJECTION_TAGS) {
			expect(typeof COACH_HINTS[tag]).toBe('string');
			expect(COACH_HINTS[tag].length).toBeGreaterThan(10);
		}
	});
});

describe('sanitizeExpertId', () => {
	it('normalizes names and emails into safe lowercase identifiers', () => {
		expect(sanitizeExpertId('  Mario.Prasetyo ')).toBe('mario-prasetyo');
		expect(sanitizeExpertId('trian_dev')).toBe('trian_dev');
		expect(sanitizeExpertId('User+1')).toBe('user-1');
	});

	it('rejects empty or punctuation-only values', () => {
		expect(() => sanitizeExpertId('')).toThrow();
		expect(() => sanitizeExpertId('   ')).toThrow();
		expect(() => sanitizeExpertId('---')).toThrow();
	});
});

describe('isSafeSlug', () => {
	it('allows valid lowercase slugs and rejects path traversal or uppercase', () => {
		expect(isSafeSlug('linear-app')).toBe(true);
		expect(isSafeSlug('stripe_2026')).toBe(true);
		expect(isSafeSlug('a')).toBe(true);
		expect(isSafeSlug('')).toBe(false);
		expect(isSafeSlug('../etc')).toBe(false);
		expect(isSafeSlug('Upper-Case')).toBe(false);
		expect(isSafeSlug('-leading-dash')).toBe(false);
		expect(isSafeSlug('a'.repeat(122))).toBe(false);
	});
});

describe('isLightHex', () => {
	it('classifies light and dark hex colors by relative luminance', () => {
		expect(isLightHex('#ffffff')).toBe(true);
		expect(isLightHex('#fff')).toBe(true);
		expect(isLightHex('#f4f4f5')).toBe(true);
		expect(isLightHex('#0a0a0b')).toBe(false);
		expect(isLightHex('#111')).toBe(false);
		expect(isLightHex(null)).toBe(false);
		expect(isLightHex('not-a-color')).toBe(false);
	});
});

describe('detectImageMime', () => {
	it('detects WebP, PNG, and JPEG from magic bytes', () => {
		const webp = new Uint8Array([0x52, 0x49, 0x46, 0x46, 0x1a, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50]);
		const png = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x00]);
		const jpg = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, 0x4a, 0x46, 0x49, 0x46, 0x00, 0x01]);
		const bad = new Uint8Array([0x3c, 0x73, 0x76, 0x67, 0x20, 0x78, 0x6d, 0x6c, 0x6e, 0x73, 0x3d, 0x22]);

		expect(detectImageMime(webp)).toBe('image/webp');
		expect(detectImageMime(png)).toBe('image/png');
		expect(detectImageMime(jpg)).toBe('image/jpeg');
		expect(detectImageMime(bad)).toBeNull();
		expect(detectImageMime(new Uint8Array([0x89, 0x50]))).toBeNull();
	});
});

describe('computeGlickoLeaderboard', () => {
	it('ranks pairwise winners above losers and computes confidence intervals', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({
				event_id: 'v1',
				mode: 'pairwise',
				winner_id: 'ref:alpha',
				loser_id: 'ref:beta',
				verdict: 'left',
				voted_at: '2026-12-19T00:00:01.000Z',
			}),
			makeVote({
				event_id: 'v2',
				mode: 'pairwise',
				winner_id: 'ref:alpha',
				loser_id: 'ref:beta',
				verdict: 'right',
				voted_at: '2026-12-19T00:00:02.000Z',
			}),
			makeVote({
				event_id: 'v3',
				mode: 'pairwise',
				winner_id: 'ref:alpha',
				loser_id: 'ref:gamma',
				verdict: 'tie',
				voted_at: '2026-12-19T00:00:03.000Z',
			}),
		];

		const rows = computeGlickoLeaderboard(votes);
		expect(rows).toHaveLength(3);
		expect(rows[0].id).toBe('ref:alpha');
		expect(rows[0].mu).toBeGreaterThan(1500);
		expect(rows[0].wins).toBe(2);
		expect(rows[0].ties).toBe(1);
		expect(rows[0].total_matches).toBe(3);
		expect(rows[0].ci_low).toBeLessThan(rows[0].mu);
		expect(rows[0].ci_high).toBeGreaterThan(rows[0].mu);

		const beta = rows.find((r) => r.id === 'ref:beta')!;
		expect(beta.mu).toBeLessThan(1500);
		expect(beta.losses).toBe(2);
		expect(beta.win_rate).toBe(0);
	});

	it('handles single_swipe super_like, approve, and reject verdicts', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({ event_id: 's1', mode: 'single_swipe', candidate_id: 'ref:star', verdict: 'super_like' }),
			makeVote({ event_id: 's2', mode: 'single_swipe', candidate_id: 'ref:ok', verdict: 'approve' }),
			makeVote({ event_id: 's3', mode: 'single_swipe', candidate_id: 'ref:bad', verdict: 'reject' }),
		];

		const rows = computeGlickoLeaderboard(votes);
		const byId = new Map(rows.map((r) => [r.id, r]));
		expect(byId.get('ref:star')!.mu).toBeGreaterThan(byId.get('ref:ok')!.mu);
		expect(byId.get('ref:ok')!.mu).toBeGreaterThan(byId.get('ref:bad')!.mu);
		expect(byId.get('ref:star')!.super_likes).toBe(1);
		expect(byId.get('ref:ok')!.approvals).toBe(1);
		expect(byId.get('ref:bad')!.rejections).toBe(1);
	});
});

describe('buildRejectionCoach', () => {
	it('aggregates reason tags from rejections and pairwise losses only', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({
				event_id: '1',
				mode: 'single_swipe',
				candidate_id: 'ref:a',
				verdict: 'reject',
				scenario_id: 's1',
				reason_tags: ['color_slop', 'contrast'],
			}),
			makeVote({
				event_id: '2',
				mode: 'pairwise',
				winner_id: 'ref:b',
				loser_id: 'ref:a',
				verdict: 'left',
				scenario_id: 's2',
				reason_tags: ['color_slop', 'custom_issue'],
			}),
			makeVote({
				event_id: '3',
				mode: 'pairwise',
				winner_id: 'ref:b',
				loser_id: 'ref:c',
				verdict: 'tie',
				reason_tags: ['spacing_rhythm'],
			}),
			makeVote({
				event_id: '4',
				mode: 'single_swipe',
				candidate_id: 'ref:d',
				verdict: 'approve',
				reason_tags: ['hierarchy'],
			}),
		];

		const coach = buildRejectionCoach(votes);
		expect(coach.map((c) => c.tag)).toEqual(['color_slop', 'contrast', 'custom_issue']);
		expect(coach[0].count).toBe(2);
		expect(coach[0].share).toBeCloseTo(0.5, 4);
		expect(coach[0].affected_subjects).toEqual(['ref:a']);
		expect(coach[0].scenarios).toEqual(['s1', 's2']);
		expect(coach[0].hint).toBe(COACH_HINTS.color_slop);
		expect(coach[2].hint).toContain('custom_issue');
	});
});

describe('buildHumanVsAiDisagreements', () => {
	it('detects majority human expert disagreements against ai_judge votes', () => {
		const votes: SoraVoteEvent[] = [
			makeVote({
				event_id: 'h1',
				vote_source: 'human_expert',
				expert_id: 'mario',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:human-fav',
				loser_id: 'ref:ai-fav',
				verdict: 'left',
				reason_tags: ['hierarchy'],
			}),
			makeVote({
				event_id: 'h2',
				vote_source: 'human_expert',
				expert_id: 'trian',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:human-fav',
				loser_id: 'ref:ai-fav',
				verdict: 'left',
			}),
			makeVote({
				event_id: 'h3',
				vote_source: 'human_expert',
				expert_id: 'brama',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:ai-fav',
				loser_id: 'ref:human-fav',
				verdict: 'right',
			}),
			makeVote({
				event_id: 'ai1',
				vote_source: 'ai_judge',
				expert_id: 'forensic',
				pair_id: 'p1',
				scenario_id: 'sc1',
				winner_id: 'ref:ai-fav',
				loser_id: 'ref:human-fav',
				verdict: 'right',
			}),
			makeVote({
				event_id: 'h4',
				vote_source: 'human_expert',
				expert_id: 'mario',
				pair_id: 'p2',
				scenario_id: 'sc2',
				winner_id: 'ref:same',
				loser_id: 'ref:other',
				verdict: 'left',
			}),
			makeVote({
				event_id: 'ai2',
				vote_source: 'ai_judge',
				expert_id: 'forensic',
				pair_id: 'p2',
				scenario_id: 'sc2',
				winner_id: 'ref:same',
				loser_id: 'ref:other',
				verdict: 'left',
			}),
		];

		const items = buildHumanVsAiDisagreements(votes);
		expect(items).toHaveLength(1);
		expect(items[0].expert_winner).toBe('ref:human-fav');
		expect(items[0].llm_winner).toBe('ref:ai-fav');
		expect(items[0].expert_votes.winner_votes).toBe(2);
		expect(items[0].top_reasons).toEqual(['hierarchy']);
	});
});

describe('normalizeIncomingVote', () => {
	const actor = {
		userId: 7,
		expertId: 'mario',
		expertName: 'Mario',
		expertRole: 'admin',
		voteSource: 'human_expert' as const,
	};

	it('normalizes duel/prefer_left aliases and overrides spoofed actor fields', () => {
		const event = normalizeIncomingVote(
			{
				mode: 'duel',
				verdict: 'prefer_left',
				left_id: 'ref:alpha',
				right_id: 'ref:beta',
				pair_id: 'koth-alpha-vs-beta',
				scenario_id: 'golden10',
				expert_id: 'spoofed',
				vote_source: 'ai_judge',
				reason_tags: ['contrast', 'contrast', '  '],
				comment: 'Better typography',
			},
			actor,
		);

		expect(event.mode).toBe('pairwise');
		expect(event.verdict).toBe('left');
		expect(event.winner_id).toBe('ref:alpha');
		expect(event.loser_id).toBe('ref:beta');
		expect(event.pair_id).toBe('koth-alpha-vs-beta');
		expect(event.expert_id).toBe('mario');
		expect(event.vote_source).toBe('human_expert');
		expect(event.voter_user_id).toBe(7);
		expect(event.reason_tags).toEqual(['contrast']);
		expect(event.event_id.length).toBeGreaterThan(8);
	});

	it('normalizes triage/target_id single swipe payloads', () => {
		const event = normalizeIncomingVote(
			{
				mode: 'triage',
				verdict: 'super_like',
				target_id: 'ref:linear',
			},
			actor,
		);
		expect(event.mode).toBe('single_swipe');
		expect(event.candidate_id).toBe('ref:linear');
		expect(event.verdict).toBe('super_like');
	});

	it('throws on invalid vote payloads', () => {
		expect(() => normalizeIncomingVote({ mode: 'pairwise', verdict: 'left' }, actor)).toThrow();
		expect(() => normalizeIncomingVote({ mode: 'single_swipe', candidate_id: 'ref:a', verdict: 'tie' }, actor)).toThrow();
	});
});

describe('deck builders', () => {
	const refs = [makeRef('alpha'), makeRef('beta'), makeRef('gamma')];

	it('builds golden10 deck with KOTH pairs and respects votedPairKeys/reset', () => {
		const empty = buildGolden10DeckFromData(null, refs, new Set(), false);
		expect(empty.has_tournament).toBe(false);
		expect(empty.pairs).toHaveLength(0);

		const tournament = {
			golden_winners: [
				{ rank: 1, slug: 'alpha', title: 'Alpha', score: 9.4 },
				{ rank: 2, slug: 'beta', title: 'Beta', score: 9.1 },
				{ rank: 3, slug: 'gamma', title: 'Gamma', score: 8.8 },
			],
		};
		const voted = new Set(['koth-alpha-vs-beta']);
		const filtered = buildGolden10DeckFromData(tournament, refs, voted, false);
		expect(filtered.has_tournament).toBe(true);
		expect(filtered.cards).toHaveLength(3);
		expect(filtered.pairs).toHaveLength(1);
		expect(filtered.pairs[0].right.slug).toBe('gamma');
		expect(filtered.champion?.slug).toBe('alpha');

		const resetDeck = buildGolden10DeckFromData(tournament, refs, voted, true);
		expect(resetDeck.pairs).toHaveLength(2);
	});

	it('builds pairwise deck skipping already voted pairs', () => {
		const voted = new Set(['ref:alpha||ref:beta']);
		const deck = buildPairwiseDeckFromData(refs, voted, 10);
		expect(deck.mode).toBe('pairwise');
		expect(deck.pairs).toHaveLength(2);
		expect(deck.remaining).toBe(2);
	});

	it('builds single deck skipping already voted candidates', () => {
		const voted = new Set(['ref:alpha']);
		const deck = buildSingleDeckFromData(refs, voted, 10);
		expect(deck.mode).toBe('single');
		expect(deck.cards.map((c) => c.slug)).toEqual(['beta', 'gamma']);
		expect(deck.remaining).toBe(2);
	});
});
