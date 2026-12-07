import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import { createRawSnippet } from 'svelte';
import StudioHeader from './StudioHeader.svelte';
import SlideThumb from './SlideThumb.svelte';
import SlideNav from './SlideNav.svelte';
import StudioNotes from './StudioNotes.svelte';
import StudioSceneRow from './StudioSceneRow.svelte';
import StudioPlayerControls from './StudioPlayerControls.svelte';
import { tokenBackground } from '../test-utils';

// Design System / Sora Studio → Deck & video: Studio / Header (lvB7p), Slide Thumb (I3Q2e, Current
// whfVe), Slide Nav (hTkzP), Notes (a1eVwP), Scene Row (oPftm, Current RKx5g) and Player Controls
// (SiDD2).
const box = (element: Element) => element.getBoundingClientRect();
const snippet = (html: string) => createRawSnippet(() => ({ render: () => html }));

describe('the Studio’s parts', () => {
	it('heads the Studio with its title, its line, and its actions at the end', async () => {
		await render(StudioHeader, { title: 'Pitch deck for the bank', sub: '12 slides · version 4', actions: snippet('<button>Approve v4</button>') });
		await expect.element(page.getByRole('heading', { name: 'Pitch deck for the bank' })).toBeVisible();
		await expect.element(page.getByText('12 slides · version 4')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Approve v4' })).toBeVisible();
	});

	it('lists a slide with its number, the current one marked', async () => {
		const onpick = vi.fn();
		const { container } = await render(SlideThumb, { number: 3, title: 'The menu', current: true, onpick, slide: snippet('<div>slide</div>') });
		const button = page.getByRole('button', { name: 'Slide 3: The menu' });
		await expect.element(button).toHaveAttribute('aria-current', 'true');
		expect(getComputedStyle(button.element()).backgroundColor).toBe(tokenBackground('nm-surface-2'));
		const frame = container.querySelector('[data-part="slide"]')!;
		expect([box(frame).width, box(frame).height]).toEqual([112, 63]);
		await button.click();
		expect(onpick).toHaveBeenCalledOnce();
	});

	it('steps through the slides and says where it is', async () => {
		const onprev = vi.fn();
		const onnext = vi.fn();
		await render(SlideNav, { index: 2, count: 12, onprev, onnext });
		await expect.element(page.getByText('3 / 12')).toBeVisible();
		await page.getByRole('button', { name: 'Next slide' }).click();
		await page.getByRole('button', { name: 'Previous slide' }).click();
		expect([onprev.mock.calls.length, onnext.mock.calls.length]).toEqual([1, 1]);
		await render(SlideNav, { index: 0, count: 1, onprev, onnext });
		await expect.element(page.getByRole('button', { name: 'Previous slide' }).last()).toBeDisabled();
	});

	it('shows a slide’s speaker notes, or says it has none', async () => {
		await render(StudioNotes, { notes: 'Point at the price board.' });
		await expect.element(page.getByText('Point at the price board.')).toBeVisible();
		await render(StudioNotes, { notes: '' });
		await expect.element(page.getByText('This slide has no notes.')).toBeVisible();
	});

	it('names a scene’s notes when it has them, or says it has none', async () => {
		await render(StudioNotes, { notes: 'Close on the kopi.', label: 'Scene 3 · Pre-order · 5s', none: 'This scene has no notes.' });
		await expect.element(page.getByRole('region', { name: 'Scene 3 · Pre-order · 5s' })).toBeVisible();
		await render(StudioNotes, { notes: '', label: 'Scene 1 · Intro · 3s', none: 'This scene has no notes.' });
		await expect.element(page.getByText('This scene has no notes.')).toBeVisible();
	});

	it('lists a scene with when it starts, its name and its length, the current one marked', async () => {
		const onpick = vi.fn();
		await render(StudioSceneRow, { number: 3, at: '00:07', name: 'Pre-order', length: '5s', current: true, onpick });
		const row = page.getByRole('button', { name: 'Scene 3: Pre-order, at 00:07, 5s' });
		await expect.element(row).toHaveAttribute('aria-current', 'true');
		expect(getComputedStyle(row.element()).backgroundColor).toBe(tokenBackground('nm-surface-2'));
		expect(box(row.element()).height).toBe(33);
		expect(getComputedStyle(page.getByText('Pre-order').element()).fontWeight).toBe('500');
		expect(getComputedStyle(page.getByText('00:07').element()).fontFamily).toContain('Mono');
		await row.click();
		expect(onpick).toHaveBeenCalledOnce();
		await render(StudioSceneRow, { number: 1, at: '00:00', name: 'Intro', length: '3s', onpick });
		const plain = page.getByRole('button', { name: 'Scene 1: Intro, at 00:00, 3s' });
		expect(plain.element().getAttribute('aria-current')).toBeNull();
		expect(getComputedStyle(page.getByText('Intro').element()).fontWeight).toBe('400');
	});

	it('plays, pauses, restarts and seeks, with the scenes as the scrubber’s parts', async () => {
		const handlers = { onplay: vi.fn(), onpause: vi.fn(), onrestart: vi.fn(), onseek: vi.fn(), onfullscreen: vi.fn() };
		const scenes = [{ start: 0, duration: 3000 }, { start: 3000, duration: 4000 }, { start: 7000, duration: 5000 }];
		const { container, rerender } = await render(StudioPlayerControls, { time: 8000, duration: 12000, playing: true, scenes, spec: '1080p · 30 fps', ...handlers });
		await expect.element(page.getByText('00:08 / 00:12')).toBeVisible();
		await expect.element(page.getByText('1080p · 30 fps')).toBeVisible();
		await page.getByRole('button', { name: 'Pause' }).click();
		await page.getByRole('button', { name: 'Play from the start' }).click();
		await page.getByRole('button', { name: 'Full screen' }).click();
		expect([handlers.onpause, handlers.onrestart, handlers.onfullscreen].map((f) => f.mock.calls.length)).toEqual([1, 1, 1]);

		const parts = [...container.querySelectorAll('[data-part="scene"]')];
		expect(parts.map((part) => box(part).height)).toEqual([4, 4, 4]);
		const widths = parts.map((part) => box(part).width);
		expect(Math.round(widths[1] / widths[0] * 100) / 100).toBeCloseTo(4 / 3, 1);
		expect(box(parts[1]).left - box(parts[0]).right).toBe(3);
		expect(getComputedStyle(parts[0]).backgroundColor).toBe(tokenBackground('nm-text'));
		expect(getComputedStyle(parts[2]).backgroundColor).toBe(tokenBackground('nm-border-strong'));
		const playhead = container.querySelector('[data-part="playhead"]')!;
		expect([box(playhead).width, box(playhead).height]).toEqual([12, 12]);

		const slider = page.getByRole('slider', { name: 'Position in the video' });
		await expect.element(slider).toHaveAttribute('aria-valuetext', '00:08 of 00:12');
		(slider.element() as HTMLInputElement).focus();
		await userEvent.keyboard('{ArrowRight}');
		expect(handlers.onseek).toHaveBeenCalled();

		await rerender({ playing: false });
		await page.getByRole('button', { name: 'Play', exact: true }).click();
		expect(handlers.onplay).toHaveBeenCalledOnce();
		expect(box(container.firstElementChild!).height).toBe(54);
	});
});
