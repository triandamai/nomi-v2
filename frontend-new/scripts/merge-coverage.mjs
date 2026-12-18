// Merges Vitest's Istanbul coverage JSON(s) with Playwright E2E Istanbul JSON files (smoke + backend)
// into a single coverage report: coverage/coverage-final.json, coverage/coverage-summary.json,
// HTML, and a text-summary printed to stdout.
//
// Because separate Vitest projects (unit, components) and Playwright production bundles produce
// distinct statement/function/branch maps for the same source file, additional base reports and
// merged E2E reports are overlaid onto the first base map by line hits: files with 0 base coverage
// adopt the overlay FileCoverage directly, while files already covered receive line hits without
// duplicating map entries.
//
// Usage:
//   node scripts/merge-coverage.mjs <vitest-coverage.json> [e2e1.json ...]
//   node scripts/merge-coverage.mjs --base <unit.json> --base <components.json> [e2e1.json ...] [--out <dir>]
import { existsSync, mkdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import libCoverage from 'istanbul-lib-coverage';
import libReport from 'istanbul-lib-report';
import reports from 'istanbul-reports';

/** Normalises runner-specific absolute paths to rootDir/relative so files from different jobs merge. */
function normalizePath(filePath, rootDir) {
	const clean = filePath.replace(/\\/g, '/');
	const marker = '/frontend-new/';
	const idx = clean.lastIndexOf(marker);
	if (idx >= 0) return resolve(rootDir, clean.slice(idx + marker.length));
	return resolve(rootDir, clean);
}

function loadMap(input, rootDir) {
	const full = resolve(rootDir, input);
	if (!existsSync(full)) {
		console.warn(`merge-coverage: skipping missing file ${input}`);
		return null;
	}
	const raw = JSON.parse(readFileSync(full, 'utf8'));
	/** @type {Record<string, any>} */
	const normalized = {};
	for (const [key, data] of Object.entries(raw)) {
		const path = normalizePath(data?.path ?? key, rootDir);
		normalized[path] = { ...data, path };
	}
	return libCoverage.createCoverageMap(normalized);
}

function overlayInto(targetMap, overlayMap) {
	const existing = new Set(targetMap.files());
	for (const file of overlayMap.files()) {
		const ofc = overlayMap.fileCoverageFor(file);
		if (!existing.has(file)) {
			targetMap.addFileCoverage(ofc);
			existing.add(file);
			continue;
		}
		const tfc = targetMap.fileCoverageFor(file);
		if (tfc.toSummary().statements.covered === 0) {
			targetMap.data[file] = libCoverage.createFileCoverage(ofc.toJSON());
			continue;
		}
		const oLines = ofc.getLineCoverage();
		const data = tfc.toJSON();
		for (const [id, loc] of Object.entries(data.statementMap)) {
			const line = loc?.start?.line;
			if (data.s[id] === 0 && line !== undefined && (oLines[line] ?? 0) > 0) data.s[id] = oLines[line];
		}
		for (const [id, fn] of Object.entries(data.fnMap)) {
			const line = fn.line ?? fn.loc?.start?.line;
			if (data.f[id] === 0 && line !== undefined && (oLines[line] ?? 0) > 0) data.f[id] = oLines[line];
		}
		for (const [id, br] of Object.entries(data.branchMap)) {
			br.locations.forEach((loc, i) => {
				const line = loc?.start?.line;
				if (data.b[id][i] === 0 && line !== undefined && (oLines[line] ?? 0) > 0) data.b[id][i] = oLines[line];
			});
		}
		targetMap.data[file] = libCoverage.createFileCoverage(data);
	}
}

export function parseArgs(argv) {
	/** @type {string[]} */
	let baseArgs = [];
	/** @type {string[]} */
	let overlayArgs = [];
	/** @type {string | undefined} */
	let outDir;

	for (let i = 0; i < argv.length; i++) {
		const arg = argv[i];
		if (arg === '--base') {
			if (i + 1 < argv.length) baseArgs.push(argv[++i]);
		} else if (arg === '--out') {
			if (i + 1 < argv.length) outDir = argv[++i];
		} else {
			overlayArgs.push(arg);
		}
	}

	if (baseArgs.length === 0 && overlayArgs.length > 0) {
		const [first, ...rest] = overlayArgs;
		baseArgs = [first];
		overlayArgs = rest;
	}

	return { baseArgs, overlayArgs, outDir };
}

export function mergeCoverage({ baseArgs = [], overlayArgs = [], outDir = 'coverage', rootDir = process.cwd() }) {
	/** @type {ReturnType<typeof libCoverage.createCoverageMap> | null} */
	let baseMap = null;
	for (const arg of baseArgs) {
		const next = loadMap(arg, rootDir);
		if (!next) continue;
		if (!baseMap) {
			baseMap = next;
		} else {
			overlayInto(baseMap, next);
		}
	}

	const e2eMap = libCoverage.createCoverageMap({});
	let hasE2e = false;
	for (const arg of overlayArgs) {
		const next = loadMap(arg, rootDir);
		if (!next) continue;
		e2eMap.merge(next);
		hasE2e = true;
	}

	if (!baseMap && !hasE2e) {
		throw new Error('merge-coverage: no coverage input files found');
	}

	const map = baseMap ? libCoverage.createCoverageMap(baseMap.toJSON()) : e2eMap;
	if (baseMap && hasE2e) {
		overlayInto(map, e2eMap);
	}

	const resolvedOutDir = resolve(rootDir, outDir);
	mkdirSync(resolvedOutDir, { recursive: true });

	const context = libReport.createContext({
		dir: resolvedOutDir,
		coverageMap: map,
	});

	for (const name of ['text-summary', 'json-summary', 'json', 'html']) {
		reports.create(name).execute(context);
	}
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	const { baseArgs, overlayArgs, outDir } = parseArgs(process.argv.slice(2));
	if (baseArgs.length === 0 && overlayArgs.length === 0) {
		console.error('Usage: node scripts/merge-coverage.mjs [--base <vitest.json>...] [e2e1.json ...] [--out <dir>]');
		process.exit(1);
	}
	try {
		mergeCoverage({ baseArgs, overlayArgs, outDir });
	} catch (error) {
		console.error(error instanceof Error ? error.message : String(error));
		process.exit(1);
	}
}
