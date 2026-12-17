import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import OtpInput from './OtpInput.svelte';

const copy = { name: 'code', label: 'Kode verifikasi', digitLabel: (n: number) => `Digit ${n} dari 6` };
const digit = (n: number) => page.getByRole('textbox', { name: `Digit ${n} dari 6` });
const submitted = () => (document.querySelector('input[name="code"]') as HTMLInputElement).value;

describe('OtpInput', () => {
	it('moves on with each digit and hands over the code once the form holds all six', async () => {
		let inForm = '';
		const oncomplete = vi.fn(() => (inForm = submitted()));
		await render(OtpInput, { ...copy, oncomplete });
		await userEvent.click(digit(1));
		await userEvent.keyboard('48');
		await expect.element(digit(3)).toHaveFocus();
		await userEvent.keyboard('x');
		await expect.element(digit(3)).toHaveValue('');
		await userEvent.keyboard('1597');
		await expect.poll(() => inForm).toBe('481597');
		expect(oncomplete).toHaveBeenCalledWith('481597');
	});

	it('fills every box from a pasted or autofilled code, whatever its spacing', async () => {
		const oncomplete = vi.fn();
		await render(OtpInput, { ...copy, oncomplete });
		await expect.element(digit(1)).toHaveAttribute('autocomplete', 'one-time-code');
		await digit(3).fill(' 042-917 ');
		await expect.element(digit(6)).toHaveValue('7');
		expect(submitted()).toBe('042917');
		await expect.poll(() => oncomplete.mock.calls.length).toBe(1);
	});

	it('clears the box before it with backspace on an empty box, and moves with the arrows', async () => {
		await render(OtpInput, { ...copy, value: '481' });
		await userEvent.click(digit(4));
		await userEvent.keyboard('{Backspace}');
		await expect.element(digit(3)).toHaveFocus();
		expect(submitted()).toBe('48');
		await userEvent.keyboard('{ArrowLeft}');
		await expect.element(digit(2)).toHaveFocus();
		await userEvent.keyboard('{End}');
		await expect.element(digit(6)).toHaveFocus();
		await userEvent.keyboard('{Home}');
		await expect.element(digit(1)).toHaveFocus();
	});

	it('replaces a digit typed over instead of pushing the rest along', async () => {
		await render(OtpInput, { ...copy, value: '123' });
		await userEvent.click(digit(2));
		await userEvent.keyboard('9');
		expect(submitted()).toBe('193');
	});

	it('focuses the first empty box on arrival when asked', async () => {
		await render(OtpInput, { ...copy, value: '12', autofocus: true });
		await expect.element(digit(3)).toHaveFocus();
	});

	it('ties the error to every box', async () => {
		await render(OtpInput, { ...copy, value: '123456', error: 'Kodenya belum cocok. Sisa 4 kali coba.' });
		const message = page.getByText('Kodenya belum cocok. Sisa 4 kali coba.');
		await expect.element(message).toBeVisible();
		const id = message.element().id;
		for (let n = 1; n <= 6; n++) {
			await expect.element(digit(n)).toHaveAttribute('aria-invalid', 'true');
			await expect.element(digit(n)).toHaveAttribute('aria-describedby', id);
		}
	});

	it('empties and goes back to the first box when the page clears a wrong code', async () => {
		const { rerender } = await render(OtpInput, { ...copy, value: '' });
		await userEvent.click(digit(1));
		await userEvent.keyboard('123456');
		await rerender({ ...copy, value: '' });
		await expect.element(digit(6)).toHaveValue('');
		await expect.element(digit(1)).toHaveFocus();
	});

	it('fits six boxes in a 248px column (a 320px phone inside the card)', async () => {
		const host = document.createElement('div');
		host.setAttribute('data-nv-root', '');
		host.style.width = '248px';
		document.body.append(host);
		await render(OtpInput, { target: host, props: copy });
		const right = digit(6).element().getBoundingClientRect().right;
		expect(right).toBeLessThanOrEqual(host.getBoundingClientRect().right + 0.5);
		host.remove();
	});

	it('locks every digit input when disabled and keeps a visible dark-mode border', async () => {
		const host = document.createElement('div');
		host.setAttribute('data-nv-root', '');
		host.setAttribute('data-theme', 'dark');
		host.style.width = '360px';
		document.body.append(host);
		await render(OtpInput, { target: host, props: { ...copy, disabled: true } });
		for (let n = 1; n <= 6; n++) {
			await expect.element(digit(n)).toBeDisabled();
		}
		const inputBorder = getComputedStyle(host).getPropertyValue('--nv-input-border').trim();
		expect(inputBorder).not.toBe('');
		host.remove();
	});
});
