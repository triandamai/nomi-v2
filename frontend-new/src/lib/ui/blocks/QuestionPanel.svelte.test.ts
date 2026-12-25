import type { ComponentProps } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import '../tokens.css';
import QuestionPanel from './QuestionPanel.svelte';

const who = { title: 'Siapa yang pakai kasirnya?', options: [{ title: 'Aku sendiri', recommended: true }, { title: 'Beberapa kasir', detail: 'Tiap orang punya akun sendiri' }] };
const pay = { title: 'Pelanggan bayar pakai apa?', multiple: true, options: [{ title: 'Tunai' }, { title: 'QRIS' }, { title: 'Transfer bank' }] };

async function open(question: ComponentProps<typeof QuestionPanel>['question'], width: number, props: object = {}) {
	await page.viewport(Math.max(width, 320), 800);
	const target = document.createElement('div');
	target.dataset.nvRoot = '';
	target.style.width = `${width}px`;
	document.body.append(target);
	const given = { question, step: 0, total: 3, picked: [] as string[], onpick: vi.fn(), onback: vi.fn(), onclose: vi.fn(), ...props };
	const view = await render(QuestionPanel, { target, props: given });
	return { ...given, target, view };
}

const boxes = (target: HTMLElement) => [...target.querySelectorAll<HTMLElement>('[data-option]')].map((option) => option.getBoundingClientRect());

describe('QuestionPanel', () => {
	it.each([264, 296, 366, 400])('puts every answer on its own full-width row at %i wide, short ones too', async (width) => {
		const { target } = await open(pay, width);
		const rows = boxes(target);
		expect(new Set(rows.map((row) => Math.round(row.left))).size).toBe(1);
		expect(new Set(rows.map((row) => Math.round(row.top))).size).toBe(3);
		for (const row of rows) {
			expect(row.width).toBeGreaterThan(width - 4);
			expect(row.height).toBeGreaterThanOrEqual(44);
		}
	});

	it('sets answers side by side only when there is room, all the same size', async () => {
		const { target } = await open(who, 694);
		const [first, second] = boxes(target);
		expect(first.top).toBe(second.top);
		expect(first.height).toBe(second.height);
		expect(Math.abs(first.width - second.width)).toBeLessThan(1);
	});

	it('never leaves one answer alone on a second row', async () => {
		const four = { title: 'Mau mulai dari mana?', options: ['Menu', 'Stok', 'Laporan', 'Karyawan'].map((title) => ({ title })) };
		const { target } = await open(four, 694);
		const perRow = Object.values(Object.groupBy(boxes(target), (box) => String(Math.round(box.top)))).map((row) => row!.length);
		expect(perRow).toEqual([2, 2]);
	});

	it('gives a long question the full width and cuts nothing off', async () => {
		const { target } = await open({ title: 'Bagaimana pelangganmu biasanya membayar belanjaannya di warung setiap hari?', options: [{ title: 'Pembayarannyadengantransferantarbankyangpanjangsekali', recommended: true }, { title: 'Tunai', detail: 'Uang pas atau kembalian' }] }, 264, { step: 1 });
		const panel = target.querySelector('section')!;
		expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth);
		expect(page.getByRole('heading').element().getBoundingClientRect().width).toBeGreaterThan(240);
		for (const button of target.querySelectorAll('button')) expect(button.getBoundingClientRect().right).toBeLessThanOrEqual(panel.getBoundingClientRect().right + 1);
	});

	it('scrolls many answers inside itself on a short screen', async () => {
		const many = { title: 'Jenis usahanya apa?', options: Array.from({ length: 12 }, (_, index) => ({ title: `Usaha ${index + 1}` })) };
		const { target } = await open(many, 296);
		document.documentElement.style.setProperty('--viewport-height', '420px');
		expect(target.querySelector('section')!.getBoundingClientRect().height).toBeLessThan(230);
		document.documentElement.style.removeProperty('--viewport-height');
	});

	it('answers with the keyboard and says which ticks are on', async () => {
		const { onpick } = await open(pay, 366, { picked: ['QRIS'] });
		await expect.element(page.getByRole('button', { name: 'QRIS' })).toHaveAttribute('aria-pressed', 'true');
		await expect.element(page.getByText('Pick as many as you like')).toBeVisible();
		(page.getByRole('button', { name: 'Tunai' }).element() as HTMLElement).focus();
		await userEvent.keyboard('{Enter}');
		expect(onpick).toHaveBeenCalledExactlyOnceWith('Tunai');
	});

	it('goes back only when there is a question before', async () => {
		const { view, onback, onclose, ...props } = await open(who, 366);
		await expect.element(page.getByText('1 of 3')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Previous question' })).not.toBeInTheDocument();
		await view.rerender({ ...props, onback, onclose, step: 1 });
		await page.getByRole('button', { name: 'Previous question' }).click();
		expect(onback).toHaveBeenCalledOnce();
		await page.getByRole('button', { name: 'Answer later' }).click();
		expect(onclose).toHaveBeenCalledOnce();
	});

	it('writes the way out in words when it is told which ones', async () => {
		const { onclose } = await open(who, 366, { later: 'Nanti' });
		await expect.element(page.getByText('Nanti')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Answer later' })).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'Nanti' }).click();
		expect(onclose).toHaveBeenCalledOnce();
	});
});
