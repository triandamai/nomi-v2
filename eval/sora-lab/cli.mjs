#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildBlindPairs, evaluatePromotion, measureBudget } from './gate.mjs';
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
				flags[token.slice(2, eqIdx)] = token.slice(eqIdx + 1);
			} else {
				const key = token.slice(2);
				const next = argv[i + 1];
				if (next !== undefined && !next.startsWith('--')) {
					flags[key] = next;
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

function printUsage() {
	console.log(`Usage: node eval/sora-lab/cli.mjs <subcommand> [options]

Subcommands:
  corpus [--split train|holdout|fast] [--json]
  budget [--root DIR] [--json]
  blind-pack --baseline FILE --candidate FILE --out DIR [--seed N]
  decide --input FILE [--root DIR]
  worktree <create|diff|clean> <genId> [--root DIR]
  mcp-config [--root DIR] [--json]`);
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
		default:
			printUsage();
			return subcommand ? 1 : 0;
	}
}

const isMain = process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
	try {
		process.exitCode = runCli(process.argv.slice(2));
	} catch (err) {
		console.error(err instanceof Error ? err.message : String(err));
		process.exitCode = 1;
	}
}
