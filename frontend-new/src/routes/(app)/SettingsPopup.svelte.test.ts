import { createRawSnippet } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import SettingsPopup from './SettingsPopup.svelte';

vi.mock('$app/state', () => ({
	navigating: { to: null },
	page: { url: new URL('http://localhost/settings/plan'), route: { id: '/(app)/settings/plan' }, state: {} },
}));
vi.mock('$app/navigation', () => ({
	afterNavigate: () => {},
	beforeNavigate: () => {},
	goto: async () => {},
	invalidate: async () => {},
	invalidateAll: async () => {},
	preloadData: async () => ({ type: 'error', status: 500 }),
	pushState: () => {},
	replaceState: () => {},
}));

const popup = () =>
	render(SettingsPopup, {
		person: { name: 'Siti Rahayu' },
		plan: 'Free',
		workspaces: [],
		theme: 'light',
		phone: false,
		onSignOut: () => {},
		section: createRawSnippet(() => ({ render: () => '<p>Paket dan pemakaian</p>' })),
	});
const box = (part: string) => document.querySelector(part)!.getBoundingClientRect();

afterEach(() => page.viewport(1280, 800));

describe('the settings popup before the page knows its width', () => {
	it('gives the open page the whole of a narrow window, without the menu beside it', async () => {
		await page.viewport(390, 844);
		await popup();
		await expect.element(page.getByText('Paket dan pemakaian')).toBeVisible();
		expect(box('.sp-nav').width).toBe(0);
		expect([box('.sp-main').left, box('.sp-main').width, box('.sp-main').height]).toEqual([0, 390, 844]);
	});

	it('keeps the menu beside the page from a tablet up', async () => {
		await page.viewport(768, 1024);
		await popup();
		await expect.element(page.getByText('Paket dan pemakaian')).toBeVisible();
		expect(box('.sp-nav').width).toBe(208);
	});

	it('traps Tab and Shift+Tab focus inside the modal dialog', async () => {
		await page.viewport(1280, 800);
		await popup();
		const dialog = document.querySelector('[data-settings-popup]')!;
		const focusables = [...dialog.querySelectorAll<HTMLElement>('a[href], button:not([disabled])')];
		expect(focusables.length).toBeGreaterThan(2);
		const first = focusables[0];
		const last = focusables[focusables.length - 1];
		last.focus();
		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true }));
		expect(document.activeElement).toBe(first);
		window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true }));
		expect(document.activeElement).toBe(last);
	});
});
