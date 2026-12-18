import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { mergeCoverage, parseArgs } from './merge-coverage.mjs';

const tempDirs = [];

function makeTempDir() {
	const dir = mkdtempSync(join(tmpdir(), 'nomi-merge-cov-'));
	tempDirs.push(dir);
	return dir;
}

function makeFileCov(path, { stmts, fns = {}, branches = {} }) {
	const statementMap = {};
	const s = {};
	stmts.forEach(({ id = String(i), line, count }, i) => {
		statementMap[id] = { start: { line, column: 0 }, end: { line, column: 10 } };
		s[id] = count;
	});

	const fnMap = {};
	const f = {};
	for (const [id, spec] of Object.entries(fns)) {
		fnMap[id] = {
			name: spec.name ?? `fn_${id}`,
			decl: { start: { line: spec.line, column: 0 }, end: { line: spec.line, column: 5 } },
			loc: { start: { line: spec.line, column: 0 }, end: { line: spec.line, column: 10 } },
			line: spec.line,
		};
		f[id] = spec.count;
	}

	const branchMap = {};
	const b = {};
	for (const [id, spec] of Object.entries(branches)) {
		branchMap[id] = {
			loc: { start: { line: spec.lines[0], column: 0 }, end: { line: spec.lines[0], column: 10 } },
			type: 'if',
			locations: spec.lines.map((line) => ({ start: { line, column: 0 }, end: { line, column: 5 } })),
			line: spec.lines[0],
		};
		b[id] = spec.counts;
	}

	return { path, statementMap, fnMap, branchMap, s, f, b };
}

afterEach(() => {
	while (tempDirs.length > 0) {
		rmSync(tempDirs.pop(), { recursive: true, force: true });
	}
});

describe('merge-coverage script', () => {
	it('parses positional legacy args and repeatable --base/--out flags', () => {
		expect(parseArgs(['coverage-final.json', 'e2e-1.json', 'e2e-2.json'])).toEqual({
			baseArgs: ['coverage-final.json'],
			overlayArgs: ['e2e-1.json', 'e2e-2.json'],
			outDir: undefined,
		});

		expect(parseArgs(['--base', 'unit.json', '--base', 'comp.json', 'e2e-smoke.json', 'e2e-1.json', '--out', 'out-dir'])).toEqual({
			baseArgs: ['unit.json', 'comp.json'],
			overlayArgs: ['e2e-smoke.json', 'e2e-1.json'],
			outDir: 'out-dir',
		});
	});

	it('merges repeatable --base reports and multiple E2E overlays with distinct statement maps', () => {
		const root = makeTempDir();
		const partsDir = join(root, 'parts');
		const outDir = join(root, 'coverage');
		mkdirSync(partsDir, { recursive: true });

		const sharedFile = resolve(root, 'src/lib/shared.ts');
		const componentFile = resolve(root, 'src/lib/Button.svelte');
		const zeroUnitFile = resolve(root, 'src/lib/ZeroInUnit.svelte');
		const e2eOnlyFile = resolve(root, 'src/routes/admin/+page.svelte');

		const unitJson = join(partsDir, 'unit.json');
		writeFileSync(
			unitJson,
			JSON.stringify({
				[sharedFile]: makeFileCov(`/runner-a/frontend-new/src/lib/shared.ts`, {
					stmts: [
						{ id: 'u0', line: 1, count: 1 },
						{ id: 'u1', line: 2, count: 0 },
						{ id: 'u2', line: 3, count: 0 },
					],
					fns: { ufn0: { line: 1, count: 1 }, ufn1: { line: 2, count: 0 } },
					branches: { ub0: { lines: [3, 4], counts: [0, 0] } },
				}),
				[zeroUnitFile]: makeFileCov(`/runner-a/frontend-new/src/lib/ZeroInUnit.svelte`, {
					stmts: [
						{ id: 'z0', line: 1, count: 0 },
						{ id: 'z1', line: 2, count: 0 },
					],
				}),
			}),
		);

		const compJson = join(partsDir, 'components.json');
		writeFileSync(
			compJson,
			JSON.stringify({
				[sharedFile]: makeFileCov(`/runner-b/frontend-new/src/lib/shared.ts`, {
					// Different statement IDs and reversed order; line 2 is covered here.
					stmts: [
						{ id: 'c_a', line: 2, count: 2 },
						{ id: 'c_b', line: 1, count: 0 },
						{ id: 'c_c', line: 3, count: 0 },
					],
					fns: { cfn: { line: 2, count: 3 } },
				}),
				[componentFile]: makeFileCov(`/runner-b/frontend-new/src/lib/Button.svelte`, {
					stmts: [{ id: 'b0', line: 1, count: 1 }],
				}),
				[zeroUnitFile]: makeFileCov(`/runner-b/frontend-new/src/lib/ZeroInUnit.svelte`, {
					stmts: [
						{ id: 'cz0', line: 1, count: 4 },
						{ id: 'cz1', line: 2, count: 0 },
					],
				}),
			}),
		);

		const e2eSmokeJson = join(partsDir, 'e2e-smoke.json');
		writeFileSync(
			e2eSmokeJson,
			JSON.stringify({
				[sharedFile]: makeFileCov(`/runner-c/frontend-new/src/lib/shared.ts`, {
					stmts: [{ id: 'e0', line: 3, count: 5 }],
					branches: { eb0: { lines: [3, 4], counts: [5, 0] } },
				}),
			}),
		);

		const e2eBackendJson = join(partsDir, 'e2e-backend-1.json');
		writeFileSync(
			e2eBackendJson,
			JSON.stringify({
				[e2eOnlyFile]: makeFileCov(`/runner-d/frontend-new/src/routes/admin/+page.svelte`, {
					stmts: [{ id: 'a0', line: 5, count: 1 }],
				}),
				[sharedFile]: makeFileCov(`/runner-d/frontend-new/src/lib/shared.ts`, {
					stmts: [{ id: 'e1', line: 4, count: 2 }],
				}),
			}),
		);

		mergeCoverage({
			baseArgs: [unitJson, compJson, join(partsDir, 'missing-base.json')],
			overlayArgs: [e2eSmokeJson, e2eBackendJson, join(partsDir, 'missing-e2e.json')],
			outDir,
			rootDir: root,
		});

		const finalCov = JSON.parse(readFileSync(join(outDir, 'coverage-final.json'), 'utf8'));
		const summary = JSON.parse(readFileSync(join(outDir, 'coverage-summary.json'), 'utf8'));
		expect(existsSync(join(outDir, 'index.html'))).toBe(true);

		expect(Object.keys(finalCov).sort()).toEqual([componentFile, sharedFile, zeroUnitFile, e2eOnlyFile].sort());
		// Shared file keeps unit statementMap keys and merges hits from components (line 2) + e2e (line 3 & 4).
		expect(finalCov[sharedFile].s).toEqual({ u0: 1, u1: 2, u2: 5 });
		expect(finalCov[sharedFile].f).toEqual({ ufn0: 1, ufn1: 2 });
		expect(finalCov[sharedFile].b).toEqual({ ub0: [5, 2] });
		// File with 0 statements covered in unit adopts components FileCoverage directly.
		expect(finalCov[zeroUnitFile].s).toEqual({ cz0: 4, cz1: 0 });
		// Component-only and E2E-only files are both present.
		expect(finalCov[componentFile].s).toEqual({ b0: 1 });
		expect(finalCov[e2eOnlyFile].s).toEqual({ a0: 1 });
		expect(summary.total.statements.covered).toBe(6);

		// Legacy single-positional-base invocation still merges identically.
		const legacyOutDir = join(root, 'legacy-coverage');
		const legacyParsed = parseArgs([unitJson, e2eSmokeJson]);
		mergeCoverage({ ...legacyParsed, outDir: legacyOutDir, rootDir: root });
		const legacyFinal = JSON.parse(readFileSync(join(legacyOutDir, 'coverage-final.json'), 'utf8'));
		expect(legacyFinal[sharedFile].s).toEqual({ u0: 1, u1: 0, u2: 5 });
	});
});
