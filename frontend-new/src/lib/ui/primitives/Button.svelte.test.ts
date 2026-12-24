import { createRawSnippet } from 'svelte';
import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import Button from './Button.svelte';

const label = (text: string) => createRawSnippet(() => ({ render: () => `<span>${text}</span>` }));

function inRoot(): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	document.body.append(host);
	return host;
}

describe('Button', () => {
	it('renders a link when given an href', async () => {
		await render(Button, { target: inRoot(), props: { href: '/sign-in', children: label('Masuk') } });
		await expect.element(page.getByRole('link', { name: 'Masuk' })).toHaveAttribute('href', '/sign-in');
	});

	it('posts its name and value with the form it names', async () => {
		await render(Button, { target: inRoot(), props: { type: 'submit', name: 'method', value: 'code', form: 'sign-in', children: label('Lanjutkan') } });
		const button = page.getByRole('button', { name: 'Lanjutkan' });
		await expect.element(button).toHaveAttribute('name', 'method');
		await expect.element(button).toHaveAttribute('value', 'code');
		await expect.element(button).toHaveAttribute('form', 'sign-in');
	});

	it('says it is busy and takes no second press while loading', async () => {
		await render(Button, { target: inRoot(), props: { type: 'submit', loading: true, children: label('Mengirim kode…') } });
		const button = page.getByRole('button', { name: 'Mengirim kode…' });
		await expect.element(button).toHaveAttribute('aria-busy', 'true');
		await expect.element(button).toHaveAttribute('aria-disabled', 'true');
	});

	it('stretches across its column when asked', async () => {
		const host = inRoot();
		host.style.width = '300px';
		await render(Button, { target: host, props: { width: 'full', children: label('Lanjutkan') } });
		expect(page.getByRole('button', { name: 'Lanjutkan' }).element().getBoundingClientRect().width).toBe(300);
	});

	it('hands a file link to the browser instead of the app', async () => {
		await render(Button, { target: inRoot(), props: { href: '/settings/plan/usage.csv', download: true, children: label('Export') } });
		await expect.element(page.getByRole('link', { name: 'Export' })).toHaveAttribute('download');
	});
});
