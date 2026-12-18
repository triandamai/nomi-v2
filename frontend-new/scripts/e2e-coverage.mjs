// Converts raw V8 coverage collected during Playwright E2E runs (both browser client chunks and
// Node server.js chunks) into an Istanbul coverage JSON file, remapped through build sourcemaps
// back to the original src/**/*.{ts,svelte}, ws-proxy/**/*.js and server.js files.
//
// Usage: node scripts/e2e-coverage.mjs <v8-dir> <output-json>
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import * as acorn from 'acorn';
import convert from 'ast-v8-to-istanbul';
import v8Coverage from '@bcoe/v8-coverage';
import libCoverage from 'istanbul-lib-coverage';

const { cloneScriptCov, mergeScriptCovs } = v8Coverage;

function isTrackedSource(absPath, rootDir) {
	const rel = relative(rootDir, absPath).replace(/\\/g, '/');
	if (rel.startsWith('..') || rel.startsWith('/')) return false;
	const included = /^src\/.*\.(ts|svelte)$/.test(rel) || /^ws-proxy\/.*\.js$/.test(rel) || rel === 'server.js';
	if (!included) return false;
	if (/^src\/lib\/paraglide\//.test(rel) || /\.test\.(ts|js)$/.test(rel) || /\.d\.ts$/.test(rel)) return false;
	return existsSync(absPath);
}

function resolveScriptPath(url, kind, rootDir) {
	if (!url) return null;
	if (kind === 'client') {
		try {
			const { pathname } = new URL(url);
			if (!pathname.startsWith('/_app/immutable/')) return null;
			const full = resolve(rootDir, 'build/client', pathname.slice(1));
			return existsSync(full) ? full : null;
		} catch {
			return null;
		}
	}
	if (!url.startsWith('file://')) return null;
	const full = fileURLToPath(url);
	const rel = relative(rootDir, full).replace(/\\/g, '/');
	if (rel.startsWith('..') || rel.includes('node_modules')) return null;
	if (!rel.startsWith('build/') && !rel.startsWith('ws-proxy/') && rel !== 'server.js') return null;
	return existsSync(full) ? full : null;
}

function loadFile(filePath, rootDir, fileCache) {
	if (fileCache.has(filePath)) return fileCache.get(filePath);
	try {
		const code = readFileSync(filePath, 'utf8');
		const ast = acorn.parse(code, { ecmaVersion: 'latest', sourceType: 'module', allowHashBang: true });
		let sourceMap;
		const mapPath = `${filePath}.map`;
		if (existsSync(mapPath)) {
			const rawMap = JSON.parse(readFileSync(mapPath, 'utf8'));
			// adapter-node copies .svelte-kit/output/{client,server} (1 level deeper) into build/.
			const relFromRoot = relative(rootDir, filePath).replace(/\\/g, '/');
			const mapDir = relFromRoot.startsWith('build/client/') || relFromRoot.startsWith('build/server/')
				? dirname(resolve(rootDir, '.svelte-kit/output', relFromRoot.slice('build/'.length)))
				: dirname(filePath);
			if (Array.isArray(rawMap.sources)) {
				rawMap.sources = rawMap.sources.map((src) => {
					if (!src) return src;
					if (src.startsWith('file://')) return fileURLToPath(src);
					return resolve(mapDir, src);
				});
			}
			sourceMap = rawMap;
		}
		const loaded = { code, ast, sourceMap };
		fileCache.set(filePath, loaded);
		return loaded;
	} catch {
		fileCache.set(filePath, null);
		return null;
	}
}

function listJsonFiles(dir) {
	if (!existsSync(dir)) return [];
	return readdirSync(dir)
		.filter((name) => name.endsWith('.json'))
		.map((name) => resolve(dir, name));
}

function mergeConverted(converted, merged, rootDir) {
	for (const [sourcePath, data] of Object.entries(converted)) {
		const absPath = sourcePath.startsWith('file://') ? fileURLToPath(sourcePath) : resolve(rootDir, sourcePath);
		if (!isTrackedSource(absPath, rootDir)) continue;
		const normalized = { ...data, path: absPath };
		merged.merge({ [absPath]: normalized });
	}
}

export async function convertV8Dir(v8Dir, outputPath, rootDir = process.cwd()) {
	const resolvedV8Dir = resolve(rootDir, v8Dir);
	const resolvedOutputPath = resolve(rootDir, outputPath);
	/** @type {Map<string, { code: string, ast: any, sourceMap?: any } | null>} */
	const fileCache = new Map();
	/** @type {Map<string, { scriptId: string, url: string, functions: any[] }[]>} */
	const byFile = new Map();
	let rawEntries = 0;

	for (const kind of ['client', 'server']) {
		const jsonFiles = listJsonFiles(resolve(resolvedV8Dir, kind));
		for (const file of jsonFiles) {
			let parsed;
			try {
				parsed = JSON.parse(readFileSync(file, 'utf8'));
			} catch {
				continue;
			}
			const entries = Array.isArray(parsed?.result) ? parsed.result : [];
			for (const entry of entries) {
				const filePath = resolveScriptPath(entry.url, kind, rootDir);
				if (!filePath || !Array.isArray(entry.functions) || entry.functions.length === 0) continue;
				const functions = entry.functions
					.filter((fn) => Array.isArray(fn?.ranges) && fn.ranges.length > 0)
					.map((fn) => ({
						functionName: fn.functionName ?? '',
						ranges: fn.ranges,
						isBlockCoverage: Boolean(fn.isBlockCoverage),
					}));
				if (functions.length === 0) continue;
				const scriptUrl = pathToFileURL(filePath).href;
				let list = byFile.get(filePath);
				if (!list) {
					list = [];
					byFile.set(filePath, list);
				}
				list.push({ scriptId: '0', url: scriptUrl, functions });
				rawEntries++;
			}
		}
	}

	const merged = libCoverage.createCoverageMap({});
	let uniqueScripts = 0;

	for (const [filePath, scriptCovs] of byFile.entries()) {
		const loaded = loadFile(filePath, rootDir, fileCache);
		if (!loaded) continue;
		uniqueScripts++;
		const scriptUrl = pathToFileURL(filePath).href;
		try {
			const mergedScript =
				scriptCovs.length === 1
					? scriptCovs[0]
					: mergeScriptCovs(scriptCovs.map((cov) => cloneScriptCov(cov)));
			const converted = await convert({
				code: loaded.code,
				ast: loaded.ast,
				sourceMap: loaded.sourceMap,
				coverage: { url: scriptUrl, functions: mergedScript.functions },
			});
			mergeConverted(converted, merged, rootDir);
		} catch {
			for (const cov of scriptCovs) {
				try {
					const converted = await convert({
						code: loaded.code,
						ast: loaded.ast,
						sourceMap: loaded.sourceMap,
						coverage: { url: scriptUrl, functions: cov.functions },
					});
					mergeConverted(converted, merged, rootDir);
				} catch {
					// Skip scripts that fail sourcemap/AST conversion without failing the run.
				}
			}
		}
	}

	mkdirSync(dirname(resolvedOutputPath), { recursive: true });
	writeFileSync(resolvedOutputPath, JSON.stringify(merged.toJSON()));
	const trackedFiles = merged.files().length;
	console.log(`e2e-coverage: wrote ${trackedFiles} tracked files (${uniqueScripts} unique scripts from ${rawEntries} raw entries) to ${relative(rootDir, resolvedOutputPath)}`);
	return { trackedFiles, uniqueScripts, rawEntries };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	const [v8DirArg, outputArg] = process.argv.slice(2);
	if (!v8DirArg || !outputArg) {
		console.error('Usage: node scripts/e2e-coverage.mjs <v8-dir> <output-json>');
		process.exit(1);
	}
	await convertV8Dir(v8DirArg, outputArg, process.cwd());
}
