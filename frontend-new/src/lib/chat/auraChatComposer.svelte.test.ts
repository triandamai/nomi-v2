import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import { m } from '$lib/paraglide/messages';
import AuraChatComposer from './AuraChatComposer.svelte';

async function draw(props: Record<string, unknown> = {}) {
	await page.viewport(900, 700);
	const target = document.createElement('div');
	target.setAttribute('data-nv-root', '');
	target.style.cssText = 'width:440px;margin-top:320px';
	document.body.append(target);
	const onsend = vi.fn();
	const onstop = vi.fn();
	const view = await render(AuraChatComposer, { target, props: { busy: true, whileBusy: 'choose', layout: 'stacked', onsend, onstop, ...props } as never });
	const field = page.getByRole('textbox');
	return { target, onsend, onstop, field, view };
}

describe('writing while Koda works', () => {
	it('Enter sends it for his next step and empties the box', async () => {
		const { onsend, onstop, field } = await draw();
		await field.fill('Tombolnya merah');
		await userEvent.keyboard('{Enter}');
		expect(onsend).toHaveBeenCalledExactlyOnceWith('Tombolnya merah', 'next');
		await expect.element(field).toHaveValue('');
		expect(onstop).not.toHaveBeenCalled();
	});

	it('Option and Enter keeps it for after this work', async () => {
		const { onsend, field } = await draw();
		await field.fill('Tambah laporan');
		await userEvent.keyboard('{Alt>}{Enter}{/Alt}');
		expect(onsend).toHaveBeenCalledExactlyOnceWith('Tambah laporan', 'after');
	});

	it('the small menu says the same two', async () => {
		const { onsend, field } = await draw();
		await field.fill('Tambah laporan');
		await page.getByRole('button', { name: m.send_when() }).click();
		await page.getByRole('menuitem', { name: m.send_after() }).click();
		expect(onsend).toHaveBeenCalledExactlyOnceWith('Tambah laporan', 'after');
	});

	it('Stop needs one tap and stays next to Send', async () => {
		const { onsend, onstop, field } = await draw();
		await field.fill('Tombolnya merah');
		await expect.element(page.getByRole('button', { name: m.composer_send(), exact: true })).toBeEnabled();
		await page.getByRole('button', { name: m.reply_stop() }).click();
		expect(onstop).toHaveBeenCalledOnce();
		expect(onsend).not.toHaveBeenCalled();
		await expect.element(field).toHaveValue('Tombolnya merah');
	});

	it('offers no choice when he isn’t working', async () => {
		const { onsend, field, target } = await draw({ busy: false });
		await field.fill('Buat kasir');
		expect(target.querySelector(`[aria-label="${m.send_when()}"]`)).toBeNull();
		await userEvent.keyboard('{Enter}');
		expect(onsend).toHaveBeenCalledExactlyOnceWith('Buat kasir', undefined);
	});

	it('an ordinary chat keeps one button that turns into Stop', async () => {
		const { target } = await draw({ whileBusy: 'block' });
		expect(target.querySelectorAll('.ac-send-btn')).toHaveLength(1);
		await expect.element(page.getByRole('button', { name: m.reply_stop() })).toBeVisible();
	});
});

describe('Build or Plan in the box', () => {
	it('says the app stays as it is in Plan, and passes the choice on', async () => {
		const onchange = vi.fn();
		const { view } = await draw({ busy: false, mode: { value: 'build', onchange } });
		await expect.element(page.getByText(m.mode_plan_note())).not.toBeInTheDocument();
		await page.getByRole('button', { name: m.mode_aria() }).click();
		await page.getByRole('menuitemradio', { name: m.mode_plan() }).click();
		expect(onchange).toHaveBeenCalledExactlyOnceWith('plan');
		await view.rerender({ mode: { value: 'plan', onchange } } as never);
		await expect.element(page.getByText(m.mode_plan_note())).toBeVisible();
	});

	it('offers no next step for a plan while Koda works: it waits for its own turn', async () => {
		const { onsend, field } = await draw({ mode: { value: 'plan', onchange: vi.fn() } });
		await field.fill('Rencanakan stok');
		expect(document.querySelector(`[aria-label="${m.send_when()}"]`)).toBeNull();
		await userEvent.keyboard('{Enter}');
		expect(onsend).toHaveBeenCalledExactlyOnceWith('Rencanakan stok', 'after');
	});

	it.each([['pill', 320], ['stacked', 320], ['stacked', 288]] as const)('keeps every button inside the %s box at %i wide', async (layout, width) => {
		const { target } = await draw({ layout, phone: true, mode: { value: 'plan', onchange: vi.fn() } });
		await page.viewport(width, 568);
		target.style.cssText = `width:${width}px;margin-top:220px`;
		const inner = target.querySelector('[data-nv-composer-inner]')!.getBoundingClientRect();
		const buttons = [...target.querySelectorAll('button')].map((one) => one.getBoundingClientRect()).filter((one) => one.width > 0).sort((a, b) => a.left - b.left);
		for (const one of buttons) {
			expect(one.left).toBeGreaterThanOrEqual(inner.left);
			expect(one.right).toBeLessThanOrEqual(inner.right);
		}
		const row = buttons.filter((one) => Math.abs(one.top + one.height / 2 - (buttons.at(-1)!.top + buttons.at(-1)!.height / 2)) < 12);
		row.slice(1).forEach((one, index) => expect(one.left).toBeGreaterThanOrEqual(row[index].right - 1));
	});

	it('keeps naming the model in use until the switch goes through', async () => {
		await page.viewport(1280, 800);
		const onmodel = vi.fn();
		const models = (chosen: string) => [
			{ group: 'Nomi credits', models: ['Flash', 'Sonnet'].map((label) => ({ key: `admin:${label}`, label, source: 'Nomi credits', chosen: label === chosen })) },
		];
		const { rerender } = await render(AuraChatComposer, { layout: 'stacked', model: 'Flash', models: models('Flash'), onmodel, onsend: () => {} });

		await page.getByRole('button', { name: /Flash/ }).first().click();
		(page.getByRole('menuitemradio', { name: /Sonnet/ }).element() as HTMLElement).click();
		expect(onmodel).toHaveBeenCalledExactlyOnceWith('admin:Sonnet');
		await expect.element(page.getByRole('button', { name: /Flash/ })).toBeVisible();

		await rerender({ model: 'Sonnet', models: models('Sonnet') });
		await expect.element(page.getByRole('button', { name: /Sonnet/ })).toBeVisible();
	});
});
