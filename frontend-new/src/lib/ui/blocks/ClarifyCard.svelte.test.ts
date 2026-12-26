import { describe, expect, it, vi } from 'vitest';
import { page, userEvent } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import '../tokens.css';
import { m } from '$lib/paraglide/messages';
import ClarifyCard from './ClarifyCard.svelte';

const pay = { title: 'Bayar pakai apa?', other: true, options: [{ title: 'Tunai + QRIS', recommended: true }, { title: 'Tunai saja' }] };
const who = { title: 'Siapa yang pakai?', options: [{ title: 'Aku sendiri', recommended: true }, { title: 'Beberapa kasir', detail: 'Tiap orang punya akun' }] };
const changed = m.choice_changed({ answer: 'Tunai saja', name: 'Koda' });

async function open(props: object = {}, width = 366) {
	await page.viewport(Math.max(width, 320), 800);
	const target = document.createElement('div');
	target.dataset.nvRoot = '';
	target.style.width = `${width}px`;
	document.body.append(target);
	const onSubmit = vi.fn(async () => true);
	const given = { kind: 'questions' as const, blocking: false, name: 'Koda', questions: [pay, who], answers: [null, null], onSubmit, ...props };
	const view = await render(ClarifyCard, { target, props: given });
	return { target, view, onSubmit, given };
}

const option = (name: string) => page.getByRole('button', { name, exact: false }).first();
const goOn = () => page.getByRole('button', { name: m.choice_go_on() });

describe('a question that doesn’t stop the work', () => {
	it('has the recommended answer chosen from the start', async () => {
		await open();
		await expect.element(option('Tunai + QRIS')).toHaveAttribute('aria-pressed', 'true');
		await expect.element(option('Tunai saja')).toHaveAttribute('aria-pressed', 'false');
		await expect.element(goOn()).toBeEnabled();
	});

	it('sends nothing when it is left alone, and folds once the work went on without it', async () => {
		const { view, onSubmit, given, target } = await open();
		await view.rerender({ ...given, settled: true });
		expect(target.querySelectorAll('[aria-pressed]')).toHaveLength(0);
		await expect.element(page.getByText('Tunai + QRIS', { exact: true })).toBeVisible();
		expect(onSubmit).not.toHaveBeenCalled();
	});

	it('sends every answer with one button, and says who knows once one was changed', async () => {
		const { view, onSubmit, given } = await open();
		await option('Tunai saja').click();
		expect(onSubmit).not.toHaveBeenCalled();
		await goOn().click();
		expect(onSubmit).toHaveBeenCalledWith([['Tunai saja'], ['Aku sendiri']]);
		await view.rerender({ ...given, answers: [['Tunai saja'], ['Aku sendiri']] });
		await expect.element(page.getByText(changed).first()).toBeVisible();
		await expect.element(page.getByText('Aku sendiri', { exact: true })).toBeVisible();
	});

	it('keeps the choice and says so when it couldn’t be sent', async () => {
		await open({ onSubmit: async () => false });
		await option('Tunai saja').click();
		await goOn().click();
		await expect.element(page.getByRole('alert')).toHaveTextContent(m.choice_not_sent());
		await expect.element(option('Tunai saja')).toHaveAttribute('aria-pressed', 'true');
	});

	it('shows somebody else’s answer by itself', async () => {
		const { view, given, target } = await open();
		await option('Beberapa kasir').click();
		await view.rerender({ ...given, answers: [['Tunai saja'], ['Aku sendiri']] });
		await expect.element(page.getByText(changed).first()).toBeVisible();
		expect(target.querySelectorAll('[aria-pressed]')).toHaveLength(0);
	});

	it('keeps an unsent choice while the reply around it is drawn again', async () => {
		const { view, given } = await open();
		await option('Tunai saja').click();
		await view.rerender({ ...given, questions: structuredClone(given.questions), answers: [null, null] });
		await expect.element(option('Tunai saja')).toHaveAttribute('aria-pressed', 'true');
	});

	it('can be changed later, and sends only what is different', async () => {
		const { onSubmit } = await open({ answers: [['Tunai + QRIS'], ['Aku sendiri']] });
		await page.getByRole('button', { name: m.choice_change() }).click();
		await goOn().click();
		expect(onSubmit).not.toHaveBeenCalled();
		await page.getByRole('button', { name: m.choice_change() }).click();
		await option('Tunai saja').click();
		await goOn().click();
		expect(onSubmit).toHaveBeenCalledTimes(1);
	});

	it('takes an answer in the person’s own words', async () => {
		const { onSubmit } = await open();
		await page.getByRole('button', { name: m.choice_other() }).click();
		await userEvent.keyboard('Transfer bank');
		await expect.element(option('Tunai + QRIS')).toHaveAttribute('aria-pressed', 'false');
		await goOn().click();
		expect(onSubmit).toHaveBeenCalledWith([['Transfer bank'], ['Aku sendiri']]);
	});

	it('works with only a keyboard', async () => {
		const { onSubmit, target } = await open({ questions: [pay], answers: [null] });
		await userEvent.keyboard('{Tab}{Tab}{ }');
		await expect.element(option('Tunai saja')).toHaveAttribute('aria-pressed', 'true');
		await userEvent.keyboard('{Tab}{Tab}{Enter}');
		expect(onSubmit).toHaveBeenCalledWith([['Tunai saja']]);
		expect(target.contains(document.activeElement)).toBe(true);
	});

	it.each([264, 366])('puts every answer on its own full-width row at %i wide', async (width) => {
		const { target } = await open({}, width);
		const rows = [...target.querySelectorAll<HTMLElement>('[data-option]')].map((row) => row.getBoundingClientRect());
		expect(new Set(rows.map((row) => Math.round(row.left))).size).toBe(1);
		for (const row of rows) expect(row.height).toBeGreaterThanOrEqual(44);
		expect(target.scrollWidth).toBeLessThanOrEqual(width);
	});
});

describe('a question that does stop the work', () => {
	it('still waits for an answer, with nothing chosen', async () => {
		const { target } = await open({ blocking: undefined, answers: undefined });
		expect(target.querySelectorAll('[aria-checked="true"]')).toHaveLength(0);
		expect(target.textContent).not.toContain(m.choice_go_on());
	});
});
