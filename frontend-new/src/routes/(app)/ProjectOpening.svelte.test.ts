import { beforeEach, describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import { m } from '$lib/paraglide/messages';
import { opening } from '$lib/projects/opening.svelte';
import ProjectOpening from './ProjectOpening.svelte';

const TEXT = 'Bikinkan aplikasi kasir untuk Kopi Teduh, ada menu, pesanan, dan laporan harian.';

beforeEach(() => {
	opening.text = null;
	opening.draft = '';
});

describe('the project while it opens', () => {
	it.each([
		['desktop light', 1280, 800, 'light'],
		['desktop dark', 1280, 800, 'dark'],
		['tablet light', 820, 1180, 'light'],
		['phone dark', 390, 844, 'dark'],
	] as const)('no grey box on the opening screen (%s)', async (_, width, height, theme) => {
		await page.viewport(width, height);
		const { container } = await render(ProjectOpening, { text: TEXT, theme });
		await expect.element(page.getByText(TEXT)).toBeVisible();
		await expect.element(page.getByRole('status').first()).toHaveTextContent(m.opening_koda_reading());
		expect(container.querySelectorAll('.nv-skel').length).toBe(0);
		expect(container.textContent).not.toContain(m.preview_place());
		expect(container.textContent).not.toContain('%');
		await expect.element(page.getByRole('textbox')).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(width);
	});

	it('text typed while opening is still there afterwards', async () => {
		await page.viewport(1280, 800);
		const { unmount } = await render(ProjectOpening, { text: TEXT, theme: 'dark' });
		const box = page.getByRole('textbox');
		await userEvent.fill(box, 'Tambahkan tombol QRIS');
		expect(opening.draft).toBe('Tambahkan tombol QRIS');
		unmount();
		expect(opening.draft).toBe('Tambahkan tombol QRIS');
	});

	it('the project page takes over without anything moving', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(ProjectOpening, { text: TEXT, theme: 'dark' });
		const topbar = container.querySelector<HTMLElement>('.po-topbar')!.getBoundingClientRect();
		const chatLeft = container.querySelector<HTMLElement>('.po-topbar-left')!.getBoundingClientRect();
		const chatPane = container.querySelector<HTMLElement>('.po-chat')!.getBoundingClientRect();
		const stage = container.querySelector<HTMLElement>('[data-opening-stage]')!.getBoundingClientRect();
		expect(topbar.height).toBeGreaterThanOrEqual(52);
		expect(Math.abs(chatLeft.width - 351)).toBeLessThanOrEqual(2);
		expect(Math.abs(chatPane.width - 350)).toBeLessThanOrEqual(2);
		expect(stage.left).toBeGreaterThanOrEqual(chatPane.right);
		expect(stage.width).toBeGreaterThan(400);
	});

	it('is only the chat on a phone, nothing cut off', async () => {
		await page.viewport(320, 568);
		const { container } = await render(ProjectOpening, { text: 'a'.repeat(400), theme: 'dark' });
		expect(container.querySelectorAll('.nv-skel').length).toBe(0);
		expect(container.querySelector<HTMLElement>('[data-opening-stage]')?.offsetParent ?? null).toBeNull();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(320);
	});
});
