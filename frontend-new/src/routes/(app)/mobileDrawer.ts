import { getContext, setContext } from 'svelte';

export type MobileDrawerControl = {
	readonly isOpen: boolean;
	readonly unread: number;
	open: () => void;
	close: () => void;
	toggle: () => void;
};

const KEY = Symbol('nomi:mobile-drawer');

export function setMobileDrawer(control: MobileDrawerControl): MobileDrawerControl {
	return setContext(KEY, control);
}

export function getMobileDrawer(): MobileDrawerControl | null {
	return getContext<MobileDrawerControl | undefined>(KEY) ?? null;
}
