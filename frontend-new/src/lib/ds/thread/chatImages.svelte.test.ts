import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from '@vitest/browser/context';
import ChatImages from './ChatImages.svelte';

// App / Chat / Image block (jw2h0) and Phone / Chat / Image block (OSklv): the images Sora made in a
// reply, then one mono line on what made them.
const PIXEL = 'data:image/gif;base64,R0lGODlhAQABAAAAACw=';
const images = [1, 2, 3].map((n) => ({ src: PIXEL, alt: `Image ${n} of 3`, downloadHref: `/design-images/c1/${n}.jpg?download` }));
const box = (element: Element) => element.getBoundingClientRect();

describe('ChatImages', () => {
	it('lays a desktop reply’s images two to a row, 356 × 200 and 8 apart, with the line under them', async () => {
		const { container } = await render(ChatImages, { images, meta: '3 images · 2K · gemini · $0.10', onopen: () => {} });
		container.style.width = '720px';
		const tiles = [...container.querySelectorAll('[data-image-tile]')];
		expect(tiles).toHaveLength(3);
		const [a, b, c] = tiles.map(box);
		expect([a.width, a.height]).toEqual([356, 200]);
		expect(b.left - a.right).toBe(8);
		expect(b.top).toBe(a.top);
		expect(c.top - a.bottom).toBe(8);
		expect(c.left).toBe(a.left);
		await expect.element(page.getByText('3 images · 2K · gemini · $0.10')).toBeVisible();
	});

	it('opens an image large and downloads it from its corner', async () => {
		const onopen = vi.fn();
		await render(ChatImages, { images, meta: '3 images', onopen });
		await page.getByRole('button', { name: 'Open image 2' }).click();
		expect(onopen).toHaveBeenCalledWith(1, expect.any(HTMLElement));
		const download = page.getByRole('link', { name: 'Download image 2' });
		await expect.element(download).toHaveAttribute('href', '/design-images/c1/2.jpg?download');
		await expect.element(download).toHaveAttribute('download');
		await expect.element(page.getByRole('img', { name: 'Image 1 of 3' })).toBeInTheDocument();
	});

	it('on a phone gives the first image the width, 200 high, then the rest in pairs 140 high, 6 apart', async () => {
		const { container } = await render(ChatImages, { images, meta: '3 images', phone: true, onopen: () => {} });
		container.style.width = '358px';
		const [a, b, c] = [...container.querySelectorAll('[data-image-tile]')].map(box);
		expect([a.width, a.height]).toEqual([358, 200]);
		expect([b.height, c.height]).toEqual([140, 140]);
		expect(b.top - a.bottom).toBe(6);
		expect(c.left - b.right).toBe(6);
		expect(b.width + c.width + 6).toBe(358);
	});

	it('shows the image still being made as a tile with its real step and time', async () => {
		const { container } = await render(ChatImages, { images: images.slice(0, 2), meta: '2 of 3 images · $0.08', making: { label: 'Making image 3', elapsed: '00:09' }, onopen: () => {} });
		container.style.width = '720px';
		const tiles = [...container.querySelectorAll('[data-image-tile]')];
		expect(tiles).toHaveLength(3);
		expect(tiles[2].getBoundingClientRect().height).toBe(200);
		await expect.element(page.getByText('Making image 3 · 00:09')).toBeVisible();
		await expect.element(page.getByRole('status')).toHaveTextContent('Making image 3 · 00:09');
	});
});
