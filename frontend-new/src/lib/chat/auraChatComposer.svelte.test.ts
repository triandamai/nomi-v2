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
