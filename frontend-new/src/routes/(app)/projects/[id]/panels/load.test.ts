import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { PANEL_NAMES } from './load';

const here = dirname(fileURLToPath(import.meta.url));
const read = (file: string) => readFileSync(join(here, file), 'utf8');

describe('the panels of a project', () => {
	it('every menu item has a panel', () => {
		const names = /export type ToolSheet =([^;]+);/.exec(read('../workspace.svelte.ts'))![1].match(/'(\w+)'/g)!.map((name) => name.slice(1, -1));
		expect([...PANEL_NAMES].sort()).toEqual(names.sort());
	});

	it('opening the project loads no panel', () => {
		const workspace = read('../WorkspacePage.svelte');
		const loadedAtOnce = [...workspace.matchAll(/^\timport (?!type )(\w+).*from '\.\/(?:panels\/\w+|DatabaseStudio)\.svelte';/gm)].map((found) => found[1]);
		expect(loadedAtOnce).toEqual(['LazyPanel', 'PublishShareExportDialogs']);
	});
});
