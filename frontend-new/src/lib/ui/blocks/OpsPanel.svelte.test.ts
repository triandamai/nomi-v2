import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import OpsPanel from './OpsPanel.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 760, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	document.body.append(host);
	hosts.push(host);
	return host;
}

const RAW_ERROR_CODE_RE = /\b(400|401|403|404|409|410|429|500|502|503)\b|ERR_|too_many_codes/;

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('OpsPanel', () => {
	it('keeps default preview fixtures when data props are omitted, and renders zero hardcoded mocks when real data is passed', async () => {
		await page.viewport(1280, 800);
		const defaultHost = inRoot(720);
		await render(OpsPanel, { target: defaultHost, props: { kind: 'deployments' } });
		expect(defaultHost.textContent).toContain('Warung Kopi');
		defaultHost.remove();

		const prodHost = inRoot(720);
		const onRollback = vi.fn();
		await render(OpsPanel, {
			target: prodHost,
			props: {
				kind: 'deployments',
				deployments: [
					{ id: 'd2', version: 'v8', title: 'Add Midtrans checkout', meta: '15:10 · 1.9s', status: 'live' },
					{ id: 'd1', version: 'v7', title: 'Fix receipt logo', meta: '12:00 · 2.2s', status: 'previous' },
				],
				onRollback,
			},
		});
		expect(prodHost.textContent).not.toContain('Warung Kopi');
		expect(prodHost.textContent).toContain('Add Midtrans checkout');
		await userEvent.click(page.getByRole('button', { name: 'Rollback' }));
		expect(onRollback).toHaveBeenCalledWith('v7');
	});

	it('renders Empty, Loading, and Error states with plain human copy and zero raw error codes', async () => {
		await page.viewport(1280, 800);

		const emptyHost = inRoot(640);
		await render(OpsPanel, {
			target: emptyHost,
			props: {
				kind: 'deployments',
				deployments: [],
				emptyTitle: 'Not published yet',
				emptyDetail: 'Publish your app to see version history here.',
			},
		});
		expect(emptyHost.textContent).toContain('Not published yet');
		expect(emptyHost.textContent).not.toContain('Warung Kopi');

		const loadHost = inRoot(640);
		await render(OpsPanel, {
			target: loadHost,
			props: { kind: 'monitor', state: 'loading' },
		});
		expect(loadHost.querySelector('[role="status"]')).not.toBeNull();

		const errHost = inRoot(640, 'light');
		const onRetry = vi.fn();
		await render(OpsPanel, {
			target: errHost,
			props: {
				kind: 'database',
				state: 'error',
				errorTitle: 'Could not load database tables',
				onRetry,
			},
		});
		expect(errHost.textContent).toContain('Could not load database tables');
		expect(errHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
		await userEvent.click(page.getByRole('button', { name: 'Try again' }));
		expect(onRetry).toHaveBeenCalledTimes(1);
	});

	it('switches Monitor time range and fires onRangeChange', async () => {
		await page.viewport(1280, 800);
		const onRangeChange = vi.fn();
		const host = inRoot(720);
		await render(OpsPanel, {
			target: host,
			props: {
				kind: 'monitor',
				range: '24h',
				monitor: [
					{ label: 'Visits', value: '420' },
					{ label: 'Response time', value: '38 ms' },
					{ label: 'Issues', value: '0' },
				],
				onRangeChange,
			},
		});

		await userEvent.click(page.getByRole('radio', { name: '7d' }));
		expect(onRangeChange).toHaveBeenCalledWith('7d');
		expect(host.textContent).toContain('420');
	});

	it('enforces >=44px mobile rollback targets, data-nv-scroll wide tables, and zero overflow at 360px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [360, 320]) {
			const depHost = inRoot(width, 'dark');
			await render(OpsPanel, {
				target: depHost,
				props: {
					kind: 'deployments',
					deployments: [
						{ id: 'd3', version: 'v3', title: 'Update QRIS dynamic checkout flow', meta: '14:04 · 2.1s', status: 'live' },
						{ id: 'd2', version: 'v2', title: 'Attempted custom tax export', meta: '13:10 · Stopped', status: 'failed' },
						{ id: 'd1', version: 'v1', title: 'Initial storefront layout with catalog', meta: 'Yesterday · 3.0s', status: 'previous' },
					],
					onRollback: vi.fn(),
				},
			});
			const rows = Array.from(depHost.querySelectorAll('.op-row')) as HTMLElement[];
			for (const badgeRow of rows.slice(0, 2)) {
				const verRect = (badgeRow.querySelector('.op-ver') as HTMLElement).getBoundingClientRect();
				const badgeRect = (badgeRow.querySelector('.op-trail') as HTMLElement).getBoundingClientRect();
				const copyRect = (badgeRow.querySelector('.op-copy') as HTMLElement).getBoundingClientRect();
				expect(Math.abs(verRect.top - badgeRect.top)).toBeLessThanOrEqual(6);
				expect(badgeRect.bottom).toBeLessThanOrEqual(copyRect.top + 2);
			}
			const rbBtn = depHost.querySelector('.op-btn') as HTMLElement;
			expect(rbBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(depHost.scrollWidth).toBeLessThanOrEqual(depHost.clientWidth);
			depHost.remove();

			const dbHost = inRoot(width, 'light');
			await render(OpsPanel, {
				target: dbHost,
				props: {
					kind: 'database',
					database: {
						caption: 'Store orders',
						columns: ['Order', 'Customer', 'Branch', 'Method', 'Amount', 'Status'],
						rows: [['#0048', 'Bu Siti Kemang', 'Jakarta Selatan', 'QRIS', 'Rp 249.000', 'Paid']],
					},
				},
			});
			const scrollWrap = dbHost.querySelector('[data-nv-scroll]') as HTMLElement;
			expect(scrollWrap).not.toBeNull();
			expect(scrollWrap.getAttribute('tabindex')).toBe('0');
			expect(dbHost.scrollWidth).toBeLessThanOrEqual(dbHost.clientWidth);
			dbHost.remove();
		}
	});
});
