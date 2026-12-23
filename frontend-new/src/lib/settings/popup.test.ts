import { describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ invalidate: vi.fn(async () => {}), invalidateAll: vi.fn(async () => {}) }));
vi.mock('$app/state', () => ({ page: { url: new URL('http://localhost/chat/1') } }));

const { invalidate, isSettingsPath, sectionFile, settingsPage, settingsPopup } = await import('./popup.svelte');

const FILES = ['./settings/general/+page.svelte', './settings/workspaces/+page.svelte', './settings/workspaces/[id]/+page.svelte'];

describe('the Settings popup', () => {
	it('knows which addresses it opens', () => {
		expect(['/settings', '/settings/plan', '/settingsx', '/projects/1/settings'].map(isSettingsPath)).toEqual([true, true, false, false]);
	});

	it('finds the page behind a section, with or without an id', () => {
		expect(sectionFile('/settings/general', FILES)).toBe(FILES[0]);
		expect(sectionFile('/settings/workspaces', FILES)).toBe(FILES[1]);
		expect(sectionFile('/settings/workspaces/7f3', FILES)).toBe(FILES[2]);
		expect(sectionFile('/settings/workspaces/7f3/more', FILES)).toBeNull();
		expect(sectionFile('/settings/nothing', FILES)).toBeNull();
	});

	it('gives a section its own address while the app stays on the page underneath', () => {
		expect(settingsPage.url.pathname).toBe('/chat/1');
		settingsPopup.url = new URL('http://localhost/settings/models?connect=openai');
		expect(settingsPage.url.searchParams.get('connect')).toBe('openai');
		settingsPopup.url = null;
	});

	it('reads the section again after a save, and forgets what was unsaved', async () => {
		settingsPopup.reload = vi.fn(async () => {});
		settingsPopup.unsaved = true;
		await invalidate('app:general');
		expect(settingsPopup.reload).toHaveBeenCalledOnce();
		expect(settingsPopup.unsaved).toBe(false);
		settingsPopup.reload = null;
	});
});
