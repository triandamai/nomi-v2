import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import Input from './Input.svelte';

describe('Input', () => {
	it('ties its helper and its error to the field', async () => {
		await render(Input, { label: 'Email', name: 'email', helper: 'Kami kirim kode ke alamat ini.', error: 'Tulis alamat email kamu.' });
		const field = page.getByRole('textbox', { name: 'Email' });
		const helper = page.getByText('Kami kirim kode ke alamat ini.').element().id;
		const error = page.getByText('Tulis alamat email kamu.').element().id;
		await expect.element(field).toHaveAttribute('aria-describedby', `${helper} ${error}`);
		await expect.element(field).toHaveAttribute('aria-invalid', 'true');
	});

	it('passes required, maxlength and the enter key hint to the field', async () => {
		await render(Input, { label: 'Email', required: true, maxlength: 254, enterkeyhint: 'go' });
		const field = page.getByRole('textbox', { name: 'Email' });
		await expect.element(field).toBeRequired();
		await expect.element(field).toHaveAttribute('maxlength', '254');
		await expect.element(field).toHaveAttribute('enterkeyhint', 'go');
	});
});
