import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import type { ProjectMembers, ProjectSecrets, ProjectUsage } from '$lib/adapters/api';
import type { Monitoring, TransferTarget } from '$lib/server/workspace';
import type { DeployRowData } from '$lib/projects/deploy';
import DeploymentsPanel from './DeploymentsPanel.svelte';
import MonitorUsagePanel from './MonitorUsagePanel.svelte';
import SecretsPanel from './SecretsPanel.svelte';
import TeamSettingsPanel from './TeamSettingsPanel.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 720, theme: 'dark' | 'light' = 'dark', pad = 12): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	host.style.padding = `${pad}px`;
	host.style.boxSizing = 'border-box';
	document.body.append(host);
	hosts.push(host);
	return host;
}

const RAW_ERROR_CODE_RE = /\b(400|401|403|404|409|410|429|500|502|503)\b|ERR_|too_many_codes|SQLSTATE|panicked at/i;

const DEPLOY_ROWS: DeployRowData[] = [
	{ id: 'pub-3', number: '#3', title: 'QRIS dynamic receipt & void order', meta: '14:04 today · by Koda', state: 'live', version: 3 },
	{ id: 'pub-2', number: '#2', title: 'Add Matcha Oat Latte stock count', meta: '11:20 today · by Mario', state: 'rollback', version: 2 },
	{ id: 'pub-1', number: '#1', title: 'Initial storefront launch', meta: '09:00 yesterday · by Koda', state: 'failed', error: '502 · ERR_BUILD', version: 1 },
];

const SAMPLE_MONITORING: Monitoring = {
	metrics: {
		range: '24h',
		step: '1h',
		buckets: [
			{ at: '2026-12-18T08:00:00Z', requests: 120, errors_4xx: 0, errors_5xx: 0, p50_ms: 18, p95_ms: 42, visitors: 38 },
			{ at: '2026-12-18T09:00:00Z', requests: 210, errors_4xx: 2, errors_5xx: 1, p50_ms: 22, p95_ms: 54, visitors: 62 },
			{ at: '2026-12-18T10:00:00Z', requests: 175, errors_4xx: 0, errors_5xx: 0, p50_ms: 19, p95_ms: 46, visitors: 51 },
		],
		totals: { requests: 505, errors_4xx: 2, errors_5xx: 1, p50_ms: 20, p95_ms: 48, visitors: 151 },
		previous_totals: { requests: 410, errors_4xx: 1, errors_5xx: 0, p50_ms: 19, p95_ms: 44, visitors: 120 },
		sources: [
			{ name: 'Instagram', share: 0.62 },
			{ name: 'WhatsApp', share: 0.38 },
		],
		form_sends: 14,
		uptime: { share: 0.998, since: '2026-12-16T08:00:00Z' },
		pageviews: 612,
		unique_visitors: 151,
		top_pages: [
			{ path: '/', views: 360 },
			{ path: '/menu', views: 252 },
		],
		client_error_count: 2,
		client_errors: [
			{ message: 'Cannot read properties of undefined', path: '/checkout', count: 2, last_seen: '2026-12-18T09:15:00Z' },
		],
		p95_load_ms: 340,
	},
	usage: [
		{
			service: 'web',
			container_id: 'c-1',
			stats: { cpu_percent: 4.2, memory_usage_bytes: 96 * 1024 * 1024, memory_limit_bytes: 512 * 1024 * 1024, memory_percent: 18.7, net_rx_bytes: 12 * 1024 * 1024, net_tx_bytes: 28 * 1024 * 1024 },
		},
	],
	logs: ['[web] listening on port 3000'],
	note: null,
};

const SAMPLE_USAGE: ProjectUsage = {
	month: '2026-12',
	current_month: '2026-12',
	timezone: 'Asia/Jakarta',
	counted_since: '2026-11-15T00:00:00Z',
	tokens: 185000,
	input_tokens: 120000,
	output_tokens: 65000,
	cached_input_tokens: 20000,
	own_key_tokens: 15000,
	calls: 42,
	spend_usd: 1.5,
	usd_to_idr: 16000,
	by_model: [
		{ admin_model_id: 'm1', provider: 'anthropic', model_id: 'claude-sonnet', label: 'Claude Sonnet', source: 'nomi', tokens: 170000, calls: 38, spend_usd: 1.5 },
		{ admin_model_id: 'm2', provider: 'openai', model_id: 'gpt-4o', label: 'GPT-4o', source: 'own_key', tokens: 15000, calls: 4, spend_usd: 0 },
	],
	by_person: [
		{ user_id: 'u1', name: 'Mario Prasetyo', tokens: 120000, calls: 28, spend_usd: 1.0 },
		{ user_id: 'u2', name: 'Sari Wulandari', tokens: 65000, calls: 14, spend_usd: 0.5 },
	],
	shows_people: true,
};

const SAMPLE_SECRETS: ProjectSecrets = {
	secrets: [
		{ name: 'MIDTRANS_SERVER_KEY', updated_at: '2026-12-18T08:00:00Z', updated_by_name: 'Mario' },
		{ name: 'WHATSAPP_WEBHOOK_TOKEN', updated_at: '2026-12-18T07:00:00Z', updated_by_name: 'Sari' },
	],
	can_edit: true,
};

const SAMPLE_PEOPLE: ProjectMembers = {
	access: 'org',
	my_role: 'admin',
	me: 'u1',
	people: [
		{ user_id: 'u1', name: 'Mario Prasetyo', email: 'mario@kopikita.id', avatar_url: null, org_role: 'owner', project_role: 'admin', is_owner: true, added_at: '2026-12-01T00:00:00Z' },
		{ user_id: 'u2', name: 'Sari Wulandari', email: 'sari@kopikita.id', avatar_url: null, org_role: 'member', project_role: 'member', is_owner: false, added_at: '2026-12-02T00:00:00Z' },
	],
};

const SAMPLE_TARGETS: TransferTarget[] = [
	{ id: 'org-kopi', name: 'Kopi Kita', is_personal: false, owner_name: 'Mario', my_role: 'owner' },
];

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('InfraPanels — DeploymentsPanel', () => {
	it('renders /redesign version timeline (v3 · Current) with zero raw error codes and interactive rollback', async () => {
		await page.viewport(1280, 800);
		const onRollback = vi.fn();
		const onStopPublish = vi.fn();
		const onFixFailure = vi.fn();

		const host = inRoot(720, 'dark');
		await render(DeploymentsPanel, {
			target: host,
			props: {
				available: true,
				liveUrl: 'https://warungkopi.apps.nomi.build',
				shownUrl: 'warungkopi.apps.nomi.build',
				rows: DEPLOY_ROWS,
				nextNumber: 4,
				role: 'admin',
				running: { id: 'pub-4', version: 4, elapsed: '00:18' },
				failure: {
					number: 3,
					step: 'build',
					message: '500 · ERR_BUNDLE_CRASH',
					tail: ['$ npm run build'],
					elapsed: '00:41',
					live: 2,
				},
				onRollback,
				onStopPublish,
				onFixFailure,
			},
		});

		const liveItem = host.querySelector('[data-deploy-status="live"]') as HTMLElement;
		expect(liveItem).not.toBeNull();
		expect(liveItem.textContent?.replace(/\s+/g, ' ')).toContain('v3 · Current');
		expect(host.textContent).toContain('v2');
		expect(host.textContent).toContain('v1');
		expect(host.textContent).not.toMatch(RAW_ERROR_CODE_RE);

		await userEvent.click(page.getByRole('button', { name: 'Rollback' }));
		expect(onRollback).toHaveBeenCalledWith('pub-2');
		await userEvent.click(page.getByRole('button', { name: 'Stop publish' }));
		expect(onStopPublish).toHaveBeenCalledWith('pub-4');
		await userEvent.click(page.getByRole('button', { name: 'Fix it' }));
		expect(onFixFailure).toHaveBeenCalledTimes(1);
	});

	it('adapts cleanly across tablet narrow (450px), mobile (390px), and 320px with full-width actions and zero clipping', async () => {
		for (const [vpW, vpH, width, theme] of [
			[820, 1180, 450, 'dark'],
			[390, 844, 390, 'light'],
			[390, 844, 320, 'dark'],
		] as const) {
			await page.viewport(vpW, vpH);
			const host = inRoot(width, theme);
			await render(DeploymentsPanel, {
				target: host,
				props: {
					available: true,
					liveUrl: 'https://warungkopi-super-long-subdomain.apps.nomi.build',
					rows: DEPLOY_ROWS,
					nextNumber: 4,
					role: 'admin',
					onRollback: vi.fn(),
				},
			});
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			const rbBtn = page.getByRole('button', { name: 'Rollback' }).element() as HTMLElement;
			const rbRect = rbBtn.getBoundingClientRect();
			if (width <= 440) {
				expect(rbRect.height).toBeGreaterThanOrEqual(44);
				const listRect = (host.querySelector('.dp-tl') as HTMLElement).getBoundingClientRect();
				expect(rbRect.width).toBeGreaterThanOrEqual(listRect.width - 72);
			}
			host.remove();
		}
	});
});

describe('InfraPanels — MonitorUsagePanel', () => {
	it('renders proportional desktop bar widths, right-aligned tabular-nums, and elevated Dark active range segments', async () => {
		await page.viewport(1280, 800);
		const onRangeChange = vi.fn();

		const host = inRoot(720, 'dark');
		await render(MonitorUsagePanel, {
			target: host,
			props: {
				mode: 'monitor',
				liveUrl: 'https://warungkopi.apps.nomi.build',
				range: '24h',
				monitoring: SAMPLE_MONITORING,
				onRangeChange,
			},
		});

		const barFill = host.querySelector('.ch-bar-fill') as HTMLElement;
		expect(barFill).not.toBeNull();
		expect(barFill.getBoundingClientRect().width).toBeGreaterThanOrEqual(32);

		const seg = host.querySelector('.mu-range-bar .nv-seg') as HTMLElement;
		const activeOpt = host.querySelector('.mu-range-bar .nv-seg-opt[data-active="true"]') as HTMLElement;
		expect(getComputedStyle(activeOpt).backgroundColor).toBe('oklch(0.228 0.009 260)');
		expect(getComputedStyle(activeOpt).backgroundColor).not.toBe(getComputedStyle(seg).backgroundColor);
		expect(getComputedStyle(activeOpt).boxShadow).not.toBe('none');

		const listMeta = host.querySelector('.dv-item-meta') as HTMLElement;
		expect(getComputedStyle(listMeta).fontVariantNumeric).toContain('tabular-nums');
		expect(['end', 'right']).toContain(getComputedStyle(listMeta).textAlign);

		await userEvent.click(page.getByRole('radio', { name: '7d' }));
		expect(onRangeChange).toHaveBeenCalledWith('7d');
		host.remove();

		const usageHost = inRoot(720, 'light');
		await render(MonitorUsagePanel, {
			target: usageHost,
			props: {
				mode: 'usage',
				usage: SAMPLE_USAGE,
			},
		});
		const numCell = usageHost.querySelector('.dv-table td:nth-child(2)') as HTMLElement;
		expect(['end', 'right']).toContain(getComputedStyle(numCell).textAlign);
		expect(getComputedStyle(numCell).fontVariantNumeric).toContain('tabular-nums');
	});

	it('uses compact 2-col KPI cards on mobile/tablet-narrow and falls back to 1-col at 320px', async () => {
		for (const [vpW, vpH, width, expectedCols] of [
			[820, 1180, 450, 2],
			[390, 844, 390, 2],
			[390, 844, 320, 1],
		] as const) {
			await page.viewport(vpW, vpH);
			const host = inRoot(width, width === 390 ? 'light' : 'dark');
			await render(MonitorUsagePanel, {
				target: host,
				props: {
					mode: 'monitor',
					liveUrl: 'https://warungkopi.apps.nomi.build',
					monitoring: SAMPLE_MONITORING,
				},
			});
			const grid = host.querySelector('.mu-kpi-grid') as HTMLElement;
			const cols = getComputedStyle(grid).gridTemplateColumns.split(' ').filter(Boolean).length;
			expect(cols).toBe(expectedCols);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();

			const uHost = inRoot(width, width === 390 ? 'dark' : 'light');
			await render(MonitorUsagePanel, {
				target: uHost,
				props: {
					mode: 'usage',
					usage: SAMPLE_USAGE,
				},
			});
			const uGrid = uHost.querySelector('.mu-usage-kpis') as HTMLElement;
			const uCols = getComputedStyle(uGrid).gridTemplateColumns.split(' ').filter(Boolean).length;
			expect(uCols).toBe(expectedCols);
			expect(uHost.scrollWidth).toBeLessThanOrEqual(uHost.clientWidth);
			uHost.remove();
		}
	});
});

describe('InfraPanels — SecretsPanel', () => {
	it('styles disabled primary Add button with neutral surface-2 and text-3 tokens (not faded accent)', async () => {
		await page.viewport(1280, 800);
		const probe = inRoot(680, 'dark');
		probe.innerHTML = '<span class="p-bg" style="background:var(--nv-surface-2);color:var(--nv-text-3)">x</span>';
		const tokenStyle = getComputedStyle(probe.querySelector('.p-bg') as HTMLElement);
		const expectedBg = tokenStyle.backgroundColor;
		const expectedColor = tokenStyle.color;
		probe.remove();

		const host = inRoot(680, 'dark');
		await render(SecretsPanel, {
			target: host,
			props: {
				secrets: SAMPLE_SECRETS,
				envName: '',
				envValue: '',
			},
		});
		const addBtn = page.getByRole('button', { name: 'Add variable' }).element() as HTMLButtonElement;
		expect(addBtn.disabled).toBe(true);
		const style = getComputedStyle(addBtn);
		expect(style.backgroundColor).toBe(expectedBg);
		expect(style.color).toBe(expectedColor);
		expect(parseFloat(style.opacity)).toBe(1);
	});

	it('stacks secret cards on narrow-tablet and mobile with >=40px touch targets, 16px inputs, and zero raw errors', async () => {
		for (const [vpW, vpH, width, theme] of [
			[820, 1180, 450, 'dark'],
			[390, 844, 390, 'light'],
			[390, 844, 320, 'dark'],
		] as const) {
			await page.viewport(vpW, vpH);
			const host = inRoot(width, theme);
			const onRemove = vi.fn();
			await render(SecretsPanel, {
				target: host,
				props: {
					secrets: SAMPLE_SECRETS,
					envName: 'API_KEY',
					envValue: 'secret',
					envError: { field: 'value', message: '500 · ERR_VAULT' },
					onRemove,
				},
			});
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			expect(host.textContent).not.toMatch(RAW_ERROR_CODE_RE);

			const row = host.querySelector('.sp-row') as HTMLElement;
			const copy = row.querySelector('.sp-copy') as HTMLElement;
			const trail = row.querySelector('.sp-trail') as HTMLElement;
			expect(trail.getBoundingClientRect().top).toBeGreaterThanOrEqual(copy.getBoundingClientRect().bottom - 2);

			const removeBtn = page.getByRole('button', { name: 'Remove MIDTRANS_SERVER_KEY' }).element() as HTMLElement;
			expect(removeBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(40);
			expect(removeBtn.getBoundingClientRect().width).toBeGreaterThanOrEqual(40);

			const inputEl = host.querySelector('input') as HTMLInputElement;
			expect(parseFloat(getComputedStyle(inputEl).fontSize)).toBeGreaterThanOrEqual(16);

			await userEvent.click(removeBtn);
			expect(onRemove).toHaveBeenCalledWith('MIDTRANS_SERVER_KEY');
			host.remove();
		}
	});
});

describe('InfraPanels — TeamSettingsPanel', () => {
	it('elevates Dark active access segments and validates plain error copy', async () => {
		await page.viewport(1280, 800);
		const onAccessChange = vi.fn();
		const host = inRoot(720, 'dark');
		await render(TeamSettingsPanel, {
			target: host,
			props: {
				mode: 'people',
				projectId: 'proj-kopi',
				projectName: 'Warung Kopi',
				orgName: 'Kopi Kita',
				people: SAMPLE_PEOPLE,
				projectAdmin: true,
				peopleError: '429 · too_many_codes',
				onAccessChange,
			},
		});

		expect(host.textContent).not.toMatch(RAW_ERROR_CODE_RE);
		const seg = host.querySelector('.ts-access-row .nv-seg') as HTMLElement;
		const activeOpt = host.querySelector('.ts-access-row .nv-seg-opt[data-active="true"]') as HTMLElement;
		expect(getComputedStyle(activeOpt).backgroundColor).toBe('oklch(0.228 0.009 260)');
		expect(getComputedStyle(activeOpt).backgroundColor).not.toBe(getComputedStyle(seg).backgroundColor);
		expect(getComputedStyle(activeOpt).boxShadow).not.toBe('none');

		await userEvent.click(page.getByRole('radio', { name: 'Only people added' }));
		expect(onAccessChange).toHaveBeenCalledWith('members');
	});

	it('stacks ownership/danger-zone rows at <=480px with full-width action buttons, 16px inputs, and zero overflow at 320px', async () => {
		for (const [vpW, vpH, width, theme] of [
			[820, 1180, 450, 'dark'],
			[390, 844, 390, 'light'],
			[390, 844, 320, 'dark'],
		] as const) {
			await page.viewport(vpW, vpH);
			const host = inRoot(width, theme);
			const onOpenDialog = vi.fn();
			await render(TeamSettingsPanel, {
				target: host,
				props: {
					mode: 'settings',
					projectId: 'proj-kopi',
					projectName: 'Warung Kopi',
					orgName: 'Kopi Kita',
					liveUrl: 'https://warungkopi.apps.nomi.build',
					people: SAMPLE_PEOPLE,
					secretsCount: 2,
					showcased: false,
					canEditShowcase: true,
					projectAdmin: true,
					targets: SAMPLE_TARGETS,
					onToggleShowcase: vi.fn(),
					onOpenDialog,
				},
			});
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			const deleteBtn = page.getByRole('button', { name: 'Delete…' }).element() as HTMLElement;
			const deleteRow = deleteBtn.closest('.sr-row') as HTMLElement;
			const copyEl = deleteRow.querySelector('.sr-copy') as HTMLElement;
			expect(deleteBtn.getBoundingClientRect().top).toBeGreaterThanOrEqual(copyEl.getBoundingClientRect().bottom - 2);
			expect(deleteBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(deleteBtn.getBoundingClientRect().width).toBeGreaterThanOrEqual(deleteRow.clientWidth - 40);

			const switchEl = host.querySelector('.nv-switch') as HTMLElement;
			const switchRow = switchEl.closest('.sr-row') as HTMLElement;
			const switchCopy = switchRow.querySelector('.sr-copy') as HTMLElement;
			expect(Math.abs(switchEl.getBoundingClientRect().top - switchCopy.getBoundingClientRect().top)).toBeLessThanOrEqual(24);

			await userEvent.click(deleteBtn);
			expect(onOpenDialog).toHaveBeenCalledWith('delete');
			host.remove();

			const pHost = inRoot(width, theme);
			await render(TeamSettingsPanel, {
				target: pHost,
				props: {
					mode: 'people',
					projectId: 'proj-kopi',
					projectName: 'Warung Kopi',
					orgName: 'Kopi Kita',
					people: SAMPLE_PEOPLE,
					projectAdmin: true,
				},
			});
			expect(pHost.scrollWidth).toBeLessThanOrEqual(pHost.clientWidth);
			const emailInput = pHost.querySelector('input[type="email"]') as HTMLInputElement;
			expect(parseFloat(getComputedStyle(emailInput).fontSize)).toBeGreaterThanOrEqual(16);
			pHost.remove();
		}
	});
});
