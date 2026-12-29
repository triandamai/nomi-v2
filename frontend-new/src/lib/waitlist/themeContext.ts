import { getContext, setContext } from 'svelte';

export type PublicThemeState = {
	readonly current: 'light' | 'dark';
	toggle: () => Promise<void>;
};

const PUBLIC_THEME_KEY = Symbol('nomi.publicTheme');

export function setPublicThemeContext(state: PublicThemeState): PublicThemeState {
	return setContext(PUBLIC_THEME_KEY, state);
}

export function getPublicThemeContext(): PublicThemeState | undefined {
	return getContext<PublicThemeState | undefined>(PUBLIC_THEME_KEY);
}
