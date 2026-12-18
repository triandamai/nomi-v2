import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import type { DatabaseTable, QueryResult, RelayReady } from '$lib/adapters/api';
import type { DatabaseView, RelayView } from '$lib/server/workspace';
import DatabaseStudio from './DatabaseStudio.svelte';
import type { DatabaseSection } from './workspace.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 960, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	host.style.padding = '12px';
	host.style.boxSizing = 'border-box';
	document.body.append(host);
	hosts.push(host);
	return host;
}

const RAW_ERROR_CODE_RE = /\b(400|401|403|404|409|410|429|500|502|503)\b|ERR_|too_many_codes|SQLSTATE|panicked at/i;

const SAMPLE_DB: { tables: DatabaseTable[]; table: DatabaseTable; rows: QueryResult } = {
	tables: [
		{ schema: 'public', name: 'orders', rows_estimate: 48, primary_key: ['id'] },
		{ schema: 'public', name: 'menu_items', rows_estimate: 12, primary_key: ['id'] },
	],
	table: { schema: 'public', name: 'orders', rows_estimate: 48, primary_key: ['id'] },
	rows: {
		columns: ['id', 'customer', 'channel', 'method', 'total_idr', 'status'],
		rows: [
			[1, 'Bu Siti', 'Counter', 'QRIS', 76000, 'paid'],
			[2, 'Pak Budi', 'WhatsApp', 'Cash', 48000, 'pending'],
		],
		truncated: false,
		rows_affected: null,
		took_ms: 9,
	},
};

const SAMPLE_RELAY: RelayReady = {
	backend: 'relay',
	url: 'https://relay-warungkopi.apps.nomi.build',
	anon_key: 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.nomi-anon-sample-token',
	tables: [
		{
			name: 'orders',
			columns: [
				{ name: 'id', type: 'bigint', nullable: false },
				{ name: 'customer', type: 'text', nullable: false },
				{ name: 'status', type: 'text', nullable: true },
			],
			rls_enabled: true,
			policies: [
				{ name: 'owners_manage_orders', command: 'ALL', using: 'auth.uid() = owner_id', check: 'auth.uid() = owner_id' },
			],
		},
	],
	buckets: [
		{ name: 'receipts', public: false, read: 'owner', write: 'signed_in', max_size_mb: 5, types: ['image/png', 'application/pdf'] },
	],
	realtime: ['orders'],
	functions: {
		version: 3,
		functions: {
			'qris-webhook': { auth: 'public', timeout: 15, schedule: null },
		},
	},
	auth: {
		methods: ['email', 'magic_link'],
		oidc: [{ id: 'google', issuer: 'https://accounts.google.com', client_id: 'kopi-client-id' }],
		missing_secrets: ['GOOGLE_CLIENT_SECRET'],
		session_ttl_days: 14,
		redirect_urls: ['https://kopikita.apps.nomi.build/auth/callback'],
		smtp: { host: 'smtp.kopikita.id', port: 587, from: 'noreply@kopikita.id' },
	},
};

function baseProps(overrides: Record<string, unknown> = {}) {
	return {
		projectId: 'proj-kopi',
		source: 'development' as const,
		published: true,
		canRead: true,
		section: 'tables' as DatabaseSection,
		database: SAMPLE_DB as DatabaseView | null,
		dbLoading: false,
		relay: SAMPLE_RELAY as RelayView | null,
		relayLoading: false,
		relayRetrying: false,
		editingRows: false,
		browsed: { table: SAMPLE_DB.table, rows: SAMPLE_DB.rows },
		dbKey: ['id'] as string[] | null,
		querySql: 'SELECT * FROM "orders" LIMIT 100',
		queryRunning: false,
		queryResult: null as QueryResult | null,
		queryError: null as string | null,
		compact: false,
		onSourceChange: vi.fn(),
		onSectionChange: vi.fn(),
		onTableSelect: vi.fn(),
		onToggleEdit: vi.fn(),
		onSaveCell: vi.fn().mockResolvedValue(true),
		onRefresh: vi.fn(),
		onRetryRelay: vi.fn(),
		onQuerySqlChange: vi.fn(),
		onRunQuery: vi.fn(),
		onOpenTableInQuery: vi.fn(),
		onOpenSecrets: vi.fn(),
		...overrides,
	};
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('DatabaseStudio (v4)', () => {
	it('renders Tables with Dev/Live Segmented, Schema & RLS toggle, inline cell edit, data-nv-scroll tabindex=0, and dump link', async () => {
		await page.viewport(1280, 800);
		const onSourceChange = vi.fn();
		const onSaveCell = vi.fn().mockResolvedValue(true);
		const host = inRoot(920, 'dark');
		await render(DatabaseStudio, {
			target: host,
			props: baseProps({ editingRows: true, onSourceChange, onSaveCell }),
		});

		expect(host.querySelector('[data-nv-database-studio]')).not.toBeNull();
		const scrollWrap = host.querySelector('[data-nv-scroll][tabindex="0"]') as HTMLElement | null;
		expect(scrollWrap).not.toBeNull();

		await userEvent.click(page.getByRole('radio', { name: 'Live' }));
		expect(onSourceChange).toHaveBeenCalledWith('production');

		await userEvent.click(page.getByRole('button', { name: 'Edit customer of row 1' }));
		const cellInput = page.getByRole('textbox', { name: 'Edit customer of row 1' });
		await userEvent.fill(cellInput, 'Bu Siti Kemang');
		await userEvent.keyboard('{Enter}');
		expect(onSaveCell).toHaveBeenCalledWith(0, 1, 'Bu Siti Kemang');

		await userEvent.click(page.getByRole('radio', { name: 'Schema & RLS' }));
		expect(host.textContent).toContain('owners_manage_orders');
		expect(host.querySelector('a[href="/projects/proj-kopi/database/dump?source=development"]')).toBeNull();

		await userEvent.click(page.getByRole('radio', { name: 'Data' }));
		expect(host.querySelector('a[href="/projects/proj-kopi/database/dump?source=development"]')).not.toBeNull();
	});

	it('renders SQL Editor with >=16px textarea, Cmd+Enter execution, and sanitizes raw SQL/HTTP errors', async () => {
		await page.viewport(1280, 800);
		const onRunQuery = vi.fn();
		const host = inRoot(840, 'light');
		await render(DatabaseStudio, {
			target: host,
			props: baseProps({
				section: 'query',
				querySql: 'SELECT * FROM orders',
				queryError: '500 · SQLSTATE[42P01] ERROR: relation "orders" does not exist at LINE 1:',
				onRunQuery,
			}),
		});

		const textarea = host.querySelector('textarea') as HTMLTextAreaElement;
		expect(textarea).not.toBeNull();
		expect(parseFloat(getComputedStyle(textarea).fontSize)).toBeGreaterThanOrEqual(16);
		expect(host.textContent).not.toMatch(RAW_ERROR_CODE_RE);

		textarea.focus();
		await userEvent.keyboard('{Control>}{Enter}{/Control}');
		expect(onRunQuery).toHaveBeenCalledTimes(1);
	});

	it('renders Files, Functions, and Auth sections with zero-CLS icon-swap Copy and Secrets shortcut', async () => {
		await page.viewport(1280, 800);
		const onOpenSecrets = vi.fn();
		const writeText = vi.fn().mockResolvedValue(undefined);
		Object.defineProperty(navigator, 'clipboard', {
			value: { writeText },
			configurable: true,
		});

		const filesHost = inRoot(840, 'dark');
		await render(DatabaseStudio, { target: filesHost, props: baseProps({ section: 'files' }) });
		expect(filesHost.textContent).toContain('receipts');
		expect(filesHost.textContent).toContain('Max 5 MB');
		filesHost.remove();

		const fnHost = inRoot(840, 'dark');
		await render(DatabaseStudio, { target: fnHost, props: baseProps({ section: 'functions' }) });
		expect(fnHost.textContent).toContain('qris-webhook');
		expect(fnHost.textContent).toContain('Build v3');
		fnHost.remove();

		const authHost = inRoot(840, 'light');
		await render(DatabaseStudio, { target: authHost, props: baseProps({ section: 'auth', onOpenSecrets }) });
		expect(authHost.textContent).toContain('GOOGLE_CLIENT_SECRET');
		await userEvent.click(page.getByRole('button', { name: 'Open secrets' }));
		expect(onOpenSecrets).toHaveBeenCalledTimes(1);

		const copyBtn = authHost.querySelector('[data-copy-field="url"]') as HTMLButtonElement;
		expect(copyBtn).not.toBeNull();
		const beforeWidth = copyBtn.getBoundingClientRect().width;
		await userEvent.click(copyBtn);
		expect(writeText).toHaveBeenCalledWith(SAMPLE_RELAY.url);
		const afterWidth = copyBtn.getBoundingClientRect().width;
		expect(Math.abs(afterWidth - beforeWidth)).toBeLessThanOrEqual(1);
	});

	it('humanizes auth method and OIDC provider labels instead of raw slugs', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(840, 'dark');
		await render(DatabaseStudio, { target: host, props: baseProps({ section: 'auth' }) });

		const methodBadges = Array.from(host.querySelectorAll('.ds-tag-row .nv-badge')).map((el) =>
			el.textContent?.trim(),
		);
		expect(methodBadges).toEqual(['Email', 'Magic link']);
		expect(host.textContent).not.toContain('magic_link');

		const providerTitle = host.querySelector('.ds-provider-title') as HTMLElement | null;
		expect(providerTitle?.textContent?.trim()).toBe('Google');
	});

	it('uses elevated Dark active segments and neutral disabled primary buttons with v4 tokens', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(840, 'dark');
		await render(DatabaseStudio, {
			target: host,
			props: baseProps({ section: 'query', querySql: '   ' }),
		});

		const probe = document.createElement('div');
		probe.style.background = 'var(--nv-surface-2)';
		probe.style.color = 'var(--nv-text-3)';
		probe.style.borderColor = 'var(--nv-border)';
		probe.style.outlineColor = 'var(--nv-surface)';
		host.append(probe);
		const tokens = getComputedStyle(probe);
		const expectedSurface2 = tokens.backgroundColor;
		const expectedText3 = tokens.color;
		const expectedBorder = tokens.borderTopColor;
		const expectedSurface = tokens.outlineColor;
		probe.remove();

		const activeSeg = host.querySelector('.nv-seg-opt[data-active="true"]') as HTMLElement;
		expect(activeSeg).not.toBeNull();
		const segStyle = getComputedStyle(activeSeg);
		expect(segStyle.backgroundColor).toBe(expectedSurface);
		expect(segStyle.borderTopColor).toBe(expectedBorder);

		const runBtn = (await page.getByRole('button', { name: 'Run query' }).element()) as HTMLButtonElement;
		expect(runBtn.disabled).toBe(true);
		const btnStyle = getComputedStyle(runBtn);
		expect(btnStyle.opacity).toBe('1');
		expect(btnStyle.backgroundColor).toBe(expectedSurface2);
		expect(btnStyle.color).toBe(expectedText3);
	});

	it('right-aligns numeric columns with tabular-nums in Tables and SQL results', async () => {
		await page.viewport(1280, 800);
		const host = inRoot(920, 'light');
		await render(DatabaseStudio, { target: host, props: baseProps({ section: 'tables' }) });

		const headers = Array.from(host.querySelectorAll('table th')) as HTMLElement[];
		const firstRowCells = Array.from(host.querySelectorAll('table tbody tr:first-child td')) as HTMLElement[];
		for (const idx of [0, 4]) {
			const thStyle = getComputedStyle(headers[idx]);
			const tdStyle = getComputedStyle(firstRowCells[idx]);
			expect(['end', 'right']).toContain(thStyle.textAlign);
			expect(['end', 'right']).toContain(tdStyle.textAlign);
			expect(tdStyle.fontVariantNumeric).toContain('tabular-nums');
		}
		expect(['start', 'left']).toContain(getComputedStyle(firstRowCells[1]).textAlign);
		host.remove();

		const sqlHost = inRoot(920, 'dark');
		await render(DatabaseStudio, {
			target: sqlHost,
			props: baseProps({ section: 'query', queryResult: SAMPLE_DB.rows }),
		});
		const sqlCells = Array.from(sqlHost.querySelectorAll('table tbody tr:first-child td')) as HTMLElement[];
		expect(['end', 'right']).toContain(getComputedStyle(sqlCells[4]).textAlign);
		expect(getComputedStyle(sqlCells[4]).fontVariantNumeric).toContain('tabular-nums');
	});

	it('shows a top table selector on tablet (<=540px) and chips on desktop, with scroll edge fade on overflowing tables', async () => {
		await page.viewport(1280, 800);
		const onTableSelect = vi.fn();
		const deskHost = inRoot(920, 'dark');
		await render(DatabaseStudio, { target: deskHost, props: baseProps({ onTableSelect }) });
		expect(getComputedStyle(deskHost.querySelector('.ds-chip-row') as HTMLElement).display).not.toBe('none');
		expect(getComputedStyle(deskHost.querySelector('.ds-table-picker') as HTMLElement).display).toBe('none');
		deskHost.remove();

		await page.viewport(820, 1180);
		const tabletHost = inRoot(450, 'dark');
		await render(DatabaseStudio, { target: tabletHost, props: baseProps({ onTableSelect }) });
		expect(getComputedStyle(tabletHost.querySelector('.ds-chip-row') as HTMLElement).display).toBe('none');
		const select = tabletHost.querySelector('select.ds-table-select') as HTMLSelectElement;
		expect(select).not.toBeNull();
		expect(getComputedStyle(tabletHost.querySelector('.ds-table-picker') as HTMLElement).display).not.toBe('none');
		expect(parseFloat(getComputedStyle(select).fontSize)).toBeGreaterThanOrEqual(16);
		await userEvent.selectOptions(select, 'public.menu_items');
		expect(onTableSelect).toHaveBeenCalledWith('public.menu_items');

		const frame = tabletHost.querySelector('.ds-table-frame') as HTMLElement;
		const wrap = frame.querySelector('.ds-table-wrap') as HTMLElement;
		expect(frame).not.toBeNull();
		if (wrap.scrollWidth > wrap.clientWidth + 1) {
			await expect.poll(() => frame.dataset.fadeRight).toBe('true');
			wrap.scrollLeft = wrap.scrollWidth;
			wrap.dispatchEvent(new Event('scroll'));
			await expect.poll(() => frame.dataset.fadeLeft).toBe('true');
		}
		tabletHost.remove();

		await page.viewport(390, 844);
		const smallHost = inRoot(320, 'light');
		await render(DatabaseStudio, { target: smallHost, props: baseProps({ section: 'tables' }) });
		const smallFrame = smallHost.querySelector('.ds-table-frame') as HTMLElement;
		const smallWrap = smallFrame.querySelector('.ds-table-wrap') as HTMLElement;
		expect(smallWrap.scrollWidth).toBeGreaterThan(smallWrap.clientWidth + 1);
		await expect.poll(() => smallFrame.dataset.fadeRight).toBe('true');
		smallWrap.scrollLeft = smallWrap.scrollWidth;
		smallWrap.dispatchEvent(new Event('scroll'));
		await expect.poll(() => smallFrame.dataset.fadeLeft).toBe('true');
		smallHost.remove();
	});

	it('stacks toolbars and adapts action footers full/equal-width at <=440px container width', async () => {
		await page.viewport(390, 844);
		const host = inRoot(390, 'light');
		await render(DatabaseStudio, { target: host, props: baseProps({ compact: false, section: 'tables' }) });

		const actions = host.querySelector('.ds-actions') as HTMLElement;
		const actionBtns = Array.from(actions.querySelectorAll('.nv-btn')) as HTMLElement[];
		expect(actionBtns.length).toBe(2);
		const w0 = actionBtns[0].getBoundingClientRect().width;
		const w1 = actionBtns[1].getBoundingClientRect().width;
		expect(Math.abs(w0 - w1)).toBeLessThanOrEqual(2);
		expect(w0 + w1).toBeGreaterThanOrEqual(actions.getBoundingClientRect().width - 12);

		const controls = host.querySelector('.ds-table-controls') as HTMLElement;
		const openSqlBtn = controls.querySelector('.nv-btn') as HTMLElement;
		expect(openSqlBtn.getBoundingClientRect().width).toBeGreaterThanOrEqual(
			controls.getBoundingClientRect().width - 2,
		);
		expect(openSqlBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(38);
		host.remove();

		const authHost = inRoot(320, 'dark');
		await render(DatabaseStudio, { target: authHost, props: baseProps({ section: 'auth' }) });
		const warnFoot = authHost.querySelector('.ds-warn-foot') as HTMLElement;
		const secretsBtn = warnFoot.querySelector('.nv-btn') as HTMLElement;
		expect(secretsBtn.getBoundingClientRect().width).toBeGreaterThanOrEqual(
			warnFoot.getBoundingClientRect().width - 32,
		);
		expect(secretsBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		authHost.remove();
	});

	it('renders Empty, Loading, Relay waking/failed, and Error states with zero raw error codes', async () => {
		await page.viewport(1280, 800);

		const unavailHost = inRoot(640, 'dark');
		await render(DatabaseStudio, { target: unavailHost, props: baseProps({ canRead: false }) });
		expect(unavailHost.textContent).toContain('Publishing isn’t set up here');
		unavailHost.remove();

		const loadingHost = inRoot(640, 'dark');
		await render(DatabaseStudio, { target: loadingHost, props: baseProps({ database: null, dbLoading: true }) });
		expect(loadingHost.querySelector('[role="status"]')).not.toBeNull();
		loadingHost.remove();

		const errorHost = inRoot(640, 'light');
		const onRetryRelay = vi.fn();
		await render(DatabaseStudio, {
			target: errorHost,
			props: baseProps({
				database: { error: '503 · ECONNREFUSED database proxy down', status: 503 },
				relay: { backend: 'relay', setup: { state: 'failed', step: 'provision', error: '502 · ERR_RELAY_TIMEOUT' } },
				onRetryRelay,
			}),
		});
		expect(errorHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
		expect(errorHost.textContent).toContain('Database backend setup failed');
		await userEvent.click(page.getByRole('button', { name: 'Try again' }).first());
		expect(onRetryRelay).toHaveBeenCalledTimes(1);
	});

	it('adapts cleanly on 390px and 320px mobile in Dark & Light with >=44px touch buttons, >=16px inputs, and zero overflow', async () => {
		await page.viewport(390, 844);
		for (const [width, theme] of [
			[390, 'dark'],
			[320, 'light'],
		] as const) {
			const host = inRoot(width, theme);
			await render(DatabaseStudio, {
				target: host,
				props: baseProps({ compact: true, section: 'tables' }),
			});
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			const nav = host.querySelector('nav') as HTMLElement;
			expect(nav.scrollWidth).toBeLessThanOrEqual(nav.clientWidth);
			const navBtns = Array.from(nav.querySelectorAll('button')) as HTMLElement[];
			expect(navBtns.length).toBe(5);
			const navRect = nav.getBoundingClientRect();
			for (const btn of navBtns) {
				const r = btn.getBoundingClientRect();
				expect(r.height).toBeGreaterThanOrEqual(44);
				expect(r.right).toBeLessThanOrEqual(navRect.right + 1);
			}
			host.remove();

			const sqlHost = inRoot(width, theme);
			await render(DatabaseStudio, {
				target: sqlHost,
				props: baseProps({ compact: true, section: 'query' }),
			});
			expect(sqlHost.scrollWidth).toBeLessThanOrEqual(sqlHost.clientWidth);
			const runBtn = page.getByRole('button', { name: 'Run query' });
			expect((await runBtn.element()).getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			const ta = sqlHost.querySelector('textarea') as HTMLTextAreaElement;
			expect(parseFloat(getComputedStyle(ta).fontSize)).toBeGreaterThanOrEqual(16);
			sqlHost.remove();
		}
	});
});
