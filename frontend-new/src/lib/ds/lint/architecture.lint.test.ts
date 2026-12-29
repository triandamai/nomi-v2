import { readFileSync, readdirSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const src = fileURLToPath(new URL('../../..', import.meta.url));
const dsDir = join(src, 'lib', 'ds');

// Ratcheted legacy allowlist: no new files under src/lib/ds/ may import $app/*, $lib/server/*, or call fetch().
const LEGACY_NON_PRESENTATIONAL = new Set(['design/DesignCanvas.svelte']);

function walk(dir: string, exts: string[]): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
		const path = join(dir, entry.name);
		if (entry.isDirectory()) return entry.name === 'paraglide' ? [] : walk(path, exts);
		if (entry.name.includes('.test.')) return [];
		return exts.some((ext) => entry.name.endsWith(ext)) ? [path] : [];
	});
}

describe('frontend-new architecture & code rules', () => {
	it('keeps src/lib/ds/ presentational (no $app/*, $lib/server/*, or fetch)', () => {
		const files = walk(dsDir, ['.svelte', '.ts']);
		const violations: string[] = [];
		for (const file of files) {
			const rel = relative(dsDir, file).replace(/\\/g, '/');
			if (LEGACY_NON_PRESENTATIONAL.has(rel)) continue;
			const text = readFileSync(file, 'utf8');
			if (/from\s+['"](\$app\/|\$lib\/server\/)/.test(text)) violations.push(`${rel}: forbidden $app/ or $lib/server/ import`);
			if (/\bfetch\s*\(/.test(text)) violations.push(`${rel}: forbidden fetch() call`);
		}
		expect(violations).toEqual([]);
	});

	it('never imports from the legacy frontend/ app', () => {
		const files = walk(src, ['.svelte', '.ts', '.js']);
		const violations = files
			.filter((file) => /\.\.\/frontend\//.test(readFileSync(file, 'utf8')))
			.map((file) => relative(src, file));
		expect(violations).toEqual([]);
	});

	it('uses Svelte 5 runes only (no legacy export let or <slot>)', () => {
		const files = walk(src, ['.svelte']);
		const violations: string[] = [];
		for (const file of files) {
			const text = readFileSync(file, 'utf8');
			if (/\bexport\s+let\b/.test(text)) violations.push(`${relative(src, file)}: legacy "export let"`);
			if (/<slot\b/.test(text)) violations.push(`${relative(src, file)}: legacy "<slot>"`);
		}
		expect(violations).toEqual([]);
	});

	it('avoids mutable "let state" variable names in .svelte files (conflicts with $state rune)', () => {
		const files = walk(src, ['.svelte']);
		const violations = files
			.filter((file) => /\blet\s+state\b/.test(readFileSync(file, 'utf8')))
			.map((file) => relative(src, file));
		expect(violations).toEqual([]);
	});

	it('forbids crew-* token classes inside actions, inputs, and status primitives', () => {
		const dirs = ['actions', 'inputs', 'status'].map((name) => join(dsDir, name));
		const violations: string[] = [];
		for (const dir of dirs) {
			for (const file of walk(dir, ['.svelte'])) {
				const html = readFileSync(file, 'utf8').replace(/<script[\s\S]*?<\/script>/g, '');
				if (/\b(?:bg|text|border|outline|ring)-crew-/.test(html)) {
					violations.push(`${relative(dsDir, file)}: crew-* class on generic primitive`);
				}
			}
		}
		expect(violations).toEqual([]);
	});

	it('contains no lorem ipsum placeholder text', () => {
		const files = walk(src, ['.svelte', '.ts']);
		const violations = files
			.filter((file) => /lorem\s+ipsum|dolor\s+sit\s+amet/i.test(readFileSync(file, 'utf8')))
			.map((file) => relative(src, file));
		expect(violations).toEqual([]);
	});

	it('marks unlabeled decorative Icon.svelte glyphs as aria-hidden="true"', () => {
		const iconSource = readFileSync(join(dsDir, 'foundations', 'Icon.svelte'), 'utf8');
		expect(iconSource).toMatch(/aria-hidden="true"/);
	});
});
