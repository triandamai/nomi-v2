import '../tokens.css';
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import Toast from './Toast.svelte';

beforeAll(() => document.documentElement.setAttribute('data-nv-root', ''));
afterAll(() => document.documentElement.removeAttribute('data-nv-root'));

describe('Toast', () => {
	it('carries one action and a way to dismiss it, both big enough for a thumb', async () => {
		await page.viewport(390, 844);
		const onclick = vi.fn();
		const onDismiss = vi.fn();
		await render(Toast, { items: [{ id: 7, title: 'Out of credits', tone: 'danger', action: { label: 'Choose a model', onclick } }], onDismiss });

		const action = page.getByRole('button', { name: 'Choose a model' });
		const dismiss = page.getByRole('button', { name: 'Dismiss' });
		for (const button of [action, dismiss]) expect(button.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		await dismiss.click();
		expect(onDismiss).toHaveBeenCalledExactlyOnceWith(7);
		await action.click();
		expect(onclick).toHaveBeenCalledOnce();
		expect(onDismiss).toHaveBeenCalledTimes(2);
	});

	it('gives a longer explanation the full width on a small phone, over its action', async () => {
		await page.viewport(320, 568);
		await render(Toast, {
			items: [{ id: 1, title: 'Couldn’t switch the model', detail: 'Your plan doesn’t include this model. Pick another one, or upgrade your plan.', action: { label: 'Choose a model', onclick: () => {} } }],
			onDismiss: () => {},
		});
		const copy = page.getByText('Your plan doesn’t include this model.', { exact: false }).element().getBoundingClientRect();
		const action = page.getByRole('button', { name: 'Choose a model' }).element().getBoundingClientRect();
		expect(copy.width).toBeGreaterThan(190);
		expect(action.top).toBeGreaterThanOrEqual(copy.bottom + 8);
		expect(action.width).toBeGreaterThan(260);
	});

	it('keeps a short title clear of a long action on a 320px phone', async () => {
		await page.viewport(320, 568);
		await render(Toast, {
			items: [{ id: 1, title: 'Out of credits', tone: 'danger', action: { label: 'Switch to Nomi credits', onclick: () => {} } }],
			onDismiss: () => {},
		});
		const title = page.getByText('Out of credits').element();
		const text = document.createRange();
		text.selectNodeContents(title);
		const action = page.getByRole('button', { name: 'Switch to Nomi credits' }).element();
		expect(text.getBoundingClientRect().right).toBeLessThanOrEqual(action.getBoundingClientRect().left);
		expect(text.getBoundingClientRect().height).toBeLessThanOrEqual(44);
		expect(action.scrollWidth).toBeLessThanOrEqual(action.clientWidth);
		expect(getComputedStyle(action).borderTopWidth).toBe('1px');
	});

	it('sits where the page asks on a phone', async () => {
		await page.viewport(390, 844);
		document.documentElement.style.setProperty('--nv-toast-bottom', '200px');
		const { container } = await render(Toast, { items: [{ id: 1, title: 'Saved' }] });
		expect(container.querySelector('.nv-toast-stack')!.getBoundingClientRect().bottom).toBe(644);
		document.documentElement.style.removeProperty('--nv-toast-bottom');
	});
});
