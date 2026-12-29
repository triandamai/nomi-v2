import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { pageAddress, previewFrame, typedPath } from './previewFrame';
import { PreviewFrames } from './previewFrames.svelte';

const BASE = 'https://preview.example/?token=t0k';
let page = '/';

beforeEach(() => {
	vi.useFakeTimers();
	page = '/';
});
afterEach(() => void vi.useRealTimers());

function open(version: number | null = 1) {
	const frames = new PreviewFrames(() => page);
	frames.serve(BASE, version);
	frames.loaded(frames.front!.key);
	frames.ready(frames.front!.key);
	return frames;
}

const comes = (frames: PreviewFrames, version: number, ok = true) => {
	frames.answered({ version, ok });
	vi.advanceTimersByTime(300);
};

describe('the app on screen', () => {
	it('a broken version never replaces a good one', () => {
		const frames = open();
		comes(frames, 2, false);
		expect(frames.back, 'one that does not compile is not even loaded').toBeNull();
		comes(frames, 3);
		frames.loaded(frames.back!.key);
		expect(frames.front!.version, 'the page has not said it runs').toBe(1);
		vi.advanceTimersByTime(2000);
		expect([frames.front!.version, frames.back]).toEqual([1, null]);
	});

	it('loads the page again after the app was started again at the same address', () => {
		const frames = open();
		const before = frames.front!;
		frames.serve(BASE, 1);
		expect(frames.back, 'nothing happened to it').toBeNull();
		frames.restarting();
		frames.serve(BASE, 1);
		expect(frames.back!.url).toBe(before.url);
		frames.ready(frames.back!.key);
		expect(frames.front).not.toBe(before);
		frames.serve(BASE, 1);
		expect(frames.back, 'once is enough').toBeNull();
	});

	it('shows the new version once it runs, never before', () => {
		const frames = open();
		comes(frames, 2);
		const next = frames.back!;
		expect([frames.front!.version, next.version]).toEqual([1, 2]);
		frames.ready(next.key);
		expect([frames.front, frames.back]).toEqual([next, null]);
	});

	it('the page you were on stays open after an update', () => {
		const frames = open();
		page = '/menu?kategori=kopi#atas';
		comes(frames, 2);
		expect(frames.back!.url).toBe('https://preview.example/menu?token=t0k&kategori=kopi#atas');
	});

	it('opens another page behind the one on screen, then shows it', () => {
		const frames = open();
		const before = frames.front;
		frames.open('/laporan');
		expect([frames.front, frames.back!.url]).toEqual([before, 'https://preview.example/laporan?token=t0k']);
		frames.ready(frames.back!.key);
		expect(frames.front!.url).toBe('https://preview.example/laporan?token=t0k');
	});

	it('ten updates in a row load the newest one only', () => {
		const frames = open();
		for (let version = 2; version <= 11; version += 1) frames.answered({ version, ok: true });
		vi.advanceTimersByTime(300);
		expect(frames.back!.version).toBe(11);
		for (let version = 12; version <= 21; version += 1) comes(frames, version);
		expect(frames.back!.version, 'the one that is loading may finish').toBe(11);
		frames.ready(frames.back!.key);
		expect([frames.front!.version, frames.back!.version]).toEqual([11, 21]);
		frames.ready(frames.back!.key);
		expect([frames.front!.version, frames.back]).toEqual([21, null]);
	});

	it('does not load what is already there', () => {
		const frames = open(4);
		comes(frames, 4);
		comes(frames, 3);
		expect(frames.back).toBeNull();
	});

	it('an app that cannot tell us it runs is shown when it has loaded', () => {
		const frames = new PreviewFrames(() => page);
		frames.serve(BASE, 1);
		frames.loaded(frames.front!.key);
		comes(frames, 2);
		frames.loaded(frames.back!.key);
		expect(frames.front!.version).toBe(2);
	});

	it('a new address loads behind the old one, and falling asleep takes it away', () => {
		const frames = open();
		frames.serve('https://other.example/', 5);
		const moved = frames.back!;
		expect([frames.front!.version, moved.url]).toEqual([1, 'https://other.example/']);
		frames.loaded(moved.key);
		expect(frames.front!.version).toBe(1);
		vi.advanceTimersByTime(2000);
		expect(frames.front, 'the old address is gone, so this one is shown even when it stays silent').toEqual(moved);
		frames.clear();
		expect(frames.shown).toEqual([]);
	});
});

describe('what is said next to it', () => {
	const now = { url: BASE, phase: 'running' as const, starter: false, nextLoading: false };

	it('the starter label goes away with Koda’s first change', () => {
		expect(previewFrame({ ...now, starter: true, nextLoading: true }).note).toBe('starter');
		expect(previewFrame({ ...now, nextLoading: true }).note).toBe('updating');
		expect(previewFrame(now)).toEqual({ url: BASE, note: null });
	});

	it('says asleep only when there is nothing to look at', () => {
		expect(previewFrame({ ...now, url: null, phase: 'waking' })).toEqual({ url: null, note: 'asleep' });
		expect(previewFrame({ ...now, url: null, phase: 'stopped' }).note).toBe('asleep');
		expect(previewFrame({ ...now, url: null, phase: 'failed' }).note).toBeNull();
	});
});

it('keeps the secret part of an address, and never leaves the app', () => {
	expect(pageAddress('/projects/p/sandbox/preview/~g/', '/menu')).toBe('/projects/p/sandbox/preview/~g/menu');
	expect(pageAddress(BASE, '/')).toBe(BASE);
	expect(pageAddress(BASE, '//evil.example/')).toBe(BASE);
	expect(pageAddress(BASE, '/?token=old&tab=menu')).toBe('https://preview.example/?token=t0k&tab=menu');
});

describe('a page typed into the address', () => {
	it.each([
		['/menu', '/menu'],
		['  menu/kopi?ukuran=besar#atas ', '/menu/kopi?ukuran=besar#atas'],
		['', '/'],
		['?q=kopi', '/?q=kopi'],
		['https://warung.example/laporan?bulan=6', '/laporan?bulan=6'],
		['//evil.example/a', '/evil.example/a'],
		['javascript:alert(1)', '/javascript:alert(1)'],
	])('%s opens %s', (typed, path) => {
		expect(typedPath(typed)).toBe(path);
	});

	it('stays inside the preview it was typed into', () => {
		expect(pageAddress('/projects/p1/preview/~g/', typedPath('../../../settings'))).toBe('/projects/p1/preview/~g/settings');
	});
});
