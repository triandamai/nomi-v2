import { Bell, CalendarClock, Inbox, Settings } from '@lucide/svelte';
import { mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import Icon from '$lib/ds/foundations/Icon.svelte';
import { playIcons } from './iconMotion';

const button = (name: string) => page.getByRole('button', { name });
const playing = (icon: Element) => /\banimate\b/.test(icon.outerHTML);
const moved = new Set<string>();
const moving = (name: string) => playing(button(name).element().querySelector('svg')!);
const settle = () => new Promise((done) => setTimeout(done, 80));
const touch = (name: string, type: string) => button(name).element().dispatchEvent(new PointerEvent(type, { bubbles: true, pointerType: 'touch' }));

const undo: (() => unknown)[] = [];

function press(home: HTMLElement, name: string, icon: typeof Inbox, disabled = false) {
	const target = document.createElement('button');
	target.append(name);
	target.disabled = disabled;
	home.append(target);
	const drawn = mount(Icon, { target, props: { icon } });
	const glyph = target.querySelector('svg')!;
	const watch = new MutationObserver(() => playing(glyph) && moved.add(name));
	watch.observe(glyph, { attributes: true, subtree: true });
	undo.push(() => watch.disconnect(), () => unmount(drawn));
}

beforeEach(async () => {
	moved.clear();
	await userEvent.unhover(document.body);
	const v4 = document.createElement('div');
	v4.dataset.nvRoot = '';
	document.body.append(v4);
	press(v4, 'Inbox', Inbox);
	press(v4, 'Schedule', CalendarClock);
	press(v4, 'Settings', Settings, true);
	press(v4, 'Notifications', Bell);
	const old = document.createElement('div');
	document.body.append(old);
	press(old, 'Elsewhere', Inbox);
	undo.push(playIcons(document), () => v4.remove(), () => old.remove());
});

afterEach(() => {
	undo.splice(0).forEach((step) => step());
	vi.restoreAllMocks();
});

it('moves an icon when the mouse reaches its button, then lets it rest', async () => {
	expect(moved.has('Inbox')).toBe(false);
	await button('Inbox').hover();
	await expect.poll(() => moved.has('Inbox')).toBe(true);
	expect(moved.has('Schedule')).toBe(false);
	await expect.poll(() => moving('Inbox'), { timeout: 2_000 }).toBe(false);
});

it('moves an icon on a tap, but not when a finger only starts to scroll', async () => {
	touch('Schedule', 'pointerover');
	touch('Schedule', 'pointerdown');
	await settle();
	expect(moved.has('Schedule')).toBe(false);
	touch('Schedule', 'pointerup');
	await expect.poll(() => moved.has('Schedule')).toBe(true);
});

it('moves an icon when the keyboard reaches its button', async () => {
	await userEvent.keyboard('{Tab}');
	await expect.poll(() => moved.has('Inbox')).toBe(true);
});

it('keeps still for people who ask for less motion', async () => {
	const real = window.matchMedia.bind(window);
	vi.spyOn(window, 'matchMedia').mockImplementation((query) => (query.includes('reduced-motion') ? ({ matches: true } as MediaQueryList) : real(query)));
	await button('Inbox').hover();
	await settle();
	expect(moved.has('Inbox')).toBe(false);
});

it('moves icons on screens still waiting for v4 too, so the app moves the same everywhere', async () => {
	touch('Elsewhere', 'pointerup');
	await expect.poll(() => moved.has('Elsewhere')).toBe(true);
});

it('leaves disabled buttons alone', async () => {
	touch('Settings', 'pointerup');
	await settle();
	expect(moved.has('Settings')).toBe(false);
});

it('lets a moving icon pass its own edges without being cut off', () => {
	expect(getComputedStyle(button('Notifications').element().querySelector('svg')!).overflow).toBe('visible');
});
