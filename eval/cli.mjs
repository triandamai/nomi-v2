#!/usr/bin/env node
/**
 * Nomi Release-Gate & Agent Benchmark CLI.
 *
 * Examples:
 *   # Deterministic zero-cost run producing scores for all 12 agents
 *   node eval/cli.mjs --suite release-smoke --mode mock --save-baseline eval/baselines/baseline.json
 *
 *   # Compare after changes against saved baseline
 *   node eval/cli.mjs --suite release-smoke --mode mock --baseline eval/baselines/baseline.json --fail-on-regression
 *
 *   # Live LLM run for all 12 agents or targeted Sora tuning benchmark
 *   EVAL_LLM_API_KEY=... node eval/cli.mjs --suite sora-fast --mode live --provider openai --model gpt-5 --replicates 3 --judge
 */

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { NomiEvalClient } from './lib/client.mjs';
import { compareToBaseline, formatMarkdownReport, summarizeRun } from './lib/report.mjs';
import { RELEASE_SMOKE_SCENARIOS } from './suites/release-smoke.mjs';
import { runExamplesSuite, runJourneySuite } from './suites/journey.mjs';
import { SORA_BENCHMARK_SCENARIOS, judgeSoraArtifact, validateSoraArtifact } from './suites/sora-benchmark.mjs';

export function parseArgs(argv) {
	const opts = {
		suite: 'release-smoke',
		mode: 'mock',
		agent: null,
		replicates: 1,
		apiUrl: process.env.EVAL_API_URL || 'http://127.0.0.1:18080',
		provider: process.env.EVAL_LLM_PROVIDER || 'openai_compatible',
		model: process.env.EVAL_LLM_MODEL || '',
		baseUrl: process.env.EVAL_LLM_BASE_URL || '',
		apiKey: process.env.EVAL_LLM_API_KEY || '',
		mockLlmUrl: process.env.EVAL_MOCK_LLM_URL || 'http://mock-llm:4010',
		mockLlmStatsUrl: process.env.EVAL_MOCK_LLM_STATS_URL || 'http://127.0.0.1:4010/_stats',
		judge: false,
		judgeModel: process.env.EVAL_JUDGE_MODEL || 'gpt-4o-mini',
		judgeApiUrl: process.env.EVAL_JUDGE_API_URL || 'https://api.openai.com/v1',
		judgeApiKey: process.env.EVAL_JUDGE_API_KEY || process.env.EVAL_LLM_API_KEY || '',
		baseline: null,
		saveBaseline: null,
		failOnRegression: false,
		outDir: resolve('eval/results'),
	};

	for (let i = 0; i < argv.length; i++) {
		const arg = argv[i];
		const next = () => argv[++i];
		if (arg === '--suite') opts.suite = next();
		else if (arg === '--mode') opts.mode = next();
		else if (arg === '--agent') opts.agent = next();
		else if (arg === '--replicates') opts.replicates = Math.max(1, Number(next()) || 1);
		else if (arg === '--api-url') opts.apiUrl = next();
		else if (arg === '--provider') opts.provider = next();
		else if (arg === '--model') opts.model = next();
		else if (arg === '--base-url') opts.baseUrl = next();
		else if (arg === '--judge') opts.judge = true;
		else if (arg === '--judge-model') opts.judgeModel = next();
		else if (arg === '--baseline') opts.baseline = next();
		else if (arg === '--save-baseline' || arg === '--save') opts.saveBaseline = next();
		else if (arg === '--fail-on-regression') opts.failOnRegression = true;
		else if (arg === '--out') opts.outDir = resolve(next());
	}

	if (opts.mode === 'mock') {
		opts.provider = 'openai';
		opts.model = opts.model || 'nomi-eval-mock';
		opts.baseUrl = opts.mockLlmUrl;
		opts.apiKey = opts.apiKey || 'eval-mock-key';
	} else {
		opts.model = opts.model || 'gpt-4o-mini';
	}
	return opts;
}

export function selectScenarios(suite, agentFilter) {
	let scenarios;
	if (suite === 'release-smoke') scenarios = RELEASE_SMOKE_SCENARIOS;
	else if (suite === 'sora-fast') scenarios = SORA_BENCHMARK_SCENARIOS.filter((s) => s.fast);
	else if (suite === 'sora-full') scenarios = SORA_BENCHMARK_SCENARIOS;
	else throw new Error(`Unknown suite: ${suite} (expected release-smoke | sora-fast | sora-full)`);

	if (agentFilter) {
		const wanted = new Set(agentFilter.split(',').map((s) => s.trim().toLowerCase()).filter(Boolean));
		scenarios = scenarios.filter((s) => wanted.has(s.agent.toLowerCase()));
	}
	if (!scenarios.length) throw new Error(`No scenarios matched suite="${suite}" agent="${agentFilter}"`);
	return scenarios;
}

async function readTokenSnapshot(opts, client) {
	if (opts.mode === 'mock') {
		try {
			const res = await fetch(opts.mockLlmStatsUrl);
			if (res.ok) {
				const s = await res.json();
				const prompt = Number(s.promptTokens || 0);
				const completion = Number(s.completionTokens || 0);
				return { prompt, completion, total: prompt + completion };
			}
		} catch {}
		return { prompt: 0, completion: 0, total: 0 };
	}
	return client.getUsage().catch(() => ({ prompt: 0, completion: 0, total: 0 }));
}

function diffTokens(before, after) {
	const prompt = Math.max(0, (after?.prompt ?? 0) - (before?.prompt ?? 0));
	const completion = Math.max(0, (after?.completion ?? 0) - (before?.completion ?? 0));
	return { prompt, completion, total: prompt + completion };
}

const JOURNEYS = { journey: runJourneySuite, examples: runExamplesSuite };

async function run() {
	const opts = parseArgs(process.argv.slice(2));
	if (opts.mode === 'live' && !opts.apiKey) {
		throw new Error('EVAL_LLM_API_KEY is required in --mode live');
	}

	const scenarios = JOURNEYS[opts.suite] ? [] : selectScenarios(opts.suite, opts.agent);
	const client = new NomiEvalClient(opts.apiUrl);

	console.log(`Waiting for isolated Nomi backend at ${opts.apiUrl}...`);
	await client.waitForHealth();

	const runId = `${opts.suite}-${opts.mode}-${new Date().toISOString().replace(/[:.]/g, '-')}`;
	const startedAt = new Date().toISOString();

	const email = `eval-${Date.now()}@nomi.local`;
	const account = { email, password: 'EvalPassword123!' };
	await client.registerAdmin({ ...account, orgName: 'Nomi Release Eval' });
	await client.configureDefaultModel({
		label: `Eval (${opts.mode}: ${opts.model})`,
		provider: opts.provider,
		modelId: opts.model,
		apiKey: opts.apiKey,
		baseUrl: opts.baseUrl || null,
	});

	if (JOURNEYS[opts.suite]) {
		if (!(await JOURNEYS[opts.suite](client, opts, account))) process.exitCode = 1;
		return;
	}

	const results = [];
	const isSoraSuite = opts.suite.startsWith('sora-');

	for (const scenario of scenarios) {
		for (let rep = 1; rep <= opts.replicates; rep++) {
			const id = opts.replicates > 1 ? `${scenario.id}#${rep}` : scenario.id;
			const sessionId = await client.createSession();
			const tokensBefore = await readTokenSnapshot(opts, client);
			let passed = false;
			let durationMs = 0;
			let failures = [];
			let accuracy = 0;
			let judgeScore = null;
			let notes = '';

			try {
				const turn = await client.runTurn(sessionId, scenario.prompt, {
					timeoutMs: scenario.maxMs ? Math.max(scenario.maxMs, 120_000) : 240_000,
					autoApprove: true,
				});
				durationMs = turn.durationMs;

				if (isSoraSuite) {
					const studio = await client.getDesignStudio(sessionId).catch(() => null);
					const previews = Array.isArray(studio?.previews) ? studio.previews : [];
					const latest = previews.sort((a, b) => (b.version || 0) - (a.version || 0))[0] || null;
					const entryFile = scenario.kind === 'design' || scenario.kind === 'asset' ? 'canvas.pen' : 'index.html';
					const content = latest?.preview_token ? await client.fetchPreviewFile(latest.preview_token, entryFile) : '';
					failures = validateSoraArtifact(scenario, { preview: latest, content });
					accuracy = failures.length === 0 ? 100 : Math.max(0, 100 - failures.length * 35);
					if (opts.judge && content && opts.judgeApiKey) {
						const judged = await judgeSoraArtifact({
							scenario,
							content,
							apiUrl: opts.judgeApiUrl,
							apiKey: opts.judgeApiKey,
							model: opts.judgeModel,
						});
						judgeScore = judged.total;
						accuracy = Math.round((judged.total / 25) * 100);
						notes = judged.notes || '';
					}
				} else {
					const evaluated = scenario.evaluate(turn);
					failures = evaluated.failures;
					accuracy = evaluated.accuracy;
				}
				passed = failures.length === 0;
			} catch (err) {
				failures = [String(err?.message || err)];
				accuracy = 0;
				passed = false;
			}

			const tokensAfter = await readTokenSnapshot(opts, client);
			const tokens = diffTokens(tokensBefore, tokensAfter);

			console.log(
				`[${passed ? 'PASS' : 'FAIL'}] ${id} (${scenario.agent}) acc=${accuracy}/100 tokens=${tokens.total} ${durationMs}ms` +
					(judgeScore !== null ? ` rubric=${judgeScore}/25` : '') +
					(failures.length ? ` — ${failures.join('; ')}` : ''),
			);
			results.push({ id, scenarioId: scenario.id, replicate: rep, agent: scenario.agent, passed, accuracy, tokens, durationMs, judgeScore, failures, notes });
		}
	}

	const finishedAt = new Date().toISOString();
	const report = summarizeRun({ suite: opts.suite, mode: opts.mode, model: opts.model, results, startedAt, finishedAt });
	const baseline = opts.baseline ? JSON.parse(readFileSync(opts.baseline, 'utf8')) : null;
	const comparison = compareToBaseline(report, baseline);
	const markdown = formatMarkdownReport(report, comparison);

	mkdirSync(opts.outDir, { recursive: true });
	const jsonPath = join(opts.outDir, `${runId}.json`);
	const mdPath = join(opts.outDir, `${runId}.md`);
	writeFileSync(jsonPath, JSON.stringify({ report, comparison }, null, 2));
	writeFileSync(mdPath, markdown);

	if (opts.saveBaseline) {
		const baseJson = resolve(opts.saveBaseline);
		mkdirSync(dirname(baseJson), { recursive: true });
		writeFileSync(baseJson, JSON.stringify(report, null, 2));
		writeFileSync(baseJson.replace(/\.json$/i, '.md'), markdown);
	}
	if (process.env.GITHUB_STEP_SUMMARY) {
		writeFileSync(process.env.GITHUB_STEP_SUMMARY, markdown, { flag: 'a' });
	}

	console.log(`\nOverall Score: ${report.summary.score}/100 | Task Success: ${report.summary.passed}/${report.summary.total} | Tokens: ${report.summary.tokensUsed.total}`);
	console.log(`Report written to:\n  JSON: ${jsonPath}\n  MD:   ${mdPath}`);
	if (report.summary.failed > 0) {
		process.exitCode = 1;
	}
	if (opts.failOnRegression && comparison.regressions.length > 0) {
		console.error('Baseline regressions detected:', comparison.regressions);
		process.exitCode = 1;
	}
}

if (import.meta.url === `file://${process.argv[1]}`) {
	run().catch((err) => {
		console.error(err);
		process.exit(1);
	});
}
