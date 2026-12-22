#!/usr/bin/env node
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import readline from 'node:readline';
import { fileURLToPath } from 'node:url';
import {
	buildRejectionCoachDigest,
	computeLeaderboard,
	loadAllVotes,
	recordVote,
} from './expert-votes.mjs';
import { buildBlindPairs, evaluatePromotion, measureBudget } from './gate.mjs';
import { createSoraLabsServer } from './server.mjs';
import { loginToPortal, pullFromPortal, pushToPortal, resolvePortalAuth } from './sync.mjs';
import { runJudgeCalibrationTest, runTournament } from './tournament.mjs';
import { cleanupCandidateWorktree, createCandidateWorktree, diffCandidateWorktree } from './worktree.mjs';

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_REPO_ROOT = path.resolve(THIS_DIR, '../..');

function parseFlags(argv) {
	const positional = [];
	const flags = {};
	for (let i = 0; i < argv.length; i++) {
		const token = argv[i];
		if (token.startsWith('--')) {
			const eqIdx = token.indexOf('=');
			if (eqIdx !== -1) {
				const key = token.slice(2, eqIdx);
				const val = token.slice(eqIdx + 1);
				appendFlag(flags, key, val);
			} else {
				const key = token.slice(2);
				const next = argv[i + 1];
				if (next !== undefined && !next.startsWith('--')) {
					appendFlag(flags, key, next);
					i += 1;
				} else {
					flags[key] = true;
				}
			}
		} else {
			positional.push(token);
		}
	}
	return { positional, flags };
}

function appendFlag(flags, key, val) {
	if (key === 'captures-dir' && flags[key] !== undefined && flags[key] !== true) {
		flags[key] = Array.isArray(flags[key]) ? [...flags[key], val] : [flags[key], val];
		return;
	}
	flags[key] = val;
}

function readJson(filePath) {
	return JSON.parse(fs.readFileSync(path.resolve(filePath), 'utf8'));
}

function cmdCorpus(flags) {
	const corpus = readJson(path.join(THIS_DIR, 'corpus.json'));
	const split = flags.split ? String(flags.split) : null;
	let filtered = corpus;
	if (split === 'train' || split === 'holdout') {
		filtered = corpus.filter((item) => item.split === split);
	} else if (split === 'fast') {
		filtered = corpus.filter((item) => item.fast === true);
	} else if (split !== null) {
		throw new Error(`Invalid --split "${split}" (expected train, holdout, or fast)`);
	}

	if (flags.json) {
		console.log(JSON.stringify(filtered, null, 2));
		return 0;
	}

	console.log(`Sora Lab Corpus (${filtered.length} scenario(s))`);
	for (const s of filtered) {
		const tag = s.fast ? ' [FAST]' : '';
		console.log(`- ${s.id} (${s.split} | ${s.modality} | ${s.vertical})${tag}: ${s.expected_skills.join(', ')}`);
	}
	return 0;
}

function cmdBudget(flags) {
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const report = measureBudget(root);
	if (flags.json) {
		console.log(JSON.stringify(report, null, 2));
		return report.passed ? 0 : 1;
	}

	console.log(`Sora Budget Check (${report.passed ? 'PASS' : 'FAIL'})`);
	console.log(`- Library files: ${report.libraryFileCount}`);
	console.log(`- Library total: ${report.libraryTotalBytes} / ${report.libraryTotalLimit} bytes`);
	console.log(
		`- Library max file: ${report.libraryMaxFileBytes} / ${report.libraryFileLimit} bytes (${report.libraryMaxFilePath ?? 'none'})`,
	);
	console.log(
		`- design.md core: ${report.designBytes} / ${report.designLimit} bytes (raw: ${report.designRawBytes} bytes)`,
	);
	if (report.failures.length > 0) {
		console.log('Failures:');
		for (const f of report.failures) {
			console.log(`  * ${f}`);
		}
	}
	return report.passed ? 0 : 1;
}

function cmdBlindPack(flags) {
	if (!flags.baseline || !flags.candidate || !flags.out) {
		throw new Error('blind-pack requires --baseline FILE --candidate FILE --out DIR');
	}
	const baselineRun = readJson(String(flags.baseline));
	const candidateRun = readJson(String(flags.candidate));
	const seed = flags.seed !== undefined ? Number(flags.seed) : 42;
	if (!Number.isFinite(seed)) {
		throw new Error(`Invalid --seed "${flags.seed}"`);
	}

	const outDir = path.resolve(String(flags.out));
	fs.mkdirSync(outDir, { recursive: true });

	const { pairs, revealKey } = buildBlindPairs(baselineRun, candidateRun, seed);
	const pairsPath = path.join(outDir, 'pairs.json');
	const revealPath = path.join(outDir, 'reveal-key.json');

	fs.writeFileSync(pairsPath, `${JSON.stringify({ seed, pairs }, null, 2)}\n`, 'utf8');
	fs.writeFileSync(revealPath, `${JSON.stringify(revealKey, null, 2)}\n`, 'utf8');

	console.log(JSON.stringify({ pairCount: pairs.length, seed, pairsPath, revealPath }, null, 2));
	return 0;
}

function cmdDecide(flags) {
	if (!flags.input) {
		throw new Error('decide requires --input FILE');
	}
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const payload = readJson(String(flags.input));
	const budget = payload.budget ?? measureBudget(root);
	const result = evaluatePromotion({
		baseline: payload.baseline,
		candidate: payload.candidate,
		blindSummary: payload.blindSummary ?? null,
		staticGatesOk: payload.staticGatesOk,
		budget,
	});
	console.log(JSON.stringify(result, null, 2));
	return 0;
}

function cmdWorktree(positional, flags) {
	const action = positional[1];
	const genId = positional[2];
	if (!action || !genId) {
		throw new Error('Usage: worktree <create|diff|clean> <genId>');
	}
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;

	if (action === 'create') {
		const res = createCandidateWorktree(root, genId, {
			ref: flags.ref ? String(flags.ref) : 'HEAD',
		});
		console.log(JSON.stringify(res, null, 2));
		return 0;
	}
	if (action === 'diff') {
		const res = diffCandidateWorktree(root, genId, {
			baseRef: flags.base ? String(flags.base) : 'HEAD',
		});
		console.log(JSON.stringify(res, null, 2));
		return 0;
	}
	if (action === 'clean') {
		const res = cleanupCandidateWorktree(root, genId);
		console.log(JSON.stringify(res, null, 2));
		return 0;
	}
	throw new Error(`Unknown worktree action "${action}" (expected create, diff, or clean)`);
}

function cmdMcpConfig(flags) {
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const binPath = path.join(root, 'backend/target/debug/sora-lab');
	const config = {
		mcpServers: {
			'nomi-sora-lab': {
				command: binPath,
				args: ['mcp'],
			},
		},
	};
	const agyCommand = `agy mcp add nomi-sora-lab -- ${binPath} mcp`;

	if (flags.json) {
		console.log(JSON.stringify({ config, agyCommand }, null, 2));
		return 0;
	}

	console.log('Antigravity MCP Config:');
	console.log(JSON.stringify(config, null, 2));
	console.log('\nCLI Registration:');
	console.log(agyCommand);
	return 0;
}

function resolveVotesDir(flags) {
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	return flags['votes-dir'] ? path.resolve(String(flags['votes-dir'])) : path.join(root, '.sora-lab/votes');
}

function parseReasonTagsFlag(raw, fallback) {
	if (raw === undefined) return fallback;
	if (Array.isArray(raw)) return raw;
	const str = String(raw).trim();
	if (!str) return [];
	if (str.startsWith('[')) {
		return JSON.parse(str);
	}
	return str.split(',').map((s) => s.trim()).filter(Boolean);
}

function cmdVotes(positional, flags) {
	const action = positional[1];
	const votesDir = resolveVotesDir(flags);

	if (action === 'record') {
		const base = flags.input ? readJson(String(flags.input)) : {};
		const candidateId = flags['candidate-id'] ?? flags.candidate ?? base.candidate_id;
		const voteInput = {
			expert_id: flags['expert-id'] ?? flags.expert ?? base.expert_id,
			expert_role: flags['expert-role'] ?? flags.role ?? base.expert_role,
			mode: flags.mode ?? base.mode ?? (candidateId ? 'single_swipe' : 'pairwise'),
			subject_type: flags['subject-type'] ?? flags.subject ?? base.subject_type,
			scenario_id: flags['scenario-id'] ?? flags.scenario ?? base.scenario_id,
			winner_id: flags['winner-id'] ?? flags.winner ?? base.winner_id,
			loser_id: flags['loser-id'] ?? flags.loser ?? base.loser_id,
			candidate_id: candidateId,
			verdict: flags.verdict ?? base.verdict,
			reason_tags: parseReasonTagsFlag(flags['reason-tags'] ?? flags.tags, base.reason_tags),
			comment: flags.comment ?? base.comment,
		};
		const event = recordVote(votesDir, voteInput);
		if (flags.json) {
			console.log(JSON.stringify(event, null, 2));
		} else {
			console.log(`Recorded ${event.mode} vote (${event.verdict}) by ${event.expert_id} -> ${event.event_id}`);
		}
		return 0;
	}

	if (action === 'leaderboard') {
		const votes = loadAllVotes(votesDir);
		const rankings = computeLeaderboard(votes);
		if (flags.json) {
			console.log(JSON.stringify(rankings, null, 2));
			return 0;
		}
		console.log(`Sora Taste Leaderboard (${rankings.length} subjects, ${votes.length} votes)`);
		for (const row of rankings) {
			console.log(
				`- ${row.id} [${row.tier}] mu=${row.mu} phi=${row.phi} (${row.total_matches} matches, win_rate=${row.win_rate})`,
			);
		}
		return 0;
	}

	if (action === 'coach') {
		const votes = loadAllVotes(votesDir);
		const digest = buildRejectionCoachDigest(votes);
		if (flags.json) {
			console.log(JSON.stringify(digest, null, 2));
			return 0;
		}
		console.log(`Rejection Coach Digest (${digest.length} recurring tag(s))`);
		for (const item of digest) {
			console.log(`- ${item.tag} (${item.count}x, subjects: ${item.affected_subjects.join(', ')}): ${item.hint}`);
		}
		return 0;
	}

	throw new Error('Usage: votes <record|leaderboard|coach> [--votes-dir DIR] [--json]');
}

function parseCaptureDirsFlag(raw) {
	if (!raw || raw === true) return [];
	const values = Array.isArray(raw) ? raw : [raw];
	const dirs = [];
	for (const val of values) {
		for (const part of String(val).split(',')) {
			const trimmed = part.trim();
			if (trimmed) dirs.push(trimmed);
		}
	}
	return dirs;
}

/**
 * Builds normalized server options from CLI flags for `createSoraLabsServer`.
 */
export function buildServerOptions(flags = {}) {
	const root = flags.root
		? path.resolve(String(flags.root))
		: flags['repo-root']
			? path.resolve(String(flags['repo-root']))
			: DEFAULT_REPO_ROOT;

	let port = 4310;
	if (flags.port !== undefined) {
		const parsed = Number(flags.port);
		if (!Number.isInteger(parsed) || parsed < 0 || parsed > 65535) {
			throw new Error(`Invalid --port "${flags.port}"`);
		}
		port = parsed;
	}

	const host = flags.host && flags.host !== true
		? String(flags.host)
		: flags.lan
			? '0.0.0.0'
			: '127.0.0.1';

	const pin = flags.pin && flags.pin !== true ? String(flags.pin) : null;
	const captureDirs = parseCaptureDirsFlag(flags['captures-dir']);

	const opts = {
		repoRoot: root,
		port,
		host,
		pin,
		captureDirs,
	};
	if (flags['votes-dir'] && flags['votes-dir'] !== true) {
		opts.votesDir = path.resolve(String(flags['votes-dir']));
	}
	if (flags['references-dir'] && flags['references-dir'] !== true) {
		opts.referencesDir = path.resolve(String(flags['references-dir']));
	}
	if (flags['runs-dir'] && flags['runs-dir'] !== true) {
		opts.runsDir = path.resolve(String(flags['runs-dir']));
	}
	return opts;
}

function cmdServer(flags) {
	const opts = buildServerOptions(flags);
	const daemon = createSoraLabsServer(opts);
	return new Promise((resolve, reject) => {
		const shutdown = async () => {
			await daemon.close();
			resolve(0);
		};
		process.once('SIGINT', shutdown);
		process.once('SIGTERM', shutdown);

		daemon.listen(opts.port, opts.host).then(({ port, host, url }) => {
			console.log(`Sora Labs daemon listening on http://${host}:${port} (${url})`);
			if (opts.pin) {
				console.log('LAN PIN authentication enabled (Authorization: Bearer <pin> or x-sora-pin)');
			}
		}, reject);
	});
}

function runNodeScript(scriptPath, args, cwd = DEFAULT_REPO_ROOT) {
	return new Promise((resolve, reject) => {
		const child = spawn(process.execPath, [scriptPath, ...args], {
			cwd,
			stdio: 'inherit',
		});
		child.on('error', reject);
		child.on('close', (code) => resolve(code ?? 1));
	});
}

/**
 * Builds forwarded CLI argument lists for `extract` (crawl then synth).
 */
export function buildExtractArgs(flags = {}) {
	if (!flags.url || flags.url === true || !flags.out || flags.out === true) {
		throw new Error('extract requires --url <url> --out <dir> [--llm-url URL] [--offline]');
	}
	const outDir = path.resolve(String(flags.out));
	const crawlArgs = ['--url', String(flags.url), '--out', outDir];
	if (flags['allow-local']) crawlArgs.push('--allow-local');
	if (flags['timeout-ms'] && flags['timeout-ms'] !== true) {
		crawlArgs.push('--timeout-ms', String(flags['timeout-ms']));
	}

	const synthArgs = ['--raw', path.join(outDir, 'raw-dom.json'), '--out', outDir];
	if (!flags.offline && flags['llm-url'] && flags['llm-url'] !== true) {
		synthArgs.push('--llm-url', String(flags['llm-url']));
	}
	for (const key of ['slug', 'archetype', 'vertical', 'best-for']) {
		if (flags[key] && flags[key] !== true) {
			synthArgs.push(`--${key}`, String(flags[key]));
		}
	}
	return { outDir, crawlArgs, synthArgs };
}

async function cmdExtract(flags) {
	const { crawlArgs, synthArgs } = buildExtractArgs(flags);
	const crawlScript = path.join(DEFAULT_REPO_ROOT, 'scripts/taste_extract_crawl.mjs');
	const synthScript = path.join(DEFAULT_REPO_ROOT, 'scripts/taste_extract_synth.mjs');

	const crawlCode = await runNodeScript(crawlScript, crawlArgs);
	if (crawlCode !== 0) return crawlCode;
	return runNodeScript(synthScript, synthArgs);
}

/**
 * Builds forwarded CLI arguments for `verify` (`scripts/taste_verify.mjs`).
 */
export function buildVerifyArgs(flags = {}) {
	if (!flags.reference || flags.reference === true || !flags.candidate || flags.candidate === true) {
		throw new Error('verify requires --reference <path|url> --candidate <path|url> [--mode clone|inspired_layout] [--out FILE] [--llm-url URL]');
	}
	const args = ['--reference', String(flags.reference), '--candidate', String(flags.candidate)];
	if (flags.mode && flags.mode !== true) args.push('--mode', String(flags.mode));
	if (flags.out && flags.out !== true) args.push('--out', String(flags.out));
	if (flags['llm-url'] && flags['llm-url'] !== true) args.push('--llm-url', String(flags['llm-url']));
	if (flags['allow-local']) args.push('--allow-local');
	return args;
}

function cmdVerify(flags) {
	const args = buildVerifyArgs(flags);
	const verifyScript = path.join(DEFAULT_REPO_ROOT, 'scripts/taste_verify.mjs');
	return runNodeScript(verifyScript, args);
}

/**
 * Builds forwarded CLI arguments for `seed-batch` (`scripts/taste_batch_extract.mjs`).
 */
export function buildSeedBatchArgs(flags = {}) {
	const args = [];
	if (flags['calibrate-5']) args.push('--calibrate-5');
	if (flags['offline-synth']) args.push('--offline-synth');
	if (flags.resume) args.push('--resume');
	if (flags['allow-local']) args.push('--allow-local');
	for (const key of ['limit', 'concurrency', 'out', 'seeds', 'llm-url', 'timeout-ms']) {
		if (flags[key] && flags[key] !== true) {
			args.push(`--${key}`, String(flags[key]));
		}
	}
	return args;
}

function cmdSeedBatch(flags) {
	const args = buildSeedBatchArgs(flags);
	const batchScript = path.join(DEFAULT_REPO_ROOT, 'scripts/taste_batch_extract.mjs');
	return runNodeScript(batchScript, args);
}

async function cmdTournament(flags) {
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const referencesDir = flags['references-dir'] && flags['references-dir'] !== true
		? path.resolve(String(flags['references-dir']))
		: path.join(root, '.sora-lab/references');
	const votesDir = flags['votes-dir'] && flags['votes-dir'] !== true
		? path.resolve(String(flags['votes-dir']))
		: path.join(root, '.sora-lab/votes');
	const outDir = flags['out-dir'] && flags['out-dir'] !== true
		? path.resolve(String(flags['out-dir']))
		: path.join(root, '.sora-lab/tournaments');
	const podSize = flags['pod-size'] !== undefined ? Number(flags['pod-size']) : 10;
	const finalists = flags.finalists !== undefined ? Number(flags.finalists) : 10;
	const seed = flags.seed !== undefined ? Number(flags.seed) : 20261219;
	const judge = flags.judge && flags.judge !== true ? String(flags.judge) : 'forensic';
	if (judge !== 'forensic' && judge !== 'agy') {
		throw new Error(`Invalid --judge "${judge}" (expected forensic or agy)`);
	}
	const expertId = flags['expert-id'] && flags['expert-id'] !== true ? String(flags['expert-id']) : 'ai-judge-koth';
	const model = flags.model && flags.model !== true ? String(flags.model) : 'gemini-2.5-pro';

	const result = await runTournament({
		referencesDir,
		votesDir,
		outDir,
		podSize,
		finalists,
		seed,
		judge,
		resume: Boolean(flags.resume),
		expertId,
		model,
	});

	if (flags.json) {
		console.log(JSON.stringify(result, null, 2));
		return 0;
	}

	console.log(`Sora King-of-the-Hill Tournament (${result.run_id})`);
	console.log(`- Entries: ${result.total_entries} | Judge: ${result.judge_backend} | Calibration: ${result.calibration.passed ? 'PASS' : 'FAIL'}`);
	if (result.champion) {
		console.log(`- Champion: ${result.champion.slug} (score=${result.champion.score}, wins=${result.champion.wins}, streak=${result.champion.streak})`);
	}
	console.log(`- Saved: ${path.join(outDir, 'latest.json')}`);
	return 0;
}

async function cmdJudgeTest(flags) {
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const referencesDir = flags['references-dir'] && flags['references-dir'] !== true
		? path.resolve(String(flags['references-dir']))
		: path.join(root, '.sora-lab/references');
	const judge = flags.judge && flags.judge !== true ? String(flags.judge) : 'forensic';
	if (judge !== 'forensic') {
		throw new Error(`Invalid --judge "${judge}" (expected forensic)`);
	}

	const report = await runJudgeCalibrationTest({ referencesDir });
	if (flags.json) {
		console.log(JSON.stringify(report, null, 2));
		return report.passed ? 0 : 1;
	}

	console.log(`Sora Judge Calibration (${report.passed ? 'PASS' : 'FAIL'})`);
	console.log(`- swap_consistency: ${report.swap_consistency}`);
	console.log(`- craft_vs_slop: ${report.craft_vs_slop}`);
	console.log(`- glicko_converged: ${report.glicko_converged}`);
	return report.passed ? 0 : 1;
}

async function promptPasswordMasked(promptText = 'Password: ') {
	if (!process.stdin.isTTY) {
		return new Promise((resolve, reject) => {
			let data = '';
			process.stdin.setEncoding('utf8');
			process.stdin.on('data', (chunk) => {
				data += chunk;
			});
			process.stdin.on('end', () => {
				const firstLine = data.split(/\r?\n/, 1)[0] || '';
				resolve(firstLine);
			});
			process.stdin.on('error', reject);
		});
	}

	return new Promise((resolve, reject) => {
		const rl = readline.createInterface({ input: process.stdin, output: process.stderr, terminal: true });
		const onData = (char) => {
			const str = char.toString('utf8');
			if (str === '\r' || str === '\n' || str === '\u0004') {
				cleanup();
				process.stderr.write('\n');
				resolve(password);
				return;
			}
			if (str === '\u0003') {
				cleanup();
				process.stderr.write('\n');
				reject(new Error('Login cancelled.'));
				return;
			}
			if (str === '\u007f' || str === '\b') {
				password = password.slice(0, -1);
				return;
			}
			password += str;
		};
		const cleanup = () => {
			process.stdin.removeListener('data', onData);
			if (process.stdin.isTTY) process.stdin.setRawMode(false);
			rl.close();
		};
		let password = '';
		process.stderr.write(promptText);
		process.stdin.setRawMode(true);
		process.stdin.resume();
		process.stdin.on('data', onData);
	});
}

async function cmdLogin(flags) {
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const { portalUrl, sessionPath } = resolvePortalAuth(flags, process.env, root);
	const email = flags.email && flags.email !== true ? String(flags.email) : '';
	const password = flags.password && flags.password !== true
		? String(flags.password)
		: process.env.NOMI_PORTAL_PASSWORD
			? String(process.env.NOMI_PORTAL_PASSWORD)
			: await promptPasswordMasked('Portal password: ');
	const deviceName = flags['device-name'] && flags['device-name'] !== true
		? String(flags['device-name'])
		: os.hostname();

	const result = await loginToPortal({
		portalUrl,
		email,
		password,
		deviceName,
		sessionPath,
	});

	const safeOutput = {
		ok: result.ok,
		portal_url: result.portal_url,
		user: result.user,
		session_path: sessionPath,
	};
	if (flags.json) {
		console.log(JSON.stringify(safeOutput, null, 2));
		return 0;
	}

	console.log(`Logged in to ${result.portal_url} as ${result.user.email || email}`);
	console.log(`Session saved to ${sessionPath} (mode 0600)`);
	return 0;
}

async function cmdSync(positional, flags) {
	const action = positional[1];
	const root = flags.root ? path.resolve(String(flags.root)) : DEFAULT_REPO_ROOT;
	const { portalUrl, token } = resolvePortalAuth(flags, process.env, root);

	if (action === 'push') {
		const referencesDir = flags['references-dir'] && flags['references-dir'] !== true
			? path.resolve(String(flags['references-dir']))
			: path.join(root, '.sora-lab/references');
		const votesDir = flags['votes-dir'] && flags['votes-dir'] !== true
			? path.resolve(String(flags['votes-dir']))
			: path.join(root, '.sora-lab/votes');
		const tournamentsDir = flags['tournaments-dir'] && flags['tournaments-dir'] !== true
			? path.resolve(String(flags['tournaments-dir']))
			: path.join(root, '.sora-lab/tournaments');
		const cacheDir = flags['cache-dir'] && flags['cache-dir'] !== true
			? path.resolve(String(flags['cache-dir']))
			: path.join(root, '.sora-lab/cache/webp');
		const concurrency = flags.concurrency !== undefined ? Number(flags.concurrency) : 4;
		if (!Number.isFinite(concurrency) || concurrency < 1) {
			throw new Error(`Invalid --concurrency "${flags.concurrency}"`);
		}

		const result = await pushToPortal({
			portalUrl,
			token,
			referencesDir,
			votesDir,
			tournamentsDir,
			lessonsFile: path.join(root, 'eval/sora-lab/curated-global-lessons.json'),
			cacheDir,
			force: Boolean(flags.force),
			concurrency,
		});

		if (flags.json) {
			console.log(JSON.stringify(result, null, 2));
			return result.ok ? 0 : 1;
		}

		console.log(`Sora Sync Push (${result.ok ? 'OK' : 'PARTIAL'})`);
		console.log(`- References: ${result.references_uploaded} uploaded, ${result.references_skipped} skipped (${result.references_total} total)`);
		console.log(`- Tournament synced: ${result.tournament_synced ? 'yes' : 'no'}`);
		console.log(`- Votes: ${result.votes_sent} sent (${result.votes_imported} imported, ${result.votes_skipped} skipped)`);
		console.log(`- Lessons: ${result.lessons_proposed} new, waiting for review in Portal`);
		if (result.errors.length > 0) {
			console.log(`- Errors: ${result.errors.length}`);
			for (const err of result.errors.slice(0, 10)) {
				console.log(`  * [${err.stage}${err.slug ? `:${err.slug}` : ''}] ${err.error}`);
			}
		}
		return result.ok ? 0 : 1;
	}

	if (action === 'pull') {
		const votesDir = flags['votes-dir'] && flags['votes-dir'] !== true
			? path.resolve(String(flags['votes-dir']))
			: path.join(root, '.sora-lab/votes');
		const outDir = flags['out-dir'] && flags['out-dir'] !== true
			? path.resolve(String(flags['out-dir']))
			: path.join(root, '.sora-lab');

		const result = await pullFromPortal({
			portalUrl,
			token,
			votesDir,
			outDir,
			lessonsFile: path.join(root, 'backend/crates/nomi-agent-core/src/approved_lessons.json'),
		});

		if (flags.json) {
			console.log(JSON.stringify(result, null, 2));
			return 0;
		}

		console.log('Sora Sync Pull (OK)');
		console.log(`- Votes: ${result.votes_added} added, ${result.votes_skipped} skipped (${result.votes_pulled} pulled)`);
		console.log(result.lessons_approved === null ? '- Lessons: this Portal has none to share yet' : `- Lessons: ${result.lessons_approved} approved, written to backend/crates/nomi-agent-core/src/approved_lessons.json`);
		console.log(`- Leaderboard: ${result.leaderboard_path}`);
		return 0;
	}

	throw new Error('Usage: sync <push|pull> [--url URL] [--token TOKEN] [--json]');
}

function printUsage() {
	console.log(`Usage: node eval/sora-lab/cli.mjs <subcommand> [options]

Subcommands:
  corpus [--split train|holdout|fast] [--json]
  budget [--root DIR] [--json]
  blind-pack --baseline FILE --candidate FILE --out DIR [--seed N]
  decide --input FILE [--root DIR]
  worktree <create|diff|clean> <genId> [--root DIR]
  mcp-config [--root DIR] [--json]
  votes <record|leaderboard|coach> [--votes-dir DIR] [--json]
  server [--port N] [--host HOST] [--lan] [--pin PIN] [--captures-dir DIR] [--votes-dir DIR] [--references-dir DIR] [--runs-dir DIR]
  extract --url URL --out DIR [--llm-url URL] [--offline]
  verify --reference REF --candidate CAND [--mode MODE] [--out FILE] [--llm-url URL]
  seed-batch [--calibrate-5] [--limit N] [--concurrency N] [--out DIR] [--offline-synth] [--resume]
  tournament [--references-dir DIR] [--votes-dir DIR] [--out-dir DIR] [--pod-size 10] [--finalists 10] [--seed 20261219] [--judge forensic|agy] [--resume] [--expert-id ai-judge-koth] [--json]
  judge-test [--references-dir DIR] [--judge forensic] [--json]
  login --url URL --email EMAIL [--password PW] [--device-name NAME] [--session-path FILE] [--json]
  sync push [--url URL] [--token TOKEN] [--references-dir DIR] [--votes-dir DIR] [--tournaments-dir DIR] [--force] [--concurrency 4] [--json]
  sync pull [--url URL] [--token TOKEN] [--votes-dir DIR] [--out-dir DIR] [--json]`);
}

export function runCli(argv) {
	const { positional, flags } = parseFlags(argv);
	const subcommand = positional[0];
	switch (subcommand) {
		case 'corpus':
			return cmdCorpus(flags);
		case 'budget':
			return cmdBudget(flags);
		case 'blind-pack':
			return cmdBlindPack(flags);
		case 'decide':
			return cmdDecide(flags);
		case 'worktree':
			return cmdWorktree(positional, flags);
		case 'mcp-config':
			return cmdMcpConfig(flags);
		case 'votes':
			return cmdVotes(positional, flags);
		case 'server':
			return cmdServer(flags);
		case 'extract':
			return cmdExtract(flags);
		case 'verify':
			return cmdVerify(flags);
		case 'seed-batch':
			return cmdSeedBatch(flags);
		case 'tournament':
			return cmdTournament(flags);
		case 'judge-test':
			return cmdJudgeTest(flags);
		case 'login':
			return cmdLogin(flags);
		case 'sync':
			return cmdSync(positional, flags);
		default:
			printUsage();
			return subcommand ? 1 : 0;
	}
}

const isMain = process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
	Promise.resolve()
		.then(() => runCli(process.argv.slice(2)))
		.then((code) => {
			if (typeof code === 'number') {
				process.exitCode = code;
			}
		})
		.catch((err) => {
			console.error(err instanceof Error ? err.message : String(err));
			process.exitCode = 1;
		});
}
