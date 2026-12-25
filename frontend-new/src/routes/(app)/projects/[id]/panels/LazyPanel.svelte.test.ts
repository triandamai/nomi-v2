import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import LazyPanel from './LazyPanel.svelte';

const children = createRawSnippet(() => ({ render: () => '<p>Isi panel</p>' }));

describe('LazyPanel', () => {
	it('shows its shape while the panel is on its way, then the panel', async () => {
		let arrive = () => {};
		const load = vi.fn(() => new Promise<never>((resolve) => (arrive = () => resolve({} as never))));
		const { container } = await render(LazyPanel, { name: 'skills', load, children });
		expect(container.querySelector('[aria-busy="true"]')).not.toBeNull();
		expect(container.textContent).not.toContain('Isi panel');
		arrive();
		await expect.element(page.getByText('Isi panel')).toBeVisible();
		expect(container.querySelector('[aria-busy="true"]')).toBeNull();
	});

	it('a panel that fails to load offers another try', async () => {
		const load = vi.fn().mockRejectedValueOnce(new Error('offline')).mockResolvedValue({});
		await render(LazyPanel, { name: 'skills', load, children });
		await page.getByRole('button', { name: 'Retry' }).click();
		await expect.element(page.getByText('Isi panel')).toBeVisible();
		expect(load).toHaveBeenCalledTimes(2);
	});
});
