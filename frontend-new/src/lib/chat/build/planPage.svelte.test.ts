import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import type { PlanParts } from '$lib/adapters/build';
import PlanReview from './PlanReview.svelte';

const parts = (change: Partial<PlanParts> = {}): PlanParts => ({
	purpose: 'Mencatat pesanan dan uang masuk tiap hari',
	pages: [
		{ id: 'p1', name: 'Menu', detail: 'Daftar minuman dan harga', status: 'todo', why: null },
		{ id: 'p2', name: 'Laporan', detail: null, status: 'todo', why: null },
	],
	data: 'Pesanan dan menu. Hanya kamu yang bisa melihat',
	look: { summary: 'Hangat, cokelat', colors: ['#6B4226', '#F6EFE7'], font: 'Plus Jakarta Sans' },
	not_included: [],
	assumed: ['Bayar pakai tunai dan QRIS'],
	technical: 'SvelteKit, satu tabel pesanan',
	existing: null,
	...change,
});

type Answer = { status: number; body?: unknown };
let calls: { method: string; url: string; body: Record<string, unknown> }[] = [];

function backend(answers: Answer[] = []) {
	calls = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string, init: RequestInit = {}) => {
			const body = init.body ? JSON.parse(String(init.body)) : {};
			calls.push({ method: init.method ?? 'GET', url, body });
			const next = answers.shift();
			if (next) return Response.json(next.body ?? { message: 'no' }, { status: next.status });
			if (init.method === 'PATCH') return Response.json({ id: 'm1', content_blocks: [{ kind: 'plan', plan_id: 'pl', agent_session_id: 'a', title: body.title, version: body.version + 1, parts: body.parts }] });
			return Response.json({ turn_job_id: 'j1', user_message_id: 'm2' }, { status: 202 });
		}),
	);
}

async function draw(props: Record<string, unknown> = {}, { width = 440, phone = false }: { width?: number; phone?: boolean } = {}) {
	await page.viewport(phone ? width : 1000, phone ? 844 : 900);
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.cssText = `width:${phone ? width - 32 : width}px;padding:16px;box-sizing:content-box`;
	document.body.append(target);
	const onreload = vi.fn();
	const onbuilt = vi.fn();
	const view = await render(PlanReview, { target, props: { api: '/chat/c1/api', title: 'Kasir Warung Kopi', version: 1, parts: parts(), started: false, newest: true, canChange: true, phone, onreload, onbuilt, ...props } as never });
	return { target, view, onreload, onbuilt };
}

const change = (line: string) => page.getByRole('button', { name: `Change “${line}”` });

afterEach(() => vi.unstubAllGlobals());

describe('the plan on one page', () => {
	it('reads from what it is for to what is assumed, and leaves empty parts out', async () => {
		backend();
		const { target } = await draw();
		const headings = [...target.querySelectorAll('h4')].map((one) => one.textContent?.trim());
		expect(headings).toEqual(['What it’s for', 'Pages', 'Data', 'Look', 'What I assumed']);
		await expect.element(page.getByText('SvelteKit, satu tabel pesanan')).not.toBeVisible();
		await page.getByText('Technical details').click();
		await expect.element(page.getByText('SvelteKit, satu tabel pesanan')).toBeVisible();
	});

	it('says what changes and what stays for an app that exists', async () => {
		backend();
		const { target } = await draw({ parts: parts({ pages: [], existing: { changes: ['Tombol bayar jadi hijau'], stays: ['Semua menu'], data: 'Pesanan lama tetap ada' } }) });
		expect([...target.querySelectorAll('h4')].map((one) => one.textContent?.trim()).slice(0, 4)).toEqual(['What it’s for', 'What changes', 'What stays', 'Data already there']);
	});

	it('one line changes and the others stay', async () => {
		backend();
		await draw();
		await change('Laporan').click();
		const field = page.getByRole('textbox', { name: 'Page name' });
		await expect.element(field).toHaveFocus();
		await field.fill('Laporan harian');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByText('Laporan harian')).toBeVisible();
		await expect.element(page.getByText('Changed')).toBeVisible();
		expect(calls).toHaveLength(1);
		expect(calls[0]).toMatchObject({ method: 'PATCH', url: '/chat/c1/api/plan', body: { version: 1, title: 'Kasir Warung Kopi' } });
		const before = parts();
		expect(calls[0].body.parts).toEqual({ ...before, pages: [before.pages[0], { ...before.pages[1], name: 'Laporan harian' }] });
	});

	it('Escape leaves a line as it was, and an empty one is taken out', async () => {
		backend();
		await draw();
		await change('Bayar pakai tunai dan QRIS').click();
		await page.getByRole('textbox', { name: 'What I assumed' }).fill('Tunai saja');
		await userEvent.keyboard('{Escape}');
		await expect.element(page.getByText('Bayar pakai tunai dan QRIS')).toBeVisible();
		expect(calls).toHaveLength(0);
		await change('Bayar pakai tunai dan QRIS').click();
		await page.getByRole('button', { name: 'Remove' }).click();
		await expect.element(page.getByText('Bayar pakai tunai dan QRIS')).not.toBeInTheDocument();
		await vi.waitFor(() => expect((calls[0].body.parts as PlanParts).assumed).toEqual([]));
	});

	it('adds a page, and changes the next line on top of the newest version', async () => {
		backend();
		await draw();
		await page.getByRole('button', { name: 'Add a page' }).click();
		await page.getByRole('textbox', { name: 'Page name' }).fill('Stok');
		await page.getByRole('textbox', { name: 'What’s on it' }).fill('Bahan yang tersisa');
		await page.getByRole('button', { name: 'Save', exact: true }).click();
		await expect.element(page.getByText('Bahan yang tersisa')).toBeVisible();
		await change('Menu').click();
		await page.getByRole('textbox', { name: 'Page name' }).fill('Daftar menu');
		await userEvent.keyboard('{Enter}');
		await vi.waitFor(() => expect(calls.map((call) => call.body.version)).toEqual([1, 2]));
		expect((calls[1].body.parts as PlanParts).pages.map((one) => one.name)).toEqual(['Daftar menu', 'Laporan', 'Stok']);
	});

	it('puts the line back when it can’t be saved', async () => {
		backend([{ status: 500 }]);
		await draw();
		await change('Laporan').click();
		await page.getByRole('textbox', { name: 'Page name' }).fill('Laporan harian');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByText('That change isn’t saved yet. Try again.')).toBeVisible();
		await expect.element(change('Laporan')).toBeVisible();
	});

	it('409 shows the newer version and asks to look again, and nothing is built', async () => {
		backend([{ status: 409 }]);
		const { onreload, onbuilt, view } = await draw();
		await page.getByRole('button', { name: 'Build it now' }).click();
		await expect.element(page.getByText('This plan was just changed. Look at the newest version first.')).toBeVisible();
		expect(onreload).toHaveBeenCalledOnce();
		expect(onbuilt).not.toHaveBeenCalled();
		await view.rerender({ version: 2, parts: parts({ purpose: 'Mencatat pesanan saja' }) });
		await expect.element(page.getByText('Mencatat pesanan saja')).toBeVisible();
		await page.getByRole('button', { name: 'Build it now' }).click();
		await vi.waitFor(() => expect(calls.at(-1)).toMatchObject({ url: '/chat/c1/api/plan/build', body: { version: 2 } }));
	});

	it('Bangun sekarang can be pressed only once', async () => {
		backend();
		const { onbuilt } = await draw();
		const button = page.getByRole('button', { name: 'Build it now' });
		const element = button.element() as HTMLButtonElement;
		element.click();
		element.click();
		await vi.waitFor(() => expect(onbuilt).toHaveBeenCalledOnce());
		expect(calls).toHaveLength(1);
		await expect.element(button).not.toBeInTheDocument();
	});

	it('ticks its pages while Koda builds, and says why one was left out', async () => {
		backend();
		const [menu, report] = parts().pages;
		const { target } = await draw({ started: true, parts: parts({ pages: [{ ...menu, status: 'done' }, { ...report, status: 'left_out', why: 'Butuh data bahan dulu' }] }) });
		await expect.element(page.getByText('Butuh data bahan dulu')).toBeVisible();
		await expect.element(page.getByRole('listitem').first()).toHaveTextContent('done');
		expect(target.querySelector('[data-line]')).toBeNull();
		await expect.element(page.getByText('Pesanan dan menu. Hanya kamu yang bisa melihat')).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'Show the whole plan' }).click();
		await expect.element(page.getByText('Pesanan dan menu. Hanya kamu yang bisa melihat')).toBeVisible();
	});

	it('an earlier version folds into one line', async () => {
		backend();
		const { target } = await draw({ newest: false });
		await expect.element(page.getByText('Earlier plan, version 1')).toBeVisible();
		expect(target.querySelectorAll('h4')).toHaveLength(0);
	});

	it('keeps it for later in one line, and opens it again', async () => {
		backend();
		await draw();
		await page.getByRole('button', { name: 'Save for later' }).click();
		await expect.element(page.getByText('Saved for later')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Build it now' })).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'See the plan' }).click();
		await expect.element(page.getByRole('button', { name: 'Build it now' })).toBeVisible();
	});

	it('someone who may only look can’t change or build it', async () => {
		backend();
		const { target } = await draw({ canChange: false });
		await expect.element(page.getByText('Laporan')).toBeVisible();
		expect(target.querySelector('[data-line]')).toBeNull();
		await expect.element(page.getByRole('button', { name: 'Build it now' })).not.toBeInTheDocument();
	});

	it.each([320, 390])('is a full sheet with the button in reach on a phone %i wide', async (width) => {
		backend();
		await draw({}, { width, phone: true });
		await expect.element(page.getByText('2 pages')).toBeVisible();
		await page.getByRole('button', { name: 'See the plan' }).click();
		const sheet = page.getByRole('dialog');
		await expect.element(sheet.getByText('What it’s for')).toBeVisible();
		await vi.waitFor(() => {
			const box = sheet.getByRole('button', { name: 'Build it now' }).element().getBoundingClientRect();
			expect(box.bottom).toBeLessThanOrEqual(window.innerHeight);
			expect(box.height).toBeGreaterThanOrEqual(44);
			expect(box.width).toBeGreaterThan(width * 0.8);
		});
		for (const line of document.querySelectorAll('[data-line]')) expect(line.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
	});
});
