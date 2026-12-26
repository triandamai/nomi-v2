import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { m } from '$lib/paraglide/messages';
import PictureLine from './PictureLine.svelte';

const DOT = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';
const picture = (alt: string, state: 'waiting' | 'made' | 'failed') => ({ url: DOT, alt, state });

async function draw(pictures: ReturnType<typeof picture>[]) {
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.width = '340px';
	document.body.append(target);
	const view = await render(PictureLine, { target, props: { pictures } });
	return { target, view };
}

describe('PictureLine', () => {
	it('says how many are ready, and shows each one as it arrives', async () => {
		const { target, view } = await draw([picture('Meja bar', 'waiting'), picture('Es kopi susu', 'waiting')]);
		await expect.element(page.elementLocator(target).getByText(m.pictures_making({ count: '2' }))).toBeVisible();
		expect(target.querySelectorAll('img')).toHaveLength(0);
		await view.rerender({ pictures: [picture('Meja bar', 'made'), picture('Es kopi susu', 'waiting')] });
		await expect.element(page.elementLocator(target).getByText(m.pictures_some({ done: '1', count: '2' }))).toBeVisible();
		expect(target.querySelectorAll('img')).toHaveLength(1);
		await view.rerender({ pictures: [picture('Meja bar', 'made'), picture('Es kopi susu', 'made')] });
		await expect.element(page.elementLocator(target).getByText(m.pictures_done({ count: '2' }))).toBeVisible();
	});

	it('says plainly which ones could not be made', async () => {
		const { target } = await draw([picture('Meja bar', 'made'), picture('Es kopi susu', 'failed')]);
		await expect.element(page.elementLocator(target).getByText(m.pictures_not_all())).toBeVisible();
		expect(target.querySelector('[data-state="failed"]')?.getAttribute('aria-label')).toBe('Es kopi susu');
	});

	it('keeps every picture the same size, so nothing jumps when one arrives', async () => {
		const { target, view } = await draw([picture('Meja bar', 'waiting'), picture('Es kopi susu', 'failed')]);
		const sizes = () => [...target.querySelectorAll('.mb-gallery > *')].map((tile) => { const { width, height } = tile.getBoundingClientRect(); return [Math.round(width), Math.round(height)]; });
		const before = sizes();
		await view.rerender({ pictures: [picture('Meja bar', 'made'), picture('Es kopi susu', 'made')] });
		expect(sizes()).toEqual(before);
	});
});
