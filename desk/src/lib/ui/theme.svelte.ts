import { browser } from '$app/environment';

const KEY = 'nomi-desk-theme';
export type DeskTheme = 'light' | 'dark';

export const themeState = $state<{ current: DeskTheme }>({ current: 'dark' });

export function initTheme() {
	if (!browser) return;
	let initial: DeskTheme = window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
	try {
		const saved = localStorage.getItem(KEY);
		if (saved === 'light' || saved === 'dark') initial = saved;
	} catch {}
	applyDeskTheme(initial);
}

export function applyDeskTheme(next: DeskTheme) {
	themeState.current = next;
	if (!browser) return;
	document.documentElement.dataset.theme = next;
	try {
		localStorage.setItem(KEY, next);
	} catch {}
}

export function toggleDeskTheme() {
	applyDeskTheme(themeState.current === 'dark' ? 'light' : 'dark');
}
