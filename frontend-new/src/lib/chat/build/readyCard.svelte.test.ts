import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import ReadyCard from './ReadyCard.svelte';

const pages = [
	{ name: 'Kasir', path: '/kasir' },
	{ name: 'Laporan harian', path: '/laporan' },
];

async function draw(props: Record<string, unknown> = {}, width = 440) {
	await page.viewport(width < 440 ? 390 : 1000, 800);
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.width = `${width}px`;
	document.body.append(target);
	const calls = { onopen: vi.fn(), onShare: vi.fn(), onPublish: vi.fn(), onLooks: vi.fn(), onRetry: vi.fn(), onHelp: vi.fn() };
	await render(ReadyCard, { target, props: { pages, leftOut: [], problems: [], first: true, newest: true, ...calls, ...props } as never });
	return { target, ...calls };
}

const buttons = (target: HTMLElement) => [...target.querySelectorAll('[data-actions] :is(button, a)')].map((one) => one.textContent?.trim());

afterEach(() => vi.restoreAllMocks());

describe('the first version is ready', () => {
	it('names the pages, and a page opens in the app beside the chat', async () => {
		const { onopen } = await draw({ leftOut: ['Stok bahan'] });
		await expect.element(page.getByText('Ready to try')).toBeVisible();
		await expect.element(page.getByText('Stok bahan')).toBeVisible();
		await page.getByRole('button', { name: 'Open Laporan harian' }).click();
		expect(onopen).toHaveBeenCalledExactlyOnceWith('/laporan');
	});

	it('Bagikan is the first button', async () => {
		const { target, onLooks } = await draw();
		expect(buttons(target)).toEqual(['Share', 'Publish', 'See other looks']);
		await page.getByRole('button', { name: 'See other looks' }).click();
		expect(onLooks).toHaveBeenCalledOnce();
	});

	it('shows only what the person can do now', async () => {
		const { target } = await draw({ onShare: undefined, onPublish: undefined });
		expect(buttons(target)).toEqual(['See other looks']);
	});

	it('it never says ready while something is broken', async () => {
		const { target, onRetry } = await draw({ problems: ['Laporan belum menghitung uang kembalian'] });
		await expect.element(page.getByText('Not everything works yet')).toBeVisible();
		await expect.element(page.getByText('Laporan belum menghitung uang kembalian')).toBeVisible();
		expect(target.textContent).not.toContain('Ready to try');
		expect(buttons(target)).toEqual(['Try again', 'Ask the Nomi team for help']);
		await page.getByRole('button', { name: 'Try again' }).click();
		expect(onRetry).toHaveBeenCalledOnce();
	});

	it('stacks its buttons on a phone, each easy to press', async () => {
		const { target } = await draw({}, 358);
		const boxes = [...target.querySelectorAll('[data-actions] button')].map((one) => one.getBoundingClientRect());
		expect(new Set(boxes.map((box) => Math.round(box.left))).size).toBe(1);
		expect(boxes.every((box) => box.width > 250 && box.height >= 44)).toBe(true);
	});
});

describe('after that', () => {
	it('after a small change there is no big card', async () => {
		const { target, onopen } = await draw({ first: false, pages: [pages[0]] });
		expect(target.querySelector('[data-card]')).toBeNull();
		expect(buttons(target)).toEqual([]);
		await expect.element(page.getByText('Ready to try')).toBeVisible();
		await page.getByRole('button', { name: 'Open Kasir' }).click();
		expect(onopen).toHaveBeenCalledExactlyOnceWith('/kasir');
	});

	it('still names what is missing, without offering other looks', async () => {
		const { target } = await draw({ first: false, leftOut: ['Cetak struk'] });
		await expect.element(page.getByText('Cetak struk')).toBeVisible();
		expect(buttons(target)).toEqual(['Share', 'Publish']);
	});

	it('an earlier card keeps its pages and loses its buttons', async () => {
		const { target } = await draw({ newest: false });
		await expect.element(page.getByRole('button', { name: 'Open Kasir' })).toBeVisible();
		expect(buttons(target)).toEqual([]);
	});
});
