import { invalidate as invalidateApp, invalidateAll as invalidateAppAll } from '$app/navigation';
import { navigating, page } from '$app/state';

export const ACCOUNT = '/settings/general';

export const isSettingsPath = (path: string) => path === '/settings' || path.startsWith('/settings/');

export function sectionFile(path: string, files: readonly string[]): string | null {
	const inside = path.replace(/^\/settings\//, '').replace(/\/$/, '');
	const exact = `./settings/${inside}/+page.svelte`;
	if (files.includes(exact)) return exact;
	const [group, id, ...rest] = inside.split('/');
	const byId = `./settings/${group}/[id]/+page.svelte`;
	return id && !rest.length && files.includes(byId) ? byId : null;
}

class SettingsPopup {
	url = $state.raw<URL | null>(null);
	unsaved = $state(false);
	reload: (() => Promise<void>) | null = null;
}

export const settingsPopup = new SettingsPopup();

export const settingsPage = {
	get url(): URL {
		return settingsPopup.url ?? page.url;
	},
};

async function refreshed(app: Promise<void>) {
	try {
		await app;
	} catch (error) {
		if (error instanceof Error && error.message === 'navigation aborted') return;
		throw error;
	}
	settingsPopup.unsaved = false;
	await settingsPopup.reload?.();
}

export const invalidate = (dependency: string) => refreshed(invalidateApp(dependency));
export const invalidateAll = () => refreshed(invalidateAppAll());

export async function refreshInBackground(dependency: string) {
	if (navigating.to) return;
	try {
		await invalidateApp(dependency);
	} catch (error) {
		if (error instanceof Error && error.message === 'navigation aborted') return;
		throw error;
	}
	if (navigating.to) return;
	await settingsPopup.reload?.();
}
