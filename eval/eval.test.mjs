import assert from 'node:assert/strict';
import { after, before, describe, it } from 'node:test';
import { parseArgs, selectScenarios } from './cli.mjs';
import { compareToBaseline, formatMarkdownReport, summarizeRun } from './lib/report.mjs';
import { createMockLlmServer } from './mock-llm.mjs';
import { ALL_CREW_AGENTS, RELEASE_SMOKE_SCENARIOS, evaluateScenarioTurn } from './suites/release-smoke.mjs';
import { SORA_BENCHMARK_SCENARIOS, validateSoraArtifact } from './suites/sora-benchmark.mjs';

describe('release-smoke suite coverage & accuracy scoring', () => {
	it('covers every specialist agent in Nomi crew', () => {
		const covered = new Set(RELEASE_SMOKE_SCENARIOS.map((s) => s.agent));
		for (const agent of ALL_CREW_AGENTS) {
			assert.ok(covered.has(agent), `missing smoke scenario for agent "${agent}"`);
		}
	});

	it('computes weighted accuracy (0-100) and failures deterministically', () => {
		const perfect = evaluateScenarioTurn(
			{ reply: { content: 'Tercatat Rp 35.000', content_blocks: [] }, durationMs: 1200 },
			{ maxMs: 60_000, expectPattern: /35\.000/ },
		);
		assert.equal(perfect.accuracy, 100);
		assert.deepEqual(perfect.failures, []);

		const partial = evaluateScenarioTurn(
			{ reply: { content: 'Halo', content_blocks: [] }, durationMs: 1200 },
			{ maxMs: 60_000, expectPattern: /35\.000/ },
		);
		assert.equal(partial.accuracy, 75);
		assert.equal(partial.failures.length, 1);
	});
});

describe('sora benchmark suite & zero-weed validators', () => {
	it('exposes 6 fast prompts and 18 full prompts', () => {
		assert.equal(selectScenarios('sora-fast', null).length, 6);
		assert.equal(selectScenarios('sora-full', null).length, 18);
	});

	it('flags video hallucinations and placeholder slop', () => {
		const vid = SORA_BENCHMARK_SCENARIOS.find((s) => s.id === 'VID-01');
		const bad = validateSoraArtifact(vid, {
			preview: { version: 1 },
			content: '<div data-composition-id="main"><script>gsap.to()</script><template></template></div>',
		});
		assert.ok(bad.some((f) => f.includes('Zero-Weed Floor')));

		const ok = validateSoraArtifact(vid, {
			preview: { version: 1 },
			content: '<div data-composition-id="main" data-duration="12">Es Kopi Gula Aren Rp 34.000</div>',
		});
		assert.deepEqual(ok, []);
	});

	it('validates .pen JSON for design/asset artifacts', () => {
		const app = SORA_BENCHMARK_SCENARIOS.find((s) => s.id === 'APP-01');
		assert.ok(validateSoraArtifact(app, { preview: { version: 1 }, content: 'not json' }).length > 0);
		assert.deepEqual(
			validateSoraArtifact(app, {
				preview: { version: 1 },
				content: JSON.stringify({ version: '1.0', children: [{ type: 'frame', id: 'pos', name: 'POS' }] }),
			}),
			[],
		);
	});
});

describe('mock-llm OpenAI-compatible server', () => {
	let server;
	let baseUrl;

	before(async () => {
		const created = createMockLlmServer();
		server = created.server;
		await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
		const { port } = server.address();
		baseUrl = `http://127.0.0.1:${port}`;
	});

	after(() => server.close());

	it('emits structured tool_calls on first turn and final reply after tool result', async () => {
		const first = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-eval-mock',
				messages: [{ role: 'user', content: 'Catat pengeluaran kopi Rp 35.000' }],
				tools: [{ type: 'function', function: { name: 'record_expense', parameters: {} } }],
			}),
		}).then((r) => r.json());

		assert.equal(first.choices[0].finish_reason, 'tool_calls');
		assert.equal(first.choices[0].message.tool_calls[0].function.name, 'record_expense');

		const second = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-eval-mock',
				messages: [
					{ role: 'user', content: 'Catat pengeluaran kopi Rp 35.000' },
					{ role: 'tool', content: '{"ok":true}' },
				],
				tools: [{ type: 'function', function: { name: 'record_expense', parameters: {} } }],
			}),
		}).then((r) => r.json());

		assert.equal(second.choices[0].finish_reason, 'stop');
		assert.match(second.choices[0].message.content, /Rp 35\.000/);
	});

	it('streams SSE chunks when stream=true', async () => {
		const res = await fetch(`${baseUrl}/v1/chat/completions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'nomi-eval-mock',
				stream: true,
				messages: [{ role: 'user', content: 'Halo Nomi!' }],
			}),
		});
		const text = await res.text();
		assert.match(text, /data: \[DONE\]/);
		assert.match(text, /chat\.completion\.chunk/);
	});
});

describe('scorecard aggregation & before/after baseline comparison', () => {
	it('computes per-agent taskSuccess, accuracy, failureRate, tokensUsed, composite score, and regressions', () => {
		const baseline = summarizeRun({
			suite: 'release-smoke',
			mode: 'mock',
			model: 'nomi-eval-mock',
			startedAt: '2026-12-13T00:00:00Z',
			finishedAt: '2026-12-13T00:01:00Z',
			results: [
				{ id: 'SMOKE-MONEY', agent: 'money', passed: true, accuracy: 100, tokens: { prompt: 100, completion: 40, total: 140 }, durationMs: 400, failures: [] },
				{ id: 'SMOKE-DESIGN', agent: 'design', passed: true, accuracy: 100, tokens: { prompt: 120, completion: 60, total: 180 }, durationMs: 500, failures: [] },
			],
		});
		assert.equal(baseline.summary.score, 100);
		assert.equal(baseline.summary.taskSuccess, 1);
		assert.equal(baseline.summary.failureRate, 0);
		assert.equal(baseline.summary.tokensUsed.total, 320);
		assert.equal(baseline.byAgent.money.score, 100);

		const regressed = summarizeRun({
			suite: 'release-smoke',
			mode: 'mock',
			model: 'nomi-eval-mock',
			startedAt: '2026-12-13T01:00:00Z',
			finishedAt: '2026-12-13T01:02:00Z',
			results: [
				{ id: 'SMOKE-MONEY', agent: 'money', passed: true, accuracy: 100, tokens: { prompt: 250, completion: 100, total: 350 }, durationMs: 900, failures: [] },
				{ id: 'SMOKE-DESIGN', agent: 'design', passed: false, accuracy: 50, tokens: { prompt: 200, completion: 100, total: 300 }, durationMs: 1000, failures: ['empty reply'] },
			],
		});
		const diff = compareToBaseline(regressed, baseline);
		assert.ok(diff.regressions.length >= 4);
		assert.equal(diff.byAgent.design.deltaScore, -75);
		const md = formatMarkdownReport(regressed, diff);
		assert.match(md, /Per-Agent Scorecard/);
		assert.match(md, /Regressions Detected/);
	});

	it('parses CLI flags for targeted agent live benchmarks', () => {
		const opts = parseArgs(['--suite', 'sora-fast', '--mode', 'live', '--agent', 'design', '--replicates', '3', '--judge']);
		assert.equal(opts.suite, 'sora-fast');
		assert.equal(opts.mode, 'live');
		assert.equal(opts.agent, 'design');
		assert.equal(opts.replicates, 3);
		assert.equal(opts.judge, true);
	});
});
