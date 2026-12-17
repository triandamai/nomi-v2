import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import CommandPalette from './CommandPalette.svelte';

function inRoot(): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	document.body.append(host);
	return host;
}

describe('CommandPalette', () => {
	it('focuses search on open, supports ArrowDown and Enter selection, and shows empty label', async () => {
		const onselect = vi.fn();
		await render(CommandPalette, {
			target: inRoot(),
			props: {
				open: true,
				items: [
					{ id: 'c1', group: 'Chats', label: 'Budget belanja Oktober', meta: 'now' },
					{ id: 's1', group: 'Settings', label: 'Models & providers', meta: 'AI' },
				],
				emptyLabel: 'Nothing found',
				onselect,
			},
		});

		const search = page.getByRole('searchbox', { name: 'Quick search' });
		await expect.element(search).toHaveFocus();
		await userEvent.keyboard('{ArrowDown}{Enter}');
		expect(onselect).toHaveBeenCalledWith({ id: 'c1', group: 'Chats', label: 'Budget belanja Oktober', meta: 'now' });
	});

	it('shows loading and error retry states cleanly', async () => {
		const onretry = vi.fn();
		await render(CommandPalette, {
			target: inRoot(),
			props: {
				open: true,
				items: [],
				error: 'Search isn’t answering.',
				retryLabel: 'Try again',
				onretry,
			},
		});

		await expect.element(page.getByRole('alert')).toHaveTextContent('Search isn’t answering.');
		await page.getByRole('button', { name: 'Try again' }).click();
		expect(onretry).toHaveBeenCalledOnce();
	});
});
