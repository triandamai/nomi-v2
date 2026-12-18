import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { SORA_BENCHMARK_SCENARIOS } from '../suites/sora-benchmark.mjs';
import {
	appendExperimentLog,
	buildBlindPairs,
	evaluatePromotion,
	measureBudget,
	renderLedgerMarkdown,
	unblindVotes,
} from './gate.mjs';
import {
	cleanupCandidateWorktree,
	createCandidateWorktree,
	diffCandidateWorktree,
	resolveWorktreePath,
	validateGenId,
} from './worktree.mjs';

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(THIS_DIR, '../..');

describe('sora-lab corpus integrity', () => {
	it('contains 20 unique scenarios split 10 train / 10 holdout across all modalities', () => {
		const corpusPath = path.join(THIS_DIR, 'corpus.json');
		const corpus = JSON.parse(fs.readFileSync(corpusPath, 'utf8'));

		assert.ok(Array.isArray(corpus), 'corpus.json must be an array');
		assert.equal(corpus.length, 20);

		const train = corpus.filter((s) => s.split === 'train');
		const holdout = corpus.filter((s) => s.split === 'holdout');
		assert.equal(train.length, 10);
		assert.equal(holdout.length, 10);

		const ids = new Set();
		const modalities = new Set();
		for (const entry of corpus) {
			assert.equal(typeof entry.id, 'string');
			assert.ok(entry.id.length > 0);
			assert.equal(ids.has(entry.id), false, `duplicate scenario id: ${entry.id}`);
			ids.add(entry.id);

			assert.ok(['train', 'holdout'].includes(entry.split), `invalid split on ${entry.id}`);
			assert.equal(typeof entry.modality, 'string');
			modalities.add(entry.modality);

			assert.equal(typeof entry.vertical, 'string');
			assert.ok(entry.vertical.length > 0, `missing vertical on ${entry.id}`);

			assert.equal(typeof entry.prompt, 'string');
			assert.ok(entry.prompt.length > 20, `prompt too short on ${entry.id}`);

			assert.ok(Array.isArray(entry.expected_skills) && entry.expected_skills.length > 0, `missing expected_skills on ${entry.id}`);
		}

		for (const requiredModality of ['design', 'deck', 'video', 'asset', 'handoff']) {
			assert.ok(modalities.has(requiredModality), `missing modality: ${requiredModality}`);
		}
	});

	it('includes all 18 canonical prompts verbatim plus REA-01 and HANDOFF-01', () => {
		const corpus = JSON.parse(fs.readFileSync(path.join(THIS_DIR, 'corpus.json'), 'utf8'));
		const byId = new Map(corpus.map((s) => [s.id, s]));

		for (const canonical of SORA_BENCHMARK_SCENARIOS) {
			const entry = byId.get(canonical.id);
			assert.ok(entry, `missing canonical scenario ${canonical.id}`);
			assert.equal(entry.prompt, canonical.prompt, `prompt mismatch for ${canonical.id}`);
			assert.equal(entry.modality, canonical.kind, `modality mismatch for ${canonical.id}`);
		}

		const rea = byId.get('REA-01');
		assert.ok(rea, 'missing REA-01');
		assert.equal(rea.modality, 'design');
		assert.match(rea.prompt, /stripe/i);
		assert.match(rea.prompt, /browse_reference/);
		assert.ok(rea.expected_skills.includes('reverse-engineer-web'));

		const handoff = byId.get('HANDOFF-01');
		assert.ok(handoff, 'missing HANDOFF-01');
		assert.equal(handoff.modality, 'handoff');
		assert.match(handoff.prompt, /scan_build_adherence/);
		assert.match(handoff.prompt, /Package|handoff/i);
		assert.ok(handoff.expected_skills.includes('components-handoff'));
	});
});

describe('measureBudget', () => {
	it('passes on the real repository root', () => {
		const result = measureBudget(REPO_ROOT);
		assert.equal(result.passed, true, `expected real repo budget to pass, got failures: ${result.failures.join('; ')}`);
		assert.ok(result.libraryTotalBytes > 0 && result.libraryTotalBytes <= 800_000);
		assert.ok(result.libraryMaxFileBytes > 0 && result.libraryMaxFileBytes <= 16_000);
		assert.ok(result.designBytes > 0 && result.designBytes <= 2_500);
	});

	it('fails on synthetic over-budget directories', () => {
		const tmpRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-budget-'));
		try {
			const libDir = path.join(tmpRoot, 'backend/crates/nomi-agent-design/library/taste');
			const agentDir = path.join(tmpRoot, 'backend/crates/nomi-soul/seed/agents');
			fs.mkdirSync(libDir, { recursive: true });
			fs.mkdirSync(agentDir, { recursive: true });

			fs.writeFileSync(path.join(libDir, 'oversized.md'), 'x'.repeat(16_001));
			for (let i = 0; i < 55; i++) {
				fs.writeFileSync(path.join(libDir, `chunk-${i}.md`), 'y'.repeat(15_000));
			}
			fs.writeFileSync(
				path.join(agentDir, 'design.md'),
				`---\nid: agents/design\nname: Sora\ngroup: agents\n---\n\n${'z'.repeat(2_501)}`,
			);

			const result = measureBudget(tmpRoot);
			assert.equal(result.passed, false);
			assert.ok(result.libraryMaxFileBytes > 16_000);
			assert.ok(result.libraryTotalBytes > 800_000);
			assert.ok(result.designBytes > 2_500);
			assert.ok(result.failures.length >= 3);
		} finally {
			fs.rmSync(tmpRoot, { recursive: true, force: true });
		}
	});
});

describe('buildBlindPairs & unblindVotes', () => {
	const baselineRun = {
		genId: 'gen-000',
		results: [
			{
				scenarioId: 'APP-01',
				modality: 'design',
				prompt: 'Kopi Teduh POS',
				artifactPath: '.sora-lab/runs/gen-000/APP-01/preview.png',
				content: '{"children":[{"id":"baseline-root"}]}',
				meta: { genId: 'gen-000', role: 'baseline' },
			},
			{
				scenarioId: 'APP-02',
				modality: 'design',
				prompt: 'Layar SaaS',
				artifactPath: '.sora-lab/runs/baseline/APP-02/preview.png',
				content: '{"children":[{"id":"app-02"}]}',
				meta: { label: 'baseline' },
			},
			{
				scenarioId: 'DECK-01',
				modality: 'deck',
				prompt: 'KirimCepat Pitch',
				artifactPath: '.sora-lab/runs/gen-000/DECK-01/deck.html',
				content: '<div>slide</div>',
			},
		],
	};

	const candidateRun = {
		genId: 'gen-001',
		results: [
			{
				scenarioId: 'APP-01',
				modality: 'design',
				prompt: 'Kopi Teduh POS',
				artifactPath: '.sora-lab/runs/gen-001/APP-01/preview.png',
				content: '{"children":[{"id":"cand-root"}]}',
				meta: { genId: 'gen-001', role: 'candidate' },
			},
			{
				scenarioId: 'APP-02',
				modality: 'design',
				prompt: 'Layar SaaS',
				artifactPath: '.sora-lab/runs/candidate/APP-02/preview.png',
				content: '{"children":[{"id":"app-02-v2"}]}',
				meta: { label: 'candidate' },
			},
			{
				scenarioId: 'DECK-01',
				modality: 'deck',
				prompt: 'KirimCepat Pitch',
				artifactPath: '.sora-lab/runs/gen-001/DECK-01/deck.html',
				content: '<div>slide v2</div>',
			},
		],
	};

	it('shuffles deterministically with seed and strips generation labels from blind packet', () => {
		const pack1 = buildBlindPairs(baselineRun, candidateRun, 1337);
		const pack2 = buildBlindPairs(baselineRun, candidateRun, 1337);
		assert.deepEqual(pack1, pack2);

		assert.equal(pack1.pairs.length, 3);
		const serialized = JSON.stringify(pack1.pairs);
		assert.equal(/gen-000|gen-001|baseline|candidate/i.test(serialized), false, 'blind packet leaked generation identity');
	});

	it('recovers accurate winRate and axis deltas on unblinding', () => {
		const { pairs, revealKey } = buildBlindPairs(baselineRun, candidateRun, 2026);

		const votes = pairs.map((pair, idx) => {
			const mapping = revealKey.pairs[pair.pairId];
			const candidateSide = mapping.A === 'candidate' ? 'A' : 'B';
			const baselineSide = candidateSide === 'A' ? 'B' : 'A';
			const winner = idx < 2 ? candidateSide : baselineSide;
			return {
				pairId: pair.pairId,
				winner,
				axes: {
					[candidateSide]: { hierarchy: 5, color: 4, typography: 5, authenticity: 4, modernity: 5 },
					[baselineSide]: { hierarchy: 3, color: 4, typography: 3, authenticity: 4, modernity: 4 },
				},
			};
		});

		const summary = unblindVotes(votes, revealKey);
		assert.equal(summary.totalPairs, 3);
		assert.equal(summary.candidateWins, 2);
		assert.equal(summary.baselineWins, 1);
		assert.equal(summary.ties, 0);
		assert.ok(Math.abs(summary.winRate - 2 / 3) < 1e-6);
		assert.equal(summary.axisDeltas.hierarchy, 2);
		assert.equal(summary.axisDeltas.color, 0);
		assert.equal(summary.axisDeltas.typography, 2);
		assert.equal(summary.axisDeltas.authenticity, 0);
		assert.equal(summary.axisDeltas.modernity, 1);
	});
});

describe('evaluatePromotion (5 strict Keep-or-Revert rules)', () => {
	const baseInput = () => ({
		baseline: { trainMean: 18.0, holdoutMean: 18.0, zeroDiagRate: 0.9, zeroWeedRate: 1.0 },
		candidate: { trainMean: 18.6, holdoutMean: 18.1, zeroDiagRate: 0.95, zeroWeedRate: 1.0, tokenRatio: 1.02 },
		blindSummary: { winRate: 0.7 },
		staticGatesOk: true,
		budget: { passed: true },
	});

	it('returns KEEP when all 5 rules pass', () => {
		const res = evaluatePromotion(baseInput());
		assert.equal(res.decision, 'KEEP');
		assert.equal(res.passed, true);
		assert.deepEqual(res.reasons, []);
	});

	it('supports passing rule 3 via blind winRate >= 0.65 even when train uplift < 0.5', () => {
		const input = baseInput();
		input.candidate.trainMean = 18.2;
		input.blindSummary = { winRate: 0.65 };
		const res = evaluatePromotion(input);
		assert.equal(res.decision, 'KEEP');
	});

	it('rejects when staticGatesOk is false (Rule 1)', () => {
		const input = baseInput();
		input.staticGatesOk = false;
		const res = evaluatePromotion(input);
		assert.equal(res.decision, 'REVERT');
		assert.equal(res.passed, false);
	});

	it('rejects zeroDiagRate or zeroWeedRate regression (Rule 2)', () => {
		const input1 = baseInput();
		input1.candidate.zeroDiagRate = 0.89;
		assert.equal(evaluatePromotion(input1).decision, 'REVERT');

		const input2 = baseInput();
		input2.candidate.zeroWeedRate = 0.95;
		assert.equal(evaluatePromotion(input2).decision, 'REVERT');
	});

	it('rejects when neither train uplift >= 0.5 nor blind winRate >= 0.65 holds (Rule 3)', () => {
		const input = baseInput();
		input.candidate.trainMean = 18.4;
		input.blindSummary = { winRate: 0.6 };
		assert.equal(evaluatePromotion(input).decision, 'REVERT');
	});

	it('rejects overfitting when holdout drops by > 0.2 even if train improves strongly (Rule 4)', () => {
		const input = baseInput();
		input.candidate.trainMean = 22.0;
		input.candidate.holdoutMean = 17.75;
		const res = evaluatePromotion(input);
		assert.equal(res.decision, 'REVERT');
		assert.ok(res.reasons.some((r) => /holdout/i.test(r)));
	});

	it('rejects budget failure or tokenRatio > 1.10 (Rule 5)', () => {
		const input1 = baseInput();
		input1.budget = { passed: false, failures: ['design.md over 2500'] };
		assert.equal(evaluatePromotion(input1).decision, 'REVERT');

		const input2 = baseInput();
		input2.candidate.tokenRatio = 1.11;
		assert.equal(evaluatePromotion(input2).decision, 'REVERT');
	});

	it('appends experiment JSONL entries and renders markdown ledger', () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-log-'));
		try {
			const logPath = path.join(tmpDir, 'experiments.jsonl');
			const e1 = appendExperimentLog(logPath, {
				genId: 'gen-001',
				decision: 'KEEP',
				trainMean: 18.6,
				trainDelta: 0.6,
				holdoutMean: 18.1,
				holdoutDelta: 0.1,
				winRate: 0.7,
				tokenRatio: 1.02,
			});
			const e2 = appendExperimentLog(logPath, {
				genId: 'gen-002',
				decision: 'REVERT',
				trainMean: 20.0,
				trainDelta: 2.0,
				holdoutMean: 17.5,
				holdoutDelta: -0.5,
				winRate: 0.4,
				tokenRatio: 1.05,
			});
			const lines = fs.readFileSync(logPath, 'utf8').trim().split('\n');
			assert.equal(lines.length, 2);

			const md = renderLedgerMarkdown([e1, e2]);
			assert.match(md, /gen-001/);
			assert.match(md, /KEEP/);
			assert.match(md, /gen-002/);
			assert.match(md, /REVERT/);
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});

describe('validateGenId & resolveWorktreePath', () => {
	it('accepts valid genIds and rejects traversal, spaces, empty, and uppercase', () => {
		assert.equal(validateGenId('gen-001'), true);
		assert.equal(validateGenId('gen-002-typo'), true);

		assert.equal(validateGenId('../etc'), false);
		assert.equal(validateGenId('gen 001'), false);
		assert.equal(validateGenId(''), false);
		assert.equal(validateGenId('GEN-001'), false);
		assert.equal(validateGenId('Gen-001'), false);
		assert.equal(validateGenId('gen/001'), false);
		assert.equal(validateGenId('-gen-001'), false);
	});

	it('resolves worktree path strictly inside <repoRoot>/.sora-lab/worktrees/<genId>', () => {
		const resolved = resolveWorktreePath(REPO_ROOT, 'gen-001');
		assert.equal(resolved, path.join(REPO_ROOT, '.sora-lab', 'worktrees', 'gen-001'));
		assert.throws(() => resolveWorktreePath(REPO_ROOT, '../etc'));
		assert.throws(() => resolveWorktreePath(REPO_ROOT, 'GEN-001'));
	});

	it('creates, diffs, and cleans up an isolated candidate worktree', () => {
		const tmpRepo = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-wt-'));
		try {
			execFileSync('git', ['init'], { cwd: tmpRepo, stdio: 'ignore' });
			execFileSync('git', ['config', 'user.email', 'test@nomi.local'], { cwd: tmpRepo, stdio: 'ignore' });
			execFileSync('git', ['config', 'user.name', 'Test'], { cwd: tmpRepo, stdio: 'ignore' });
			fs.writeFileSync(path.join(tmpRepo, 'README.md'), 'init\n');
			execFileSync('git', ['add', 'README.md'], { cwd: tmpRepo, stdio: 'ignore' });
			execFileSync('git', ['commit', '-m', 'init'], { cwd: tmpRepo, stdio: 'ignore' });

			const created = createCandidateWorktree(tmpRepo, 'gen-001');
			assert.equal(created.worktreePath, path.join(tmpRepo, '.sora-lab', 'worktrees', 'gen-001'));
			assert.ok(fs.existsSync(created.worktreePath));

			fs.writeFileSync(path.join(created.worktreePath, 'README.md'), 'updated\n');
			const diffRes = diffCandidateWorktree(tmpRepo, 'gen-001');
			assert.match(diffRes.diff, /\+updated/);
			assert.ok(diffRes.changedFiles.includes('README.md'));

			const cleaned = cleanupCandidateWorktree(tmpRepo, 'gen-001');
			assert.equal(cleaned.removed, true);
			assert.equal(fs.existsSync(created.worktreePath), false);
		} finally {
			fs.rmSync(tmpRepo, { recursive: true, force: true });
		}
	});
});

describe('curated-global-lessons & CLI smoke', () => {
	it('initializes curated-global-lessons.json with version 1 and empty lessons array', () => {
		const lessons = JSON.parse(fs.readFileSync(path.join(THIS_DIR, 'curated-global-lessons.json'), 'utf8'));
		assert.deepEqual(lessons, { version: 1, lessons: [] });
	});

	it('supports corpus, budget, blind-pack, decide, and mcp-config subcommands', () => {
		const cliPath = path.join(THIS_DIR, 'cli.mjs');
		const nodeBin = process.execPath;

		const trainJson = JSON.parse(execFileSync(nodeBin, [cliPath, 'corpus', '--split', 'train', '--json'], { encoding: 'utf8' }));
		assert.equal(trainJson.length, 10);

		const fastJson = JSON.parse(execFileSync(nodeBin, [cliPath, 'corpus', '--split', 'fast', '--json'], { encoding: 'utf8' }));
		assert.equal(fastJson.length, 6);

		const mcpJson = JSON.parse(execFileSync(nodeBin, [cliPath, 'mcp-config', '--json'], { encoding: 'utf8' }));
		assert.equal(mcpJson.config.mcpServers['nomi-sora-lab'].command, path.join(REPO_ROOT, 'backend/target/debug/sora-lab'));
		assert.deepEqual(mcpJson.config.mcpServers['nomi-sora-lab'].args, ['mcp']);
		assert.match(mcpJson.agyCommand, /agy mcp add/);
		assert.match(mcpJson.agyCommand, /backend\/target\/debug\/sora-lab mcp/);

		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-lab-cli-'));
		try {
			const baseFile = path.join(tmpDir, 'base.json');
			const candFile = path.join(tmpDir, 'cand.json');
			const packDir = path.join(tmpDir, 'blind');
			const decideFile = path.join(tmpDir, 'decide.json');

			fs.writeFileSync(
				baseFile,
				JSON.stringify({ genId: 'gen-000', results: [{ scenarioId: 'APP-01', modality: 'design', artifactPath: 'a.png' }] }),
			);
			fs.writeFileSync(
				candFile,
				JSON.stringify({ genId: 'gen-001', results: [{ scenarioId: 'APP-01', modality: 'design', artifactPath: 'b.png' }] }),
			);

			execFileSync(nodeBin, [cliPath, 'blind-pack', '--baseline', baseFile, '--candidate', candFile, '--out', packDir, '--seed', '7']);
			const pairs = JSON.parse(fs.readFileSync(path.join(packDir, 'pairs.json'), 'utf8'));
			assert.equal(pairs.pairs.length, 1);
			assert.equal(/gen-000|gen-001|baseline|candidate/i.test(JSON.stringify(pairs)), false);

			fs.writeFileSync(
				decideFile,
				JSON.stringify({
					baseline: { trainMean: 18.0, holdoutMean: 18.0, zeroDiagRate: 0.9, zeroWeedRate: 1.0 },
					candidate: { trainMean: 18.7, holdoutMean: 18.0, zeroDiagRate: 0.95, zeroWeedRate: 1.0, tokenRatio: 1.0 },
					blindSummary: { winRate: 0.7 },
					staticGatesOk: true,
				}),
			);
			const decision = JSON.parse(execFileSync(nodeBin, [cliPath, 'decide', '--input', decideFile], { encoding: 'utf8' }));
			assert.equal(decision.decision, 'KEEP');
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});
