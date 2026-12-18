import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { convertV8Dir } from './e2e-coverage.mjs';

const tempDirs = [];

function makeTempRoot() {
	const dir = mkdtempSync(join(tmpdir(), 'nomi-e2e-cov-'));
	tempDirs.push(dir);
	return dir;
}

afterEach(() => {
	while (tempDirs.length > 0) {
		rmSync(tempDirs.pop(), { recursive: true, force: true });
	}
});

describe('e2e-coverage script', () => {
	it('merges multiple V8 entries per chunk before converting and maps back to src without .svelte-kit/output', async () => {
		const root = makeTempRoot();
		const srcDir = join(root, 'src', 'lib');
		const chunkDir = join(root, 'build', 'client', '_app', 'immutable', 'chunks');
		const v8ClientDir = join(root, '.e2e-coverage', 'client');
		const outJson = join(root, 'coverage', 'e2e.json');

		mkdirSync(srcDir, { recursive: true });
		mkdirSync(chunkDir, { recursive: true });
		mkdirSync(v8ClientDir, { recursive: true });

		const code = ['export function alpha() { return 1; }', 'export function beta() { return 2; }', ''].join('\n');
		writeFileSync(join(srcDir, 'example.ts'), code);
		writeFileSync(join(chunkDir, 'example.js'), code);
		// Identity mapping across lines 1 and 2 pointing 6 levels up (as .svelte-kit/output/client/_app/immutable/chunks does).
		writeFileSync(
			join(chunkDir, 'example.js.map'),
			JSON.stringify({
				version: 3,
				sources: ['../../../../../../src/lib/example.ts'],
				names: [],
				mappings: 'AAAA;AACA',
			}),
		);

		const alphaStart = 0;
		const alphaEnd = code.indexOf('\n') + 1;
		const betaStart = alphaEnd;
		const betaEnd = code.length - 1;
		const url = 'http://localhost:4175/_app/immutable/chunks/example.js';

		writeFileSync(
			join(v8ClientDir, '0-test-a-0.json'),
			JSON.stringify({
				result: [
					{
						url,
						functions: [
							{ functionName: '', ranges: [{ startOffset: 0, endOffset: code.length, count: 1 }], isBlockCoverage: true },
							{ functionName: 'alpha', ranges: [{ startOffset: alphaStart, endOffset: alphaEnd, count: 1 }], isBlockCoverage: true },
							{ functionName: 'beta', ranges: [{ startOffset: betaStart, endOffset: betaEnd, count: 0 }], isBlockCoverage: true },
						],
					},
				],
			}),
		);

		writeFileSync(
			join(v8ClientDir, '0-test-b-0.json'),
			JSON.stringify({
				result: [
					{
						url,
						functions: [
							{ functionName: '', ranges: [{ startOffset: 0, endOffset: code.length, count: 1 }], isBlockCoverage: true },
							{ functionName: 'alpha', ranges: [{ startOffset: alphaStart, endOffset: alphaEnd, count: 0 }], isBlockCoverage: true },
							{ functionName: 'beta', ranges: [{ startOffset: betaStart, endOffset: betaEnd, count: 1 }], isBlockCoverage: true },
						],
					},
				],
			}),
		);

		const stats = await convertV8Dir(join(root, '.e2e-coverage'), outJson, root);
		expect(stats).toEqual({ trackedFiles: 1, uniqueScripts: 1, rawEntries: 2 });

		const istanbul = JSON.parse(readFileSync(outJson, 'utf8'));
		const trackedPath = resolve(root, 'src/lib/example.ts');
		expect(Object.keys(istanbul)).toEqual([trackedPath]);

		const fc = istanbul[trackedPath];
		const fnHits = Object.values(fc.f);
		expect(fnHits.every((count) => count >= 1)).toBe(true);
		const stmtHits = Object.values(fc.s);
		expect(stmtHits.every((count) => count >= 1)).toBe(true);
	});

	it('skips malformed JSON and empty function arrays without failing', async () => {
		const root = makeTempRoot();
		const chunkDir = join(root, 'build', 'client', '_app', 'immutable', 'chunks');
		const v8ClientDir = join(root, '.e2e-coverage', 'client');
		const outJson = join(root, 'coverage', 'e2e.json');

		mkdirSync(chunkDir, { recursive: true });
		mkdirSync(v8ClientDir, { recursive: true });
		writeFileSync(join(chunkDir, 'empty.js'), 'export const x = 1;\n');
		writeFileSync(join(v8ClientDir, 'bad.json'), '{not valid json');
		writeFileSync(
			join(v8ClientDir, 'empty.json'),
			JSON.stringify({
				result: [{ url: 'http://localhost:4175/_app/immutable/chunks/empty.js', functions: [] }],
			}),
		);

		const stats = await convertV8Dir(join(root, '.e2e-coverage'), outJson, root);
		expect(stats).toEqual({ trackedFiles: 0, uniqueScripts: 0, rawEntries: 0 });
		expect(JSON.parse(readFileSync(outJson, 'utf8'))).toEqual({});
	});
});
