import { createRawSnippet } from 'svelte';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import AppShell from './AppShell.svelte';

const says = (text: string) => createRawSnippet(() => ({ render: () => `<p>${text}</p>` }));

describe('AppShell', () => {
	it('slides the side panel shut and open without rebuilding the page beside it', async () => {
		await page.viewport(1280, 800);
		const { rerender } = await render(AppShell, { railOpen: true, spine: says('menu'), rail: says('chats'), children: says('page') });
		const panel = page.getByRole('navigation', { name: 'Workspace navigation' });
		await expect.element(panel).toBeVisible();
		const main = page.getByRole('main').element();

		await rerender({ railOpen: false });
		await expect.poll(() => panel.query()?.getBoundingClientRect().width ?? 0).toBeLessThan(256);
		await expect.element(panel).not.toBeInTheDocument();
		expect(page.getByRole('main').element()).toBe(main);

		await rerender({ railOpen: true });
		await expect.poll(() => panel.query()?.getBoundingClientRect().width).toBe(256);
	});

	it('leaves the landmark to a page that brings its own', async () => {
		await render(AppShell, { stage: says('whole page') });
		await expect.element(page.getByText('whole page')).toBeVisible();
		expect(page.getByRole('main').query()).toBeNull();
	});
});
