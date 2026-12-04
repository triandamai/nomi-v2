import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import { createRawSnippet } from 'svelte';
import StudioHeader from './StudioHeader.svelte';
import SlideThumb from './SlideThumb.svelte';
import SlideNav from './SlideNav.svelte';
import StudioNotes from './StudioNotes.svelte';
import { tokenBackground } from '../test-utils';

// Design System / Sora Studio → Deck & video: Studio / Header (lvB7p), Slide Thumb (I3Q2e, Current
// whfVe), Slide Nav (hTkzP) and Notes (a1eVwP).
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
});
