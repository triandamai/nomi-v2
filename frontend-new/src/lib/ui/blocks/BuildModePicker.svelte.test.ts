import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { m } from '$lib/paraglide/messages';
import BuildModePicker from './BuildModePicker.svelte';

async function draw(value: 'build' | 'plan' = 'build') {
	await page.viewport(900, 700);
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.setAttribute('data-composer', '');
	target.style.cssText = 'padding-top:260px';
	document.body.append(target);
	const onchange = vi.fn();
	const view = await render(BuildModePicker, { target, props: { value, onchange } });
	return { target, onchange, view };
}

const shortcut = () => window.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyP', key: 'π', altKey: true, bubbles: true, cancelable: true }));

describe('BuildModePicker', () => {
	it('says what each one does and picks it', async () => {
		const { onchange } = await draw();
		await page.getByRole('button', { name: m.mode_aria() }).click();
		await expect.element(page.getByText(m.mode_plan_detail())).toBeVisible();
		await expect.element(page.getByRole('menuitemradio', { name: m.mode_build() })).toBeChecked();
		await page.getByRole('menuitemradio', { name: m.mode_plan() }).click();
		expect(onchange).toHaveBeenCalledExactlyOnceWith('plan');
	});

	it('does nothing when the same one is picked again', async () => {
		const { onchange } = await draw('plan');
		await page.getByRole('button', { name: m.mode_aria() }).click();
		await page.getByRole('menuitemradio', { name: m.mode_plan() }).click();
		expect(onchange).not.toHaveBeenCalled();
	});

	it('the shortcut works and is announced', async () => {
		const { target, onchange, view } = await draw();
		shortcut();
		expect(onchange).toHaveBeenCalledExactlyOnceWith('plan');
		await view.rerender({ value: 'plan' });
		await vi.waitFor(() => expect(target.querySelector('[role="status"]')?.textContent).toBe(m.mode_now_plan()));
	});

	it('leaves the shortcut alone while someone types elsewhere, and keeps it in its own box', async () => {
		const { target, onchange } = await draw();
		const other = document.createElement('input');
		document.body.append(other);
		other.focus();
		other.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyP', altKey: true, bubbles: true }));
		expect(onchange).not.toHaveBeenCalled();
		const own = document.createElement('textarea');
		target.append(own);
		own.focus();
		own.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyP', altKey: true, bubbles: true }));
		expect(onchange).toHaveBeenCalledOnce();
		other.remove();
	});

	it('opens as a sheet with rows a thumb can hit on a phone', async () => {
		await draw();
		await page.viewport(320, 568);
		await page.getByRole('button', { name: m.mode_aria() }).click();
		for (const name of [m.mode_build(), m.mode_plan()]) {
			const row = page.getByRole('menuitemradio', { name }).element().getBoundingClientRect();
			expect(row.height).toBeGreaterThanOrEqual(44);
			expect(row.width).toBeGreaterThan(260);
		}
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByRole('menu')).not.toBeInTheDocument();
	});
});
