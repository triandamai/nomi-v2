import { beforeEach, describe, expect, it, vi } from 'vitest';
import { leavesByFullLoad, loadsAgainIsolated, loadsAgainShared } from './isolation';

const kept = new Map<string, string>();
const store = { getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => void kept.set(key, value), removeItem: (key: string) => void kept.delete(key) };

describe('running an app in the person’s own browser', () => {
	beforeEach(() => kept.clear());

	it('loads the page again once when it was opened from inside Nomi, so the browser may run the app', () => {
		const reload = vi.fn();
		expect(loadsAgainIsolated('p1', { isolated: false, store, reload })).toBe(true);
		expect(reload).toHaveBeenCalledOnce();
	});

	it('never keeps loading in a browser that can’t', () => {
		const reload = vi.fn();
		loadsAgainIsolated('p1', { isolated: false, store, reload });
		expect(loadsAgainIsolated('p1', { isolated: false, store, reload })).toBe(false);
		expect(reload).toHaveBeenCalledOnce();
	});

	it('goes on at once when the page is ready for it, and may load again the next time', () => {
		const reload = vi.fn();
		loadsAgainIsolated('p1', { isolated: false, store, reload });
		expect(loadsAgainIsolated('p1', { isolated: true, store, reload })).toBe(false);
		expect(loadsAgainIsolated('p1', { isolated: false, store, reload })).toBe(true);
		expect(reload).toHaveBeenCalledTimes(2);
	});
});

describe('joining the sandbox from a page that ran the app in the browser', () => {
	beforeEach(() => kept.clear());

	it('loads the page again once, since an isolated page can’t show the sandbox', () => {
		const reload = vi.fn();
		expect(loadsAgainShared('p1', { isolated: true, store, reload })).toBe(true);
		expect(loadsAgainShared('p1', { isolated: true, store, reload })).toBe(false);
		expect(reload).toHaveBeenCalledOnce();
	});

	it('goes on at once on any other page, and may load again the next time', () => {
		const reload = vi.fn();
		loadsAgainShared('p1', { isolated: true, store, reload });
		expect(loadsAgainShared('p1', { isolated: false, store, reload })).toBe(false);
		expect(loadsAgainShared('p1', { isolated: true, store, reload })).toBe(true);
		expect(reload).toHaveBeenCalledTimes(2);
	});
});

describe('leaving an app that ran in the person’s own browser', () => {
	const inbox = new URL('http://localhost/inbox?tab=all');
	const leaving = (over: object = {}) => ({ type: 'link' as const, to: { url: inbox }, willUnload: false, cancel: vi.fn(), ...over });

	it('loads the next page whole, so sign-in windows and embeds work there again', () => {
		const go = vi.fn();
		const navigation = leaving();
		expect(leavesByFullLoad(navigation, '/projects/p1', { isolated: true, go })).toBe(true);
		expect(navigation.cancel).toHaveBeenCalledOnce();
		expect(go).toHaveBeenCalledWith(inbox.href);
	});

	it.each([
		['the page was never isolated', leaving(), false],
		['the project stays open', leaving({ to: { url: new URL('http://localhost/projects/p1?open=menu') } }), true],
		['the browser already loads a new page', leaving({ willUnload: true }), true],
		['the person goes back in the history', leaving({ type: 'popstate' }), true],
		['the tab closes', leaving({ to: null }), true],
	])('leaves it alone when %s', (_why, navigation, isolated) => {
		const go = vi.fn();
		expect(leavesByFullLoad(navigation, '/projects/p1', { isolated, go })).toBe(false);
		expect(navigation.cancel).not.toHaveBeenCalled();
		expect(go).not.toHaveBeenCalled();
	});
});
