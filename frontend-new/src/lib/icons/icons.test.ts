import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { asPlainIcon } from '../../../vite-plugins/moving-icons';

const PACK = 'node_modules/@jis3r/icons/dist/icons';
const index = readFileSync('src/lib/icons/index.ts', 'utf8');
const lines = index.trim().split('\n');
const drawn = new Map(lines.map((line) => line.match(/^export \{ default as (\w+) \} from '@jis3r\/icons\/icons\/([\w-]+)';$/)!.slice(1) as [string, string]));

function sources(folder: string): string[] {
	return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
		const path = join(folder, entry.name);
		if (entry.isDirectory()) return sources(path);
		return /\.(svelte|ts)$/.test(entry.name) ? [path] : [];
	});
}

describe('icons', () => {
	it('draws every icon the app uses from the one moving pack', () => {
		const used = new Set(
			sources('src').flatMap((path) =>
				[...readFileSync(path, 'utf8').matchAll(/import \{([^}]*)\} from '@lucide\/svelte'/g)].flatMap(([, names]) =>
					names
						.split(',')
						.map((name) => name.trim().split(' as ')[0])
						.filter((name) => name && !name.startsWith('type ')),
				),
			),
		);
		expect([...used].filter((name) => !drawn.has(name))).toEqual([]);
		expect([...drawn.keys()].filter((name) => !used.has(name))).toEqual([]);
	});

	it('turns every pack icon into a plain one: no wrapper, no label of its own', () => {
		for (const icon of new Set(drawn.values())) {
			const code = asPlainIcon(readFileSync(`${PACK}/${icon}.svelte`, 'utf8'), icon);
			expect(code, icon).toContain(`lucide lucide-${icon}`);
			expect(code, icon).not.toMatch(/<div|aria-label|onmouse/);
		}
	});

	it('says so when the pack is written another way', () => {
		expect(() => asPlainIcon('<svg></svg>', 'bell')).toThrow('bell');
	});
});
