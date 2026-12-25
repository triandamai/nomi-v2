import { describe, expect, it, vi } from 'vitest';

const appNavigation = vi.hoisted(() => ({ invalidate: vi.fn(async () => {}), invalidateAll: vi.fn(async () => {}) }));
vi.mock('$app/navigation', () => appNavigation);
const appState = vi.hoisted(() => ({ page: { url: new URL('http://localhost/chat/1') }, navigating: { to: null as { url: URL } | null } }));
vi.mock('$app/state', () => appState);

const { invalidate, isSettingsPath, sectionFile, settingsPage, settingsPopup, refreshInBackground } = await import('./popup.svelte');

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

	it('does not surface invalidation aborts when navigation replaces the current page', async () => {
		const navigationError = new Error('navigation aborted');
		appNavigation.invalidate.mockRejectedValueOnce(navigationError);
		await expect(refreshInBackground('app:plan')).resolves.toBeUndefined();
	});

	it('reads the section again after a save, and forgets what was unsaved', async () => {
		appNavigation.invalidate.mockResolvedValue(undefined);
		settingsPopup.reload = vi.fn(async () => {});
		settingsPopup.unsaved = true;
		await invalidate('app:general');
		expect(settingsPopup.reload).toHaveBeenCalledOnce();
		expect(settingsPopup.unsaved).toBe(false);
		settingsPopup.reload = null;
	});
});
