import { afterEach, describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';
import Prose from './Prose.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 640, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('Prose', () => {
	it('renders sanitized markdown HTML with shiki code blocks inside data-nv-scroll and clean tables, lists, and links', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(640, 'dark');
		const html = [
			'<h2>Ringkasan Kasir</h2>',
			'<p>Tambahkan <strong>QRIS dinamis</strong> dan lihat <a href="https://kopikita.id">kopikita.id</a>.</p>',
			'<ul><li>Struk otomatis</li><li>Void transaksi</li></ul>',
			'<pre class="shiki"><code><span style="--shiki-light:#0550ae;--shiki-dark:#79c0ff">export const total = 76000; // long_identifier_without_spaces_that_scrolls_inside_code_block_safely</span></code></pre>',
			'<table><thead><tr><th>Order</th><th>Pelanggan</th><th>Metode</th><th>Total</th><th>Status</th></tr></thead><tbody><tr><td>#0048</td><td>Bu Siti Nusantara</td><td>QRIS Dinamis</td><td>Rp 1.250.000</td><td>Lunas</td></tr></tbody></table>',
		].join('');

		await render(Prose, { target: host, props: { html } });

		expect(host.textContent).toContain('Ringkasan Kasir');
		expect(host.querySelector('a')?.getAttribute('href')).toBe('https://kopikita.id');
		const pre = host.querySelector('pre');
		expect(pre).not.toBeNull();
		expect(pre?.hasAttribute('data-nv-scroll')).toBe(true);

		const table = host.querySelector('table');
		expect(table).not.toBeNull();
		expect(table?.hasAttribute('data-nv-scroll')).toBe(true);

		const shikiSpan = host.querySelector('pre.shiki span') as HTMLElement;
		expect(getComputedStyle(shikiSpan).color).toBe('rgb(121, 192, 255)');

		const proseEl = host.querySelector('.nv-prose') as HTMLElement;
		expect(getComputedStyle(proseEl).color).toBe(getComputedStyle(host).color);
	});

	it('switches shiki token color in light theme and respects dimmed and compact size variants', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(640, 'light');
		await render(Prose, {
			target: host,
			props: {
				html: '<pre class="shiki"><code><span style="--shiki-light:#0550ae;--shiki-dark:#79c0ff">const fee = 0;</span></code></pre>',
				size: 'compact',
				dimmed: true,
			},
		});

		const root = host.querySelector('.nv-prose') as HTMLElement;
		expect(root.getAttribute('data-size')).toBe('compact');
		expect(root.getAttribute('data-dimmed')).toBe('true');

		const shikiSpan = host.querySelector('pre.shiki span') as HTMLElement;
		expect(getComputedStyle(shikiSpan).color).toBe('rgb(5, 80, 174)');
	});

	it('traps wide code blocks, wide tables, and unbreakable URLs without horizontal overflow at 320px and 360px', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const host = inRoot(width, 'light');
			const html = [
				'<p>https://administrasi-keuangan-cabang-jakarta-selatan.warungkopinusantara.co.id/invoices/2026/12/receipt-9988776655</p>',
				'<pre class="shiki"><code>const veryLongLine = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";</code></pre>',
				'<table><thead><tr><th>Order</th><th>Customer</th><th>Branch</th><th>Payment</th><th>Amount</th><th>Timestamp</th></tr></thead><tbody><tr><td>#0048</td><td>Dina Rahmawati</td><td>Kemang Timur</td><td>QRIS Dinamis</td><td>Rp 1.480.000</td><td>2026-12-19 14:04</td></tr></tbody></table>',
			].join('');
			await render(Prose, { target: host, props: { html } });
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
		}
	});
});
