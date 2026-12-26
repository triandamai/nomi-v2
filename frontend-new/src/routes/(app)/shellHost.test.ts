import { describe, expect, it } from 'vitest';
import { ShellHost } from './shellHost.svelte';

const shown = () => ({ streaming: true, onNewChat: undefined, drawerOpen: false, searchOpen: false });

describe('ShellHost', () => {
	it('opens the drawer and search of the page inside it, and keeps its own while no page is there', () => {
		const host = new ShellHost();
		host.drawerOpen = true;
		expect([host.drawerOpen, host.streaming]).toEqual([true, false]);
		const home = shown();
		const leaveHome = host.attach(home);
		expect([host.drawerOpen, host.streaming]).toEqual([false, true]);
		host.searchOpen = true;
		expect(home.searchOpen).toBe(true);
		leaveHome();
		expect([host.searchOpen, host.streaming]).toEqual([false, false]);
	});

	it('keeps the page that arrived when the one before leaves after it', () => {
		const host = new ShellHost();
		const leaveHome = host.attach(shown());
		host.attach({ ...shown(), searchOpen: true });
		leaveHome();
		expect(host.searchOpen).toBe(true);
	});
});
