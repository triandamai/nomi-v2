import '$lib/ui/tokens.css';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import CanvasToolbar from './CanvasToolbar.svelte';

function host(width: number) {
	const root = document.createElement('div');
	root.setAttribute('data-nv-root', '');
	root.style.width = `${width}px`;
	document.body.append(root);
	return root;
}

describe('CanvasToolbar', () => {
	beforeEach(async () => {
		document.body.replaceChildren();
		await page.viewport(900, 600);
	});

	it('turns a tool on, and off again with the same button, the ✕ or Escape', async () => {
		const onmode = vi.fn();
		const { rerender } = await render(CanvasToolbar, { target: host(700), props: { mode: 'browse', onmode } });
		await userEvent.click(page.getByRole('button', { name: 'Select' }));
		expect(onmode).toHaveBeenLastCalledWith('select');
		await rerender({ mode: 'select' });
		await expect.element(page.getByRole('button', { name: 'Select' })).toHaveAttribute('aria-pressed', 'true');
		await userEvent.click(page.getByRole('button', { name: 'Select' }));
		expect(onmode).toHaveBeenLastCalledWith('browse');
		onmode.mockClear();
		await userEvent.click(page.getByRole('button', { name: 'Done' }));
		await userEvent.keyboard('{Escape}');
		expect(onmode.mock.calls).toEqual([['browse'], ['browse']]);
	});

	it('has no buttons that do nothing when the app can’t be clicked', async () => {
		const onmode = vi.fn();
		await render(CanvasToolbar, { target: host(700), props: { mode: 'browse', pointing: 'none', onmode } });
		expect(page.getByRole('button').elements().map((button) => button.textContent?.trim())).toEqual(['Draw', 'Comment']);
		await userEvent.keyboard('s');
		expect(onmode).not.toHaveBeenCalled();
	});

	it('fits every width, and is thumb-sized on a phone', async () => {
		for (const width of [320, 390, 460, 700]) {
			const root = host(width);
			await render(CanvasToolbar, { target: root, props: { mode: 'draw', comments: 3, phone: width < 400, onmode: () => {} } });
			expect(root.scrollWidth).toBeLessThanOrEqual(width);
			if (width < 400) for (const button of root.querySelectorAll('button')) expect(button.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			for (const button of root.querySelectorAll('button')) expect(button.getBoundingClientRect().width).toBeGreaterThanOrEqual(32);
		}
	});
});
