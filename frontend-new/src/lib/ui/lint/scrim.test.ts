import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const src = fileURLToPath(new URL('../../..', import.meta.url));
const OVERLAY = /scrim|backdrop$|::backdrop|cmd-backdrop|dlg-backdrop/;

const svelteFiles = (dir: string): string[] =>
	readdirSync(dir).flatMap((entry) => {
		const full = join(dir, entry);
		return statSync(full).isDirectory() ? svelteFiles(full) : entry.endsWith('.svelte') ? [full] : [];
	});

it('puts the same plain scrim behind every dialog, sheet and drawer', () => {
	const problems = svelteFiles(src).flatMap((file) => {
		const source = readFileSync(file, 'utf8');
		return [...source.matchAll(/^\s*(\.[^{}@;]+?)\s*\{([^{}]*)\}/gm)].flatMap(([, selector, body]) => {
			if (!OVERLAY.test(selector)) return [];
			const blurred = /backdrop-filter:\s*blur/.test(body);
			const ownBlack = /background[^;]*oklch\(0 0 0/.test(body);
			return blurred || ownBlack ? [`${relative(src, file)}: ${selector} must use var(--nv-scrim) without a blur`] : [];
		});
	});
	expect(problems).toEqual([]);
});

it('gives every file that uses the scrim its colour', () => {
	const missing = svelteFiles(src)
		.filter((file) => {
			const source = readFileSync(file, 'utf8');
			return source.includes('var(--nv-scrim)') && !source.includes("import '$lib/ui/scrim.css'");
		})
		.map((file) => relative(src, file));
	expect(missing).toEqual([]);
});
