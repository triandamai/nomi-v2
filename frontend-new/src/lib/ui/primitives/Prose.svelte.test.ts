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

	it('stretches tables to full column width inside a scrollable .nv-table-scroll wrapper across desktop, tablet, and mobile viewports', async () => {
		const viewports: Array<{ vw: number; vh: number; hostWidth: number; theme: 'dark' | 'light' }> = [
			{ vw: 1280, vh: 800, hostWidth: 640, theme: 'dark' },
			{ vw: 820, vh: 1180, hostWidth: 640, theme: 'light' },
			{ vw: 390, vh: 844, hostWidth: 358, theme: 'dark' },
			{ vw: 390, vh: 844, hostWidth: 320, theme: 'light' },
		];

		for (const { vw, vh, hostWidth, theme } of viewports) {
			await page.viewport(vw, vh);
			const host = inRoot(hostWidth, theme);
			const html = [
				'<p>Compact summary:</p>',
				'<table class="compact-tbl"><thead><tr><th>Item</th><th align="right">Total</th></tr></thead><tbody><tr><td>Kopi</td><td align="right">Rp 45.000</td></tr></tbody></table>',
				'<p>Wide ledger:</p>',
				'<table class="wide-tbl"><thead><tr><th>Order</th><th>Customer</th><th>Branch</th><th>Payment</th><th align="right">Subtotal</th><th align="right">Total</th><th>Timestamp</th></tr></thead><tbody><tr><td>#0048</td><td>Dina Rahmawati</td><td>Kemang Timur</td><td>QRIS Dinamis</td><td align="right">Rp 1.400.000</td><td align="right">Rp 1.480.000</td><td>2026-12-19 14:04</td></tr></tbody></table>',
			].join('');

			await render(Prose, { target: host, props: { html } });

			const wrappers = [...host.querySelectorAll('.nv-table-scroll')] as HTMLElement[];
			expect(wrappers).toHaveLength(2);
			for (const wrapper of wrappers) {
				expect(wrapper.hasAttribute('data-nv-scroll')).toBe(true);
				expect(wrapper.getAttribute('tabindex')).toBe('0');
				expect(getComputedStyle(wrapper).overflowX).toBe('auto');
				expect(wrapper.clientWidth).toBeLessThanOrEqual(host.clientWidth);
			}

			const compactTable = host.querySelector('.compact-tbl') as HTMLElement;
			expect(getComputedStyle(compactTable).display).toBe('table');
			expect(Math.round(compactTable.getBoundingClientRect().width)).toBe(Math.round(wrappers[0].clientWidth));

			const wideTable = host.querySelector('.wide-tbl') as HTMLElement;
			expect(getComputedStyle(wideTable).display).toBe('table');
			expect(wrappers[1].scrollWidth).toBeGreaterThanOrEqual(Math.floor(wideTable.getBoundingClientRect().width));
			if (hostWidth <= 358) {
				expect(wrappers[1].scrollWidth).toBeGreaterThan(wrappers[1].clientWidth);
			}

			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
		}
	});

	it('gives pre code blocks a 16px top gap after prose blocks while keeping first-child pre flush', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(640, 'dark');
		const html = [
			'<pre class="first-pre"><code>const first = true;</code></pre>',
			'<p>Run the build command:</p>',
			'<pre class="after-p"><code>npm run build</code></pre>',
			'<h2>Verify output</h2>',
			'<pre class="after-h2"><code>const veryLongSnippet = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";</code></pre>',
			'<table><thead><tr><th>Step</th><th align="right">Ms</th></tr></thead><tbody><tr><td>Lint</td><td align="right">120</td></tr></tbody></table>',
			'<pre class="after-table"><code>echo done</code></pre>',
		].join('');

		await render(Prose, { target: host, props: { html } });

		expect(getComputedStyle(host.querySelector('.first-pre') as HTMLElement).marginTop).toBe('0px');
		expect(getComputedStyle(host.querySelector('.after-p') as HTMLElement).marginTop).toBe('16px');
		expect(getComputedStyle(host.querySelector('.after-h2') as HTMLElement).marginTop).toBe('16px');
		expect(getComputedStyle(host.querySelector('.after-table') as HTMLElement).marginTop).toBe('16px');

		const narrowHost = inRoot(320, 'light');
		await render(Prose, {
			target: narrowHost,
			props: {
				html: '<p>Long command:</p><pre><code>npm run check --workspace=frontend-new --very-long-unbroken-flag-name=abcdefghijklmnopqrstuvwxyz0123456789</code></pre>',
			},
		});
		const narrowPre = narrowHost.querySelector('pre') as HTMLElement;
		expect(getComputedStyle(narrowPre).marginTop).toBe('16px');
		expect(getComputedStyle(narrowPre).overflowX).toBe('auto');
		expect(narrowPre.scrollWidth).toBeGreaterThan(narrowPre.clientWidth);
		expect(narrowHost.scrollWidth).toBeLessThanOrEqual(narrowHost.clientWidth);
	});

	it('right-aligns numeric cells with tabular-nums while keeping text columns start-aligned', async () => {
		await page.viewport(1280, 800);
		for (const theme of ['dark', 'light'] as const) {
			const host = inRoot(640, theme);
			const html = [
				'<table>',
				'<thead><tr><th>Menu</th><th align="center">Qty</th><th align="right">Revenue</th><th data-numeric>Margin</th></tr></thead>',
				'<tbody><tr><td>Es Kopi</td><td align="center">12</td><td align="right">Rp 240.000</td><td data-numeric>64%</td></tr></tbody>',
				'</table>',
			].join('');

			await render(Prose, { target: host, props: { html } });

			const textTh = host.querySelector('th:nth-child(1)') as HTMLElement;
			const textTd = host.querySelector('td:nth-child(1)') as HTMLElement;
			const centerTh = host.querySelector('th:nth-child(2)') as HTMLElement;
			const centerTd = host.querySelector('td:nth-child(2)') as HTMLElement;
			const rightTh = host.querySelector('th:nth-child(3)') as HTMLElement;
			const rightTd = host.querySelector('td:nth-child(3)') as HTMLElement;
			const numericTh = host.querySelector('th:nth-child(4)') as HTMLElement;
			const numericTd = host.querySelector('td:nth-child(4)') as HTMLElement;

			expect(getComputedStyle(textTh).textAlign).toBe('start');
			expect(getComputedStyle(textTd).textAlign).toBe('start');
			expect(getComputedStyle(centerTh).textAlign).toBe('center');
			expect(getComputedStyle(centerTd).textAlign).toBe('center');

			for (const el of [rightTh, rightTd, numericTh, numericTd]) {
				expect(getComputedStyle(el).textAlign).toBe('end');
				expect(getComputedStyle(el).fontVariantNumeric).toContain('tabular-nums');
			}
		}
	});
});
