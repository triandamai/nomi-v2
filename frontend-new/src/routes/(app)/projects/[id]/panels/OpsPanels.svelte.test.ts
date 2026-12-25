import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import type { BoardColumn, ExportSummary, ProjectDomain, ProjectMembers, ProjectSecrets, ProjectUsage } from '$lib/adapters/api';
import type { Monitoring, TransferTarget } from '$lib/server/workspace';
import type { DeployRowData } from '$lib/projects/deploy';
import type { OwnDomain } from '$lib/projects/domains';
import DeploymentsPanel from './DeploymentsPanel.svelte';
import MonitorUsagePanel from './MonitorUsagePanel.svelte';
import IssuesPanel from './IssuesPanel.svelte';
import DomainSeoPanel from './DomainSeoPanel.svelte';
import SecretsPanel from './SecretsPanel.svelte';
import TeamSettingsPanel from './TeamSettingsPanel.svelte';
import PublishShareExportDialogs from './PublishShareExportDialogs.svelte';

const hosts: HTMLElement[] = [];

function inRoot(width = 720, theme: 'dark' | 'light' = 'dark'): HTMLElement {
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

const DEPLOY_ROWS: DeployRowData[] = [
	{ id: 'pub-3', number: '#3', title: 'Deploy #3', meta: '14:04 today · by Koda', state: 'live', version: 3 },
	{ id: 'pub-2', number: '#2', title: 'Deploy #2', meta: '11:20 today · by Mario', state: 'rollback', version: 2 },
	{ id: 'pub-1', number: '#1', title: 'First deploy', meta: '09:00 yesterday · by Koda', state: 'failed', error: '502 · ERR_BUILD', version: 1 },
];

const SAMPLE_MONITORING: Monitoring = {
	metrics: {
		range: '24h',
		step: '1h',
		buckets: [
			{ at: '2026-12-18T08:00:00Z', requests: 120, errors_4xx: 0, errors_5xx: 0, p50_ms: 18, p95_ms: 42, visitors: 38 },
			{ at: '2026-12-18T09:00:00Z', requests: 210, errors_4xx: 2, errors_5xx: 1, p50_ms: 22, p95_ms: 54, visitors: 62 },
		],
		totals: { requests: 330, errors_4xx: 2, errors_5xx: 1, p50_ms: 20, p95_ms: 48, visitors: 100 },
		previous_totals: { requests: 290, errors_4xx: 1, errors_5xx: 0, p50_ms: 19, p95_ms: 44, visitors: 88 },
		sources: [
			{ name: 'Instagram', share: 0.62 },
			{ name: 'WhatsApp', share: 0.38 },
		],
		form_sends: 14,
		uptime: { share: 0.998, since: '2026-12-16T08:00:00Z' },
		pageviews: 412,
		unique_visitors: 100,
		top_pages: [
			{ path: '/', views: 260 },
			{ path: '/menu', views: 152 },
		],
		client_error_count: 2,
		client_errors: [
			{ message: 'Cannot read properties of undefined (reading total)', path: '/checkout', count: 2, last_seen: '2026-12-18T09:15:00Z' },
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
	logs: ['[web] listening on port 3000', '[web] GET /menu 200 12ms'],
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

const SAMPLE_BOARD: BoardColumn[] = [
	{
		id: 'col-backlog',
		name: 'Backlog',
		position: 0,
		fixed: 'backlog',
		issues: [
			{
				number: 12,
				title: 'Add QRIS receipt download button',
				kind: 'enhancement',
				severity: 'medium',
				status: 'open',
				column_id: 'col-backlog',
				position: 0,
				due_on: '2026-12-25',
				points: 2,
				crew_agent: 'coding',
				assigned_by_agent: null,
				crew_state: null,
				session_id: null,
			},
		],
	},
	{
		id: 'col-ready',
		name: 'Ready to dev',
		position: 1,
		fixed: 'ready',
		issues: [
			{
				number: 11,
				title: 'Fix mobile menu price wrap',
				kind: 'bug',
				severity: 'high',
				status: 'open',
				column_id: 'col-ready',
				position: 0,
				due_on: null,
				points: 1,
				crew_agent: 'coding',
				assigned_by_agent: null,
				crew_state: 'failed',
				session_id: 'sess-issue-11',
			},
		],
	},
	{ id: 'col-done', name: 'Done', position: 2, fixed: 'done', issues: [] },
	{ id: 'col-closed', name: 'Closed', position: 3, fixed: 'closed', issues: [] },
];

const SAMPLE_ADDRESS: ProjectDomain = {
	hostname: 'warungkopi.apps.nomi.build',
	subdomain: 'warungkopi',
	url: 'https://warungkopi.apps.nomi.build',
	can_edit: true,
	base_domain: 'apps.nomi.build',
	pending_hostname: null,
};

const SAMPLE_OWN_DOMAINS: OwnDomain[] = [
	{
		hostname: 'kopikita.id',
		records: [
			{ type: 'CNAME', name: '@', value: 'warungkopi.apps.nomi.build', status: 'found' },
			{ type: 'TXT', name: '_nomi-verify.kopikita.id', value: 'nomi-verify=abc123', status: 'waiting' },
		],
		checked_at: '2026-12-18T10:00:00Z',
		verified_at: null,
		primary: false,
		https: 'pending',
		created_at: '2026-12-18T09:00:00Z',
	},
];

const SAMPLE_SECRETS: ProjectSecrets = {
	secrets: [{ name: 'MIDTRANS_KEY', updated_at: '2026-12-18T08:00:00Z', updated_by_name: 'Mario' }],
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

const SAMPLE_EXPORT: ExportSummary = {
	name: 'warung-kopi',
	files: 1,
	bytes: 2048,
	database: 'postgres',
	env: ['MIDTRANS_KEY'],
};

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
});

describe('DeploymentsPanel', () => {
	it('wires Stop publish, Fix it, Rollback, and Empty/Loading/Error states with zero raw error codes', async () => {
		await page.viewport(1280, 800);
		const onStopPublish = vi.fn();
		const onRollback = vi.fn();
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
					message: "Cannot find module './PickupSlots.svelte'",
					tail: ['$ npm run build', "error: Cannot find module './PickupSlots.svelte'"],
					elapsed: '00:41',
					live: 2,
				},
				onStopPublish,
				onRollback,
				onFixFailure,
			},
		});

		expect(host.textContent).toContain('00:18');
		expect(host.textContent).not.toMatch(RAW_ERROR_CODE_RE);
		await userEvent.click(page.getByRole('button', { name: 'Stop publish' }));
		expect(onStopPublish).toHaveBeenCalledWith('pub-4');

		await userEvent.click(page.getByRole('button', { name: 'Fix it' }));
		expect(onFixFailure).toHaveBeenCalledTimes(1);

		await userEvent.click(page.getByRole('button', { name: 'Rollback' }));
		expect(onRollback).toHaveBeenCalledWith('pub-2');
		host.remove();

		const unavailHost = inRoot(600, 'light');
		await render(DeploymentsPanel, {
			target: unavailHost,
			props: { available: false, rows: [], nextNumber: 1 },
		});
		expect(unavailHost.textContent).toContain('Publishing isn’t set up here');
		unavailHost.remove();

		const loadHost = inRoot(600, 'dark');
		await render(DeploymentsPanel, {
			target: loadHost,
			props: { available: true, rows: [], nextNumber: 1, loading: true },
		});
		expect(loadHost.querySelector('[role="status"]')).not.toBeNull();
		loadHost.remove();

		const errHost = inRoot(600, 'light');
		await render(DeploymentsPanel, {
			target: errHost,
			props: { available: true, rows: [], nextNumber: 1, error: '503 · ERR_DEPLOY_DOWN' },
		});
		expect(errHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
	});
});

describe('MonitorUsagePanel', () => {
	it('renders Monitor with 1h/24h/7d Segmented, ChartCard with Table toggle, Not measured fallback, and Ask Koda to fix', async () => {
		await page.viewport(1280, 800);
		const onRangeChange = vi.fn();
		const onAskKodaFixError = vi.fn();

		const host = inRoot(720, 'dark');
		await render(MonitorUsagePanel, {
			target: host,
			props: {
				mode: 'monitor',
				liveUrl: 'https://warungkopi.apps.nomi.build',
				site: false,
				range: '24h',
				monitoring: SAMPLE_MONITORING,
				onRangeChange,
				onAskKodaFixError,
			},
		});

		await userEvent.click(page.getByRole('radio', { name: '7d' }));
		expect(onRangeChange).toHaveBeenCalledWith('7d');

		await userEvent.click(page.getByRole('radio', { name: 'Table' }));
		expect(host.querySelector('table')).not.toBeNull();

		await userEvent.click(page.getByRole('button', { name: 'Ask Koda to fix' }));
		expect(onAskKodaFixError).toHaveBeenCalledTimes(1);
		host.remove();

		const unpubHost = inRoot(600, 'light');
		await render(MonitorUsagePanel, {
			target: unpubHost,
			props: { mode: 'monitor', liveUrl: null },
		});
		expect(unpubHost.textContent).toContain('Nothing running yet');
		unpubHost.remove();

		const notMeasuredHost = inRoot(600, 'dark');
		await render(MonitorUsagePanel, {
			target: notMeasuredHost,
			props: {
				mode: 'monitor',
				liveUrl: 'https://warungkopi.apps.nomi.build',
				monitoring: {
					metrics: {
						...SAMPLE_MONITORING.metrics!,
						totals: { requests: null, errors_4xx: null, errors_5xx: null, p50_ms: null, p95_ms: null, visitors: null },
						sources: null,
						form_sends: null,
						uptime: null,
						pageviews: null,
						unique_visitors: null,
						p95_load_ms: null,
					},
					usage: null,
					logs: null,
					note: null,
				},
			},
		});
		expect(notMeasuredHost.textContent).toContain('Not measured');
		notMeasuredHost.remove();

		const loadMonHost = inRoot(600, 'light');
		await render(MonitorUsagePanel, {
			target: loadMonHost,
			props: { mode: 'monitor', liveUrl: 'https://warungkopi.apps.nomi.build', monitorLoading: true },
		});
		expect(loadMonHost.querySelector('[role="status"]')).not.toBeNull();
		loadMonHost.remove();

		const errMonHost = inRoot(600, 'dark');
		await render(MonitorUsagePanel, {
			target: errMonHost,
			props: { mode: 'monitor', liveUrl: 'https://warungkopi.apps.nomi.build', monitorFailed: true },
		});
		expect(errMonHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
		errMonHost.remove();
	});

	it('uses plain-language Load speed label instead of P95 in both app and site monitor modes', async () => {
		await page.viewport(1280, 800);
		for (const site of [false, true]) {
			const host = inRoot(720, site ? 'light' : 'dark');
			await render(MonitorUsagePanel, {
				target: host,
				props: {
					mode: 'monitor',
					liveUrl: 'https://warungkopi.apps.nomi.build',
					site,
					range: '24h',
					monitoring: SAMPLE_MONITORING,
				},
			});
			expect(host.textContent).toContain('Load speed');
			expect(host.textContent).not.toContain('P95');
			host.remove();
		}
	});

	it('renders Usage with real Rp breakdown, month picker, admin-gated by_person, and zero fabricated caps', async () => {
		await page.viewport(1280, 800);
		const onUsageMonthChange = vi.fn();

		const adminHost = inRoot(720, 'light');
		await render(MonitorUsagePanel, {
			target: adminHost,
			props: {
				mode: 'usage',
				usage: SAMPLE_USAGE,
				onUsageMonthChange,
			},
		});
		expect(adminHost.textContent).toContain('Rp 24.000');
		expect(adminHost.textContent).toContain('Claude Sonnet');
		expect(adminHost.textContent).toContain('Mario Prasetyo');
		expect(adminHost.textContent).not.toMatch(/sandbox.*hours|top-up|max_published/i);
		await userEvent.click(page.getByRole('button', { name: 'Previous month' }));
		expect(onUsageMonthChange).toHaveBeenCalledWith('2026-11');
		adminHost.remove();

		const memberHost = inRoot(720, 'dark');
		await render(MonitorUsagePanel, {
			target: memberHost,
			props: {
				mode: 'usage',
				usage: { ...SAMPLE_USAGE, shows_people: false },
			},
		});
		expect(memberHost.textContent).not.toContain('Mario Prasetyo');
		memberHost.remove();

		const emptyUsageHost = inRoot(600, 'light');
		await render(MonitorUsagePanel, {
			target: emptyUsageHost,
			props: { mode: 'usage', usage: { ...SAMPLE_USAGE, calls: 0, tokens: 0, spend_usd: 0, by_model: [], by_person: [] } },
		});
		expect(emptyUsageHost.textContent).toContain('No tokens used');
		emptyUsageHost.remove();

		const errUsageHost = inRoot(600, 'dark');
		await render(MonitorUsagePanel, {
			target: errUsageHost,
			props: { mode: 'usage', usageFailed: true },
		});
		expect(errUsageHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
	});
});

describe('IssuesPanel', () => {
	it('renders Kanban columns with Move, Retry, Ask Koda to fix, and calm mobile tabbed layout', async () => {
		await page.viewport(1280, 800);
		const onMove = vi.fn();
		const onRetryIssue = vi.fn();
		const onAskKodaFix = vi.fn();

		const host = inRoot(900, 'dark');
		await render(IssuesPanel, {
			target: host,
			props: {
				columns: SAMPLE_BOARD,
				onMove,
				onRetryIssue,
				onAskKodaFix,
			},
		});

		expect(host.textContent).toContain('Backlog');
		expect(host.querySelector('.ip-mobile-tabs')).toBeNull();
		expect(host.textContent).toContain('Ready to dev');
		expect(host.textContent).toContain('Fix mobile menu price wrap');

		await userEvent.selectOptions(page.getByRole('combobox', { name: 'Move #12 to' }), 'col-ready');
		expect(onMove).toHaveBeenCalledWith(12, 'col-ready', 1);

		await userEvent.click(page.getByRole('button', { name: 'Try again' }));
		expect(onRetryIssue).toHaveBeenCalledWith(11);

		await userEvent.click(page.getByRole('button', { name: 'Ask Koda to fix' }).first());
		expect(onAskKodaFix).toHaveBeenCalledTimes(1);
		host.remove();

		await page.viewport(390, 844);
		const mobHost = inRoot(320, 'light');
		await render(IssuesPanel, {
			target: mobHost,
			props: { columns: SAMPLE_BOARD, onMove, onRetryIssue, onAskKodaFix },
		});
		expect(mobHost.scrollWidth).toBeLessThanOrEqual(mobHost.clientWidth);
		const tabList = mobHost.querySelector('[role="tablist"]') as HTMLElement;
		expect(tabList.scrollWidth).toBeLessThanOrEqual(tabList.clientWidth);
		const tabs = Array.from(tabList.querySelectorAll('[role="tab"]')) as HTMLElement[];
		expect(tabs.length).toBe(5);
		const tabListRect = tabList.getBoundingClientRect();
		for (const tab of tabs) {
			const r = tab.getBoundingClientRect();
			expect(r.height).toBeGreaterThanOrEqual(44);
			expect(r.right).toBeLessThanOrEqual(tabListRect.right + 1);
		}
		mobHost.remove();

		const unknownKindHost = inRoot(600, 'dark');
		const exoticColumns: BoardColumn[] = [
			{
				...SAMPLE_BOARD[0],
				issues: [
					{
						...SAMPLE_BOARD[0].issues[0],
						number: 99,
						kind: 'chore' as BoardColumn['issues'][number]['kind'],
						severity: 'urgent' as BoardColumn['issues'][number]['severity'],
					},
				],
			},
		];
		await render(IssuesPanel, {
			target: unknownKindHost,
			props: { columns: exoticColumns, onMove },
		});
		expect(unknownKindHost.textContent).toContain('chore');
		expect(unknownKindHost.textContent).toContain('urgent');
		unknownKindHost.remove();

		const emptyBoardHost = inRoot(600, 'dark');
		await render(IssuesPanel, {
			target: emptyBoardHost,
			props: { columns: SAMPLE_BOARD.map((col) => ({ ...col, issues: [] })), onMove },
		});
		expect(emptyBoardHost.textContent).toContain('No issues yet');
		emptyBoardHost.remove();

		const loadBoardHost = inRoot(600, 'light');
		await render(IssuesPanel, {
			target: loadBoardHost,
			props: { columns: null, loading: true, onMove },
		});
		expect(loadBoardHost.querySelector('[role="status"]')).not.toBeNull();
		loadBoardHost.remove();

		const errBoardHost = inRoot(600, 'dark');
		await render(IssuesPanel, {
			target: errBoardHost,
			props: { columns: null, failed: true, onMove },
		});
		expect(errBoardHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
	});

	it('fixes 1 pt / 2 pts pluralization, tailored CTA copy, 320px stacked actions, and tablet 2x2 vs narrow inline layout', async () => {
		await page.viewport(1280, 800);
		const onMove = vi.fn();
		const onRetryIssue = vi.fn();
		const onAskKodaFix = vi.fn();

		const deskHost = inRoot(900, 'dark');
		await render(IssuesPanel, {
			target: deskHost,
			props: { columns: SAMPLE_BOARD, onMove, onRetryIssue, onAskKodaFix },
		});
		expect(deskHost.textContent).toContain('1 pt');
		expect(deskHost.textContent).not.toContain('1 pts');
		expect(deskHost.textContent).toContain('2 pts');
		expect(deskHost.textContent).toContain('Ask Koda to build');
		expect(deskHost.textContent).toContain('Ask Koda to fix');
		deskHost.remove();

		await page.viewport(820, 1180);
		const tabletWide = inRoot(780, 'dark');
		await render(IssuesPanel, {
			target: tabletWide,
			props: { columns: SAMPLE_BOARD, onMove, onRetryIssue, onAskKodaFix },
		});
		const wideBoard = tabletWide.querySelector('.ip-board') as HTMLElement;
		expect(getComputedStyle(wideBoard).display).toBe('grid');
		tabletWide.remove();

		const tabletNarrow = inRoot(450, 'light');
		await render(IssuesPanel, {
			target: tabletNarrow,
			props: { columns: SAMPLE_BOARD, onMove, onRetryIssue, onAskKodaFix },
		});
		const narrowTabs = tabletNarrow.querySelector('[role="tablist"]') as HTMLElement;
		expect(getComputedStyle(narrowTabs).display).not.toBe('none');
		expect(tabletNarrow.scrollWidth).toBeLessThanOrEqual(tabletNarrow.clientWidth);
		tabletNarrow.remove();

		await page.viewport(320, 640);
		const mob320 = inRoot(320, 'dark');
		await render(IssuesPanel, {
			target: mob320,
			props: { columns: SAMPLE_BOARD, onMove, onRetryIssue, onAskKodaFix },
		});
		const failedCard = mob320.querySelector('[data-card="11"]') as HTMLElement;
		const cardRect = failedCard.getBoundingClientRect();
		const retryBtn = page.getByRole('button', { name: 'Try again' }).element() as HTMLElement;
		const fixBtn = page.getByRole('button', { name: 'Ask Koda to fix' }).element() as HTMLElement;
		const retryRect = retryBtn.getBoundingClientRect();
		const fixRect = fixBtn.getBoundingClientRect();
		expect(fixRect.top).toBeGreaterThanOrEqual(retryRect.bottom - 1);
		expect(retryRect.right).toBeLessThanOrEqual(cardRect.right + 1);
		expect(fixRect.right).toBeLessThanOrEqual(cardRect.right + 1);
		expect(retryRect.height).toBeGreaterThanOrEqual(44);
		expect(fixRect.height).toBeGreaterThanOrEqual(44);
		expect(mob320.scrollWidth).toBeLessThanOrEqual(mob320.clientWidth);
	});
});

describe('DomainSeoPanel', () => {
	it('renders Nomi subdomain check, custom domain DNS records without faking https issued, and v4 SEO form', async () => {
		await page.viewport(1280, 800);
		const onCheckDomain = vi.fn();
		const onSaveSeo = vi.fn();

		const domHost = inRoot(720, 'dark');
		await render(DomainSeoPanel, {
			target: domHost,
			props: {
				mode: 'domain',
				address: SAMPLE_ADDRESS,
				ownDomains: SAMPLE_OWN_DOMAINS,
				liveUrl: SAMPLE_ADDRESS.url,
				onCheckDomain,
			},
		});

		expect(domHost.textContent).toContain('warungkopi.apps.nomi.build');
		expect(domHost.textContent).toContain('kopikita.id');
		expect(domHost.textContent).toContain('found');
		expect(domHost.textContent).toContain('waiting');
		expect(domHost.textContent).not.toContain('HTTPS on');
		await userEvent.click(page.getByRole('button', { name: 'Check now' }));
		expect(onCheckDomain).toHaveBeenCalledWith('kopikita.id');
		domHost.remove();

		const seoHost = inRoot(1240, 'light');
		await render(DomainSeoPanel, {
			target: seoHost,
			props: {
				mode: 'seo',
				seoTitle: 'Warung Kopi Kita',
				seoDescription: 'Kopi susu gula aren terbaik di Kemang.',
				previewHost: 'warungkopi.apps.nomi.build',
				canEditSeo: true,
				onSaveSeo,
			},
		});
		expect(seoHost.textContent).toContain('Warung Kopi Kita');
		const ogPreview = seoHost.querySelector('.dm-og-large') as HTMLElement;
		expect(ogPreview.getBoundingClientRect().width).toBeLessThanOrEqual(520);
		const bannerLabelMatches = (seoHost.textContent ?? '').match(/Share banner \(og:image\)/g) ?? [];
		expect(bannerLabelMatches.length).toBe(1);
		await userEvent.click(page.getByRole('button', { name: 'Save SEO' }));
		expect(onSaveSeo).toHaveBeenCalledTimes(1);
		seoHost.remove();

		const emptyDomHost = inRoot(600, 'dark');
		await render(DomainSeoPanel, {
			target: emptyDomHost,
			props: {
				mode: 'domain',
				address: { ...SAMPLE_ADDRESS, hostname: null, url: null },
				liveUrl: null,
				domainError: '502 · ERR_DNS_LOOKUP',
			},
		});
		expect(emptyDomHost.textContent).toContain('No address yet');
		expect(emptyDomHost.textContent).toContain('Use your own domain');
		expect(emptyDomHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
	});

	it('enforces minimal Nomi typography, zero middle dots, calm warning badges, and integrated Change address placement', async () => {
		await page.viewport(1280, 800);
		const domHost = inRoot(1160, 'light');
		await render(DomainSeoPanel, {
			target: domHost,
			props: {
				mode: 'domain',
				address: SAMPLE_ADDRESS,
				ownDomains: SAMPLE_OWN_DOMAINS,
				liveUrl: SAMPLE_ADDRESS.url,
			},
		});

		const root = domHost.querySelector('.dm-root') as HTMLElement;
		expect(root.getBoundingClientRect().width).toBeGreaterThanOrEqual(1120);

		const secTitle = domHost.querySelector('.dm-sec-title') as HTMLElement;
		expect(getComputedStyle(secTitle).textTransform).toBe('none');
		expect(Number(getComputedStyle(secTitle).fontWeight)).toBeLessThanOrEqual(500);

		const hostEl = domHost.querySelector('.dm-addr-host') as HTMLElement;
		expect(Number(getComputedStyle(hostEl).fontWeight)).toBeLessThanOrEqual(500);
		expect(getComputedStyle(hostEl).fontFamily.toLowerCase()).not.toContain('mono');

		const thEl = domHost.querySelector('.dm-table th') as HTMLElement;
		expect(Number(getComputedStyle(thEl).fontWeight)).toBeLessThanOrEqual(500);

		const cardTitle = domHost.querySelector('.dm-card-title') as HTMLElement;
		expect(Number(getComputedStyle(cardTitle).fontWeight)).toBeLessThanOrEqual(500);

		expect(domHost.textContent).not.toContain('·');

		const hostHeaders = Array.from(domHost.querySelectorAll('.dm-addr-host')).filter(
			(el) => el.textContent?.trim() === 'kopikita.id',
		);
		expect(hostHeaders.length).toBe(1);

		const changeBtn = page.getByRole('button', { name: 'Change address' }).element() as HTMLElement;
		const addrCard = domHost.querySelector('.dm-sec .dm-card') as HTMLElement;
		expect(addrCard.contains(changeBtn)).toBe(true);
		domHost.remove();
	});

	it('renders stacked DNS record cards with unclipped values, copy buttons >=38px, status pills, and neutral disabled button at <=520px', async () => {
		for (const [vpW, vpH, hostW, theme] of [
			[820, 1180, 450, 'dark'],
			[390, 844, 390, 'light'],
			[320, 640, 320, 'dark'],
		] as const) {
			await page.viewport(vpW, vpH);
			const domHost = inRoot(hostW, theme);
			await render(DomainSeoPanel, {
				target: domHost,
				props: {
					mode: 'domain',
					address: SAMPLE_ADDRESS,
					ownDomains: SAMPLE_OWN_DOMAINS,
					liveUrl: SAMPLE_ADDRESS.url,
					newDomain: '',
					renaming: true,
					subdomainName: 'warung-kopi',
				},
			});

			const card = domHost.querySelector('section[aria-label="kopikita.id"]') as HTMLElement;
			const cardRect = card.getBoundingClientRect();
			const rows = Array.from(card.querySelectorAll('tbody tr')) as HTMLElement[];
			expect(rows.length).toBe(2);
			for (const row of rows) {
				expect(getComputedStyle(row).display).toBe('grid');
				const rowRect = row.getBoundingClientRect();
				expect(rowRect.right).toBeLessThanOrEqual(cardRect.right + 1);
			}
			const copyBtns = Array.from(card.querySelectorAll('.dm-copy-btn')) as HTMLElement[];
			expect(copyBtns.length).toBe(2);
			for (const btn of copyBtns) {
				const br = btn.getBoundingClientRect();
				expect(br.width).toBeGreaterThanOrEqual(38);
				expect(br.height).toBeGreaterThanOrEqual(38);
				expect(br.right).toBeLessThanOrEqual(cardRect.right + 1);
			}
			const thead = card.querySelector('thead') as HTMLElement;
			expect(getComputedStyle(thead).display).toBe('none');
			const addBtn = page.getByRole('button', { name: 'Add domain' }).element() as HTMLButtonElement;
			expect(addBtn.disabled).toBe(true);
			expect(getComputedStyle(addBtn).opacity).toBe('1');
			const subInput = domHost.querySelector('input') as HTMLInputElement;
			expect(parseFloat(getComputedStyle(subInput).fontSize)).toBeGreaterThanOrEqual(16);
			expect(domHost.scrollWidth).toBeLessThanOrEqual(domHost.clientWidth);
			domHost.remove();
		}
	});
});

describe('SecretsPanel', () => {
	it('validates ^[A-Z][A-Z0-9_]*$ with plain copy, renders masked secrets, and exposes zero raw error codes', async () => {
		await page.viewport(1280, 800);
		const onSave = vi.fn().mockResolvedValue(true);
		const onRemove = vi.fn();

		const host = inRoot(680, 'dark');
		await render(SecretsPanel, {
			target: host,
			props: {
				secrets: SAMPLE_SECRETS,
				envName: '1bad',
				envValue: '1234',
				onSave,
				onRemove,
			},
		});

		expect(host.textContent).toContain('MIDTRANS_KEY');
		expect(host.textContent).toContain('••••••');
		await userEvent.click(page.getByRole('button', { name: 'Add variable' }));
		expect(host.textContent).toContain('Capitals, digits and underscores, starting with a letter (ADMIN_PIN).');
		expect(onSave).not.toHaveBeenCalled();

		await userEvent.click(page.getByRole('button', { name: 'Remove MIDTRANS_KEY' }));
		expect(onRemove).toHaveBeenCalledWith('MIDTRANS_KEY');
		host.remove();

		const emptySecHost = inRoot(600, 'light');
		await render(SecretsPanel, {
			target: emptySecHost,
			props: { secrets: { secrets: [], can_edit: true }, loadError: null },
		});
		expect(emptySecHost.textContent).toContain('No variables yet.');
		emptySecHost.remove();

		const errSecHost = inRoot(600, 'dark');
		await render(SecretsPanel, {
			target: errSecHost,
			props: { secrets: null, loadError: '500 · ERR_VAULT_LOCKED' },
		});
		expect(errSecHost.textContent).not.toMatch(RAW_ERROR_CODE_RE);
	});
});

describe('TeamSettingsPanel', () => {
	it('supports People invites, role change, access Segmented, and Settings Transfer/Delete exact-name confirm', async () => {
		await page.viewport(1280, 800);
		const onAccessChange = vi.fn();
		const onChangeRole = vi.fn();
		const onSubmitDelete = vi.fn();

		const peopleHost = inRoot(720, 'dark');
		await render(TeamSettingsPanel, {
			target: peopleHost,
			props: {
				mode: 'people',
				projectId: 'proj-kopi',
				projectName: 'Warung Kopi',
				orgName: 'Kopi Kita',
				people: SAMPLE_PEOPLE,
				projectAdmin: true,
				invited: { email: 'budi@kopi.id', added: false, path: '/invite/abc-123', expiresAt: new Date(Date.now() + 7 * 86400_000).toISOString() },
				onAccessChange,
				onChangeRole,
			},
		});

		await userEvent.selectOptions(page.getByRole('combobox', { name: 'Sari Wulandari’s role' }), 'viewer');
		expect(onChangeRole).toHaveBeenCalledWith('u2', 'viewer', 'Sari Wulandari');
		await userEvent.click(page.getByRole('radio', { name: 'Only people added' }));
		expect(onAccessChange).toHaveBeenCalledWith('members');
		expect(peopleHost.textContent).toContain('Invite sent');
		peopleHost.remove();

		const settingsHost = inRoot(720, 'light');
		await render(TeamSettingsPanel, {
			target: settingsHost,
			props: {
				mode: 'settings',
				projectId: 'proj-kopi',
				projectName: 'Warung Kopi',
				orgName: 'Kopi Kita',
				people: SAMPLE_PEOPLE,
				secretsCount: 1,
				projectAdmin: true,
				activeDialog: 'delete',
				targets: SAMPLE_TARGETS,
				confirmName: 'Warung Kopi',
				onSubmitDelete,
			},
		});
		const dlg = page.getByRole('dialog', { name: 'Delete Warung Kopi?' });
		expect(dlg).toBeDefined();
		await userEvent.click(page.getByRole('button', { name: 'Delete forever' }));
		expect(onSubmitDelete).toHaveBeenCalledWith('Warung Kopi');
	});
});

describe('PublishShareExportDialogs', () => {
	it('renders Confirm Publish with real change count, Share links & showcase toggle, Export ZIP & GitHub Push validation', async () => {
		await page.viewport(1280, 800);
		const onConfirmPublish = vi.fn();
		const onToggleShowcase = vi.fn();
		const onPushGithub = vi.fn();

		const pubHost = inRoot(720, 'dark');
		await render(PublishShareExportDialogs, {
			target: pubHost,
			props: {
				projectId: 'proj-kopi',
				projectName: 'warung-kopi',
				liveUrl: 'https://warungkopi.apps.nomi.build',
				shownUrl: 'warungkopi.apps.nomi.build',
				liveNumber: 2,
				nextNumber: 3,
				unpublishedChanges: 4,
				publishStateKind: 'ready',
				confirmPublishOpen: true,
				onConfirmPublish,
			},
		});
		expect(document.body.textContent).toContain('Publish 4 changes?');
		expect(document.body.textContent).not.toContain('1 verified update');
		await userEvent.click(page.getByRole('button', { name: 'Publish deploy #3' }));
		expect(onConfirmPublish).toHaveBeenCalledTimes(1);
		pubHost.remove();

		const shareHost = inRoot(720, 'light');
		await render(PublishShareExportDialogs, {
			target: shareHost,
			props: {
				projectId: 'proj-kopi',
				projectName: 'warung-kopi',
				liveUrl: 'https://warungkopi.apps.nomi.build',
				shownUrl: 'warungkopi.apps.nomi.build',
				nextNumber: 3,
				unpublishedChanges: 0,
				shareOpen: true,
				sharePreview: { title: 'Warung Kopi', description: 'Menu kopi harian' },
				showcased: false,
				canEditShowcase: true,
				onToggleShowcase,
			},
		});
		const waLink = document.querySelector('a[href^="https://wa.me/?text="]');
		expect(waLink).not.toBeNull();
		await userEvent.click(page.getByRole('radio', { name: 'Public' }));
		expect(onToggleShowcase).toHaveBeenCalledWith(true);
		shareHost.remove();

		const expHost = inRoot(720, 'dark');
		await render(PublishShareExportDialogs, {
			target: expHost,
			props: {
				projectId: 'proj-kopi',
				projectName: 'warung-kopi',
				nextNumber: 3,
				unpublishedChanges: 0,
				exportOpen: true,
				exportSummary: SAMPLE_EXPORT,
			},
		});
		expect(document.body.textContent).toContain('1 file · 2 KB');
		expHost.remove();

		const ghHost = inRoot(720, 'dark');
		await render(PublishShareExportDialogs, {
			target: ghHost,
			props: {
				projectId: 'proj-kopi',
				projectName: 'warung-kopi',
				nextNumber: 3,
				unpublishedChanges: 0,
				githubPushOpen: true,
				repo: 'not a repo',
				onPushGithub,
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Push' }));
		expect(document.body.textContent).toContain('Name the repository as owner/name.');
		expect(onPushGithub).not.toHaveBeenCalled();
		ghHost.remove();

		const onStopPublish = vi.fn();
		const progHost = inRoot(720, 'dark');
		await render(PublishShareExportDialogs, {
			target: progHost,
			props: {
				projectId: 'proj-kopi',
				projectName: 'warung-kopi',
				nextNumber: 3,
				unpublishedChanges: 2,
				confirmPublishOpen: true,
				publishing: true,
				publishProgress: { step: 'Preparing bundle', elapsed: '00:14', progress: 0.45 },
				onStopPublish,
			},
		});
		await userEvent.click(page.getByRole('button', { name: 'Stop publish' }));
		expect(onStopPublish).toHaveBeenCalledTimes(1);
	});

	it('renders Share dialog as mobile bottom-sheet with unclipped WhatsApp/Telegram above sticky footer and stacked toggle at <=360px', async () => {
		for (const [vpW, vpH, theme] of [
			[390, 844, 'dark'],
			[320, 568, 'light'],
		] as const) {
			await page.viewport(vpW, vpH);
			const shareHost = inRoot(vpW, theme);
			await render(PublishShareExportDialogs, {
				target: shareHost,
				props: {
					projectId: 'proj-kopi',
					projectName: 'warung-kopi',
					liveUrl: 'https://warungkopi.apps.nomi.build',
					shownUrl: 'warungkopi.apps.nomi.build',
					nextNumber: 3,
					unpublishedChanges: 0,
					shareOpen: true,
					sharePreview: { title: 'Warung Kopi', description: 'Menu kopi harian' },
					showcased: false,
					canEditShowcase: true,
					onToggleShowcase: vi.fn(),
					onInvitePeople: vi.fn(),
					onEditSeo: vi.fn(),
					onCloseShare: vi.fn(),
				},
			});

			const panel = document.querySelector('.nv-dlg-panel') as HTMLElement;
			const body = panel.querySelector('.nv-dlg-body') as HTMLElement;
			const foot = panel.querySelector('.nv-dlg-foot') as HTMLElement;
			const panelStyle = getComputedStyle(panel);
			expect(panelStyle.borderTopLeftRadius).toBe('20px');
			expect(panelStyle.borderTopRightRadius).toBe('20px');

			body.scrollTop = body.scrollHeight;
			const footRect = foot.getBoundingClientRect();
			const waLink = panel.querySelector('a[href^="https://wa.me/?text="]') as HTMLElement;
			const tgLink = panel.querySelector('a[href^="https://t.me/share/url"]') as HTMLElement;
			for (const link of [waLink, tgLink]) {
				const lr = link.getBoundingClientRect();
				expect(lr.height).toBeGreaterThanOrEqual(38);
				expect(lr.bottom).toBeLessThanOrEqual(footRect.top + 1);
				expect(lr.right).toBeLessThanOrEqual(panel.getBoundingClientRect().right + 1);
			}

			if (vpW <= 360) {
				const visRow = panel.querySelector('.pse-vis-row') as HTMLElement;
				const visCopy = visRow.querySelector('.pse-vis-copy') as HTMLElement;
				const seg = visRow.querySelector('[role="radiogroup"]') as HTMLElement;
				expect(seg.getBoundingClientRect().top).toBeGreaterThanOrEqual(visCopy.getBoundingClientRect().bottom - 1);
				expect(seg.getBoundingClientRect().width).toBeGreaterThanOrEqual(visRow.getBoundingClientRect().width - 2);
			}

			shareHost.remove();
		}
	});

	it('fits all four SEND TO links unclipped above a bordered Done footer at 390x844 and 320x844 with compact preview, inline invite icon, and non-@ X icon', async () => {
		for (const [vpW, vpH, theme] of [
			[390, 844, 'dark'],
			[320, 844, 'light'],
		] as const) {
			await page.viewport(vpW, vpH);
			const shareHost = inRoot(vpW, theme);
			await render(PublishShareExportDialogs, {
				target: shareHost,
				props: {
					projectId: 'proj-kopi',
					projectName: 'warung-kopi',
					liveUrl: 'https://warungkopi.apps.nomi.build',
					shownUrl: 'warungkopi.apps.nomi.build',
					nextNumber: 3,
					unpublishedChanges: 0,
					shareOpen: true,
					sharePreview: { title: 'Warung Kopi', description: 'Menu kopi harian' },
					showcased: false,
					canEditShowcase: true,
					onToggleShowcase: vi.fn(),
					onInvitePeople: vi.fn(),
					onEditSeo: vi.fn(),
					onCloseShare: vi.fn(),
				},
			});

			const panel = document.querySelector('.nv-dlg-panel') as HTMLElement;
			const body = panel.querySelector('.nv-dlg-body') as HTMLElement;
			const foot = panel.querySelector('.nv-dlg-foot') as HTMLElement;
			body.scrollTop = 0;

			expect(panel.scrollWidth).toBeLessThanOrEqual(panel.clientWidth + 1);
			expect(body.scrollHeight).toBeLessThanOrEqual(body.clientHeight + 1);

			const panelRect = panel.getBoundingClientRect();
			const bodyRect = body.getBoundingClientRect();
			const footRect = foot.getBoundingClientRect();
			const footStyle = getComputedStyle(foot);
			expect(footStyle.borderTopWidth).toBe('1px');
			expect(footStyle.borderTopStyle).toBe('solid');
			expect(footStyle.borderTopColor).not.toBe('rgba(0, 0, 0, 0)');
			expect(parseFloat(getComputedStyle(foot, '::before').bottom)).toBeGreaterThanOrEqual(foot.clientHeight + 1 - 0.5);

			const waLink = panel.querySelector('a[href^="https://wa.me/?text="]') as HTMLElement;
			const tgLink = panel.querySelector('a[href^="https://t.me/share/url"]') as HTMLElement;
			const xLink = panel.querySelector('a[href^="https://x.com/intent/post"]') as HTMLElement;
			const mailLink = panel.querySelector('a[href^="mailto:?body="]') as HTMLElement;
			for (const link of [waLink, tgLink, xLink, mailLink]) {
				const lr = link.getBoundingClientRect();
				expect(lr.height).toBeGreaterThanOrEqual(44);
				expect(lr.top).toBeGreaterThanOrEqual(bodyRect.top - 1);
				expect(lr.bottom).toBeLessThanOrEqual(Math.min(bodyRect.bottom, footRect.top) + 1);
				expect(lr.right).toBeLessThanOrEqual(panelRect.right + 1);
			}

			expect(xLink.querySelector('.lucide-user-round')).toBeNull();
			expect(xLink.querySelector('.lucide-square-arrow-up, .lucide-square-arrow-out-up-right')).not.toBeNull();

			const ogCard = panel.querySelector('.pse-og-card') as HTMLElement;
			const ogMain = ogCard.querySelector('.pse-og-main') as HTMLElement;
			expect(ogMain).not.toBeNull();
			const ogThumb = ogCard.querySelector('.pse-og-thumb, .pse-og-empty') as HTMLElement;
			expect(ogThumb.getBoundingClientRect().width).toBeCloseTo(44, 0);
			expect(ogThumb.getBoundingClientRect().height).toBeCloseTo(44, 0);
			const editBtn = page.getByRole('button', { name: 'Edit preview' }).element() as HTMLElement;
			const ogCardRect = ogCard.getBoundingClientRect();
			const ogMainRect = ogMain.getBoundingClientRect();
			const editRect = editBtn.getBoundingClientRect();
			expect(editRect.top).toBeGreaterThanOrEqual(ogMainRect.bottom - 1);
			expect(editRect.width).toBeGreaterThanOrEqual(ogCardRect.width - 4);

			const inviteCard = panel.querySelector('.pse-invite-card') as HTMLElement;
			const inviteIcon = inviteCard.querySelector('.pse-invite-icon') as HTMLElement;
			const inviteTitle = inviteCard.querySelector('.pse-row-title') as HTMLElement;
			const iconRect = inviteIcon.getBoundingClientRect();
			const titleRect = inviteTitle.getBoundingClientRect();
			const iconCenterY = iconRect.top + iconRect.height / 2;
			const titleCenterY = titleRect.top + titleRect.height / 2;
			expect(Math.abs(iconCenterY - titleCenterY)).toBeLessThanOrEqual(4);
			expect(titleRect.left).toBeGreaterThanOrEqual(iconRect.right - 1);

			shareHost.remove();
		}
	});

	it('meets mobile 390px and 320px zero-overflow, >=44px button height, and >=16px input rules across all panels', async () => {
		await page.viewport(390, 844);
		for (const [width, theme] of [
			[390, 'dark'],
			[320, 'light'],
		] as const) {
			const h1 = inRoot(width, theme);
			await render(DeploymentsPanel, {
				target: h1,
				props: {
					available: true,
					liveUrl: 'https://warungkopi.apps.nomi.build',
					shownUrl: 'warungkopi.apps.nomi.build',
					rows: DEPLOY_ROWS,
					nextNumber: 4,
					role: 'admin',
					running: { id: 'pub-4', version: 4, elapsed: '00:12' },
					onStopPublish: vi.fn(),
					onRollback: vi.fn(),
				},
			});
			expect(h1.scrollWidth).toBeLessThanOrEqual(h1.clientWidth);
			expect((await page.getByRole('button', { name: 'Stop publish' }).element()).getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			h1.remove();

			const h2 = inRoot(width, theme);
			await render(SecretsPanel, {
				target: h2,
				props: { secrets: SAMPLE_SECRETS, envName: 'API_KEY', envValue: 'secret' },
			});
			expect(h2.scrollWidth).toBeLessThanOrEqual(h2.clientWidth);
			const inputEl = h2.querySelector('input') as HTMLInputElement;
			expect(parseFloat(getComputedStyle(inputEl).fontSize)).toBeGreaterThanOrEqual(16);
			expect((await page.getByRole('button', { name: 'Add variable' }).element()).getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			h2.remove();

			const h3 = inRoot(width, theme);
			await render(DomainSeoPanel, {
				target: h3,
				props: {
					mode: 'domain',
					address: SAMPLE_ADDRESS,
					ownDomains: SAMPLE_OWN_DOMAINS,
					liveUrl: SAMPLE_ADDRESS.url,
				},
			});
			expect(h3.scrollWidth).toBeLessThanOrEqual(h3.clientWidth);
			expect((await page.getByRole('button', { name: 'Check now' }).element()).getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			const extLink = h3.querySelector('a[aria-label="Open in a new tab"]') as HTMLElement;
			expect(extLink.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(extLink.getBoundingClientRect().width).toBeGreaterThanOrEqual(44);
			h3.remove();

			const h3Seo = inRoot(width, theme);
			await render(DomainSeoPanel, {
				target: h3Seo,
				props: {
					mode: 'seo',
					seoTitle: 'Warung Kopi Kita',
					previewHost: 'warungkopi.apps.nomi.build',
					canEditSeo: true,
				},
			});
			expect(h3Seo.scrollWidth).toBeLessThanOrEqual(h3Seo.clientWidth);
			const cardRadio = page.getByRole('radio', { name: 'Large banner' });
			expect((await cardRadio.element()).getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			h3Seo.remove();

			const h4 = inRoot(width, theme);
			await render(MonitorUsagePanel, {
				target: h4,
				props: { mode: 'usage', usage: SAMPLE_USAGE },
			});
			expect(h4.scrollWidth).toBeLessThanOrEqual(h4.clientWidth);
			const modelScroll = h4.querySelector('[aria-label="By model"] [data-nv-scroll]') as HTMLElement;
			expect(modelScroll.scrollWidth).toBeLessThanOrEqual(modelScroll.clientWidth);
			h4.remove();
		}
	});
});
