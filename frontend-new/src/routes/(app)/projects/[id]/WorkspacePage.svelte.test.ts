import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { tick } from 'svelte';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import type { ChatHandlers } from '$lib/chat/events';
import inside from '$lib/canvas/app/inside.js?raw';
import '$lib/ui/tokens.css';

const chatFeeds = vi.hoisted(() => [] as ChatHandlers[]);
const invalidated = vi.hoisted(() => [] as unknown[]);
const projectFeeds = vi.hoisted(() => new Set<(event: string) => void>());
const stepFeeds = vi.hoisted(() => new Set<(publish: string, step: string) => void>());

const mockLiveState = vi.hoisted(() => ({
	people: [] as { user_id: string; name: string; view: 'preview' | 'design' | 'code' | 'terminal'; path: string | null }[],
	pointers: {} as Record<string, { name: string; x: number; y: number; view: string; at: number }>,
	focuses: {} as Record<string, { view: 'preview' | 'design' | 'code' | 'terminal'; name: string; at: number; path?: string; line?: number; device?: 'desktop' | 'phone'; rx?: number; ry?: number }>,
}));

vi.mock('$lib/chat/events', () => ({
	connectChat: ({ handlers }: { handlers: ChatHandlers }) => {
		chatFeeds.push(handlers);
		return () => {};
	},
}));

vi.mock('$app/navigation', async (original) => ({
	...(await original<typeof import('$app/navigation')>()),
	invalidate: async (dependency: unknown) => {
		invalidated.push(dependency);
	},
}));

vi.mock('$lib/projects/live.svelte', () => {
	class ProjectLive {
		people: typeof mockLiveState.people;
		me: string | null = 'u1';
		pointers: typeof mockLiveState.pointers;
		focuses: typeof mockLiveState.focuses;

		constructor() {
			this.people = [...mockLiveState.people];
			this.pointers = { ...mockLiveState.pointers };
			this.focuses = { ...mockLiveState.focuses };
		}

		start() {}
		stop() {}
		moveTo() {}
		point() {}
		sendFocus() {}
		requestFollowSync() {}
		onDeployChange(listener: (event: string) => void) {
			projectFeeds.add(listener);
			return () => projectFeeds.delete(listener);
		}
		onPublishStep(listener: (publish: string, step: string) => void) {
			stepFeeds.add(listener);
			return () => stepFeeds.delete(listener);
		}
		onSandboxChange() {
			return () => {};
		}
		onFollowSyncRequest() {
			return () => {};
		}
		onPreviewReady() {
			return () => {};
		}
	}
	return { ProjectLive };
});

import { toasts } from '$lib/toasts';
import { initViewport } from '$lib/viewport';
import { helpDraft } from '$lib/settings/helpDraft.svelte';
import WorkspacePage from './WorkspacePage.svelte';
import type { PageData } from './$types';

type WorkspaceData = Exclude<PageData, { kind: 'presentation' } | { kind: 'video' }>;

function makeData(overrides?: {
	phone?: boolean;
	theme?: 'dark' | 'light' | 'system';
	name?: string;
	liveUrl?: string | null;
	preview?: string | null;
	available?: boolean;
	role?: 'admin' | 'member' | 'viewer';
	publishes?: Record<string, unknown>[];
	unpublishedChanges?: number | null;
	files?: { path: string; size: number }[];
	database?: boolean;
	sandbox?: boolean;
	hasDesign?: boolean;
}): WorkspaceData {
	const name = overrides?.name ?? 'warung-kopi-menu';
	const liveUrl = overrides && 'liveUrl' in overrides ? overrides.liveUrl : null;
	const available = overrides?.available ?? true;
	const role = overrides?.role ?? 'admin';
	const files =
		overrides?.files ?? [
			{ path: 'index.html', size: 120 },
			{ path: 'menu/items.json', size: 42 },
		];
	const publishes = overrides?.publishes ?? [];
	const preview =
		overrides && 'preview' in overrides
			? overrides.preview
			: 'about:blank';

	return {
		v4: true,
		title: name,
		phone: overrides?.phone ?? false,
		theme: overrides?.theme ?? 'dark',
		now: '2026-12-18T10:00:00Z',
		timeZone: 'Asia/Jakarta',
		deviceId: 'dev-1',
		unread: 0,
		chats: 1,
		recents: [],
		workspaces: [],
		projectsWorkspace: null,
		person: { id: 'u1', name: 'Mario Prasetyo', email: 'mario@kopi.id', avatar: null },
		usage: null,
		crew: {
			summary: { total: 2, active: 0 },
			rows: [
				{ id: 'koda', name: 'Koda', role: 'Builder', state: 'idle' },
				{ id: 'nomi', name: 'Nomi', role: 'Lead', state: 'idle' },
			],
		},
		releaseNotes: [],
		legal: null,
		restored: false,
		chat: {
			id: 's1',
			title: name,
			meta: 'Project chat',
			pinned: false,
			inProjectId: 'p1',
			chatType: null,
			parentSessionId: null,
			parentTitle: null,
			externalRefId: null,
			subSessionCount: 0,
		},
		subSessions: [],
		messages: [],
		hasOlder: false,
		projects: [],
		thinking: 'medium',
		models: { groups: [], current: null },
		model: null,
		agentStatus: null,
		genUiEnabled: false,
		fromSupport: false,
		preview,
		project: {
			id: 'p1',
			name,
			description: 'Kasir dan menu harian Warung Kopi Bu Siti',
			kind: 'app',
			session_id: 's1',
			org_id: 'org-1',
			org_name: 'Kopi Kita',
			status: 'ready',
			stack: 'static',
			version: 2,
			files,
			seo: null,
		},
		live: liveUrl ? { url: liveUrl, deploys: 1 } : null,
		domain: null,
		deploy: {
			available,
			role,
			url: liveUrl,
			unpublished_changes: overrides && 'unpublishedChanges' in overrides ? overrides.unpublishedChanges : 2,
			backend_setup: null,
			publishes,
		},
		address: {
			hostname: liveUrl ? 'warung-kopi.apps.nomi.build' : null,
			subdomain: liveUrl ? 'warung-kopi' : null,
			base_domain: 'apps.nomi.build',
			url: liveUrl,
			pending_hostname: null,
			can_edit: role === 'admin',
		},
		people: {
			me: 'u1',
			my_role: role,
			access: 'org',
			people: [
				{ user_id: 'u1', name: 'Mario Prasetyo', email: 'mario@kopi.id', avatar_url: null, project_role: 'admin', is_owner: true },
				{ user_id: 'u2', name: 'Sari Wulandari', email: 'sari@kopi.id', avatar_url: null, project_role: 'member', is_owner: false },
			],
		},
		secrets: {
			can_edit: role === 'admin',
			secrets: [{ name: 'QRIS_KEY', updated_at: '2026-12-18T09:00:00Z', updated_by_name: 'Mario Prasetyo' }],
		},
		showcase: {
			showcase: false,
			can_edit: role === 'admin',
		},
		sandbox: overrides?.sandbox ?? false,
		deviceRun: false,
		database: overrides?.database ?? true,
		ownDomains: [],
		design: overrides?.hasDesign
			? {
					directions: {
						directions: [
							{ id: 'd1', name: 'Warm Paper', description: 'Clean editorial menu', tokens: { bg: '#fff', fg: '#111', accent: '#10b981' } },
						],
					},
					previews: [
						{
							version: 1,
							kind: 'web',
							direction_id: 'd1',
							title: 'Warm Paper',
							pages: [{ path: 'index.html', title: 'Home' }],
							elements: [],
							preview_token: 'ab'.repeat(32),
							published_url: null,
							created_at: '2026-12-18T09:00:00Z',
						},
					],
					feedback: [],
					approval: null,
				}
			: { directions: null, previews: [], feedback: [], approval: null },
	} as unknown as WorkspaceData;
}

function mountTarget(): HTMLElement {
	document.body.innerHTML = '';
	document.body.style.margin = '0';
	document.body.style.padding = '0';
	const host = document.createElement('div');
	host.style.width = '100vw';
	host.style.height = '100dvh';
	document.body.append(host);
	return host;
}

let fetchSpy: ReturnType<typeof vi.spyOn>;

function setupFetch(overrides?: {
	queue?: unknown[];
	requests?: unknown[];
	issues?: { columns: unknown[] };
	fileText?: string;
	idle?: boolean;
	branding?: Record<string, unknown>;
	seoAudit?: Record<string, unknown>;
	media?: Record<string, unknown>;
	skills?: unknown[];
	down?: boolean;
}) {
	fetchSpy = vi.spyOn(globalThis, 'fetch').mockImplementation(async (input, init) => {
		const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
		if (overrides?.idle && url.endsWith('/agent-status')) return new Response('null', { status: 200 });
		if (overrides?.idle && url.endsWith('/messages') && init?.method === 'POST') {
			const message = { id: 'm3', sender: 'user', content: JSON.parse(String(init.body)).text, content_blocks: null, created_at: '2026-12-18T10:00:00Z', my_feedback: null, agent_display_name: null, memory_count: 0 };
			return new Response(JSON.stringify({ message, reply: null, stopped: false }), { status: 200 });
		}
		if (overrides?.down) return new Response('', { status: 503 });
		if (url.endsWith('/branding') && overrides?.branding) {
			return new Response(JSON.stringify(overrides.branding), { status: 200 });
		}
		if (url.endsWith('/seo/audit') && overrides?.seoAudit) {
			return new Response(JSON.stringify(overrides.seoAudit), { status: 200 });
		}
		if (url.includes('/media') && overrides?.media) {
			return new Response(JSON.stringify(overrides.media), { status: 200 });
		}
		if (url.includes('/queue')) {
			return new Response(JSON.stringify({ asks: overrides?.queue ?? [] }), { status: 200 });
		}
		if (url.includes('/requests')) {
			return new Response(JSON.stringify({ requests: overrides?.requests ?? [] }), { status: 200 });
		}
		if (url.includes('/deploy') && init?.method === 'DELETE') {
			return new Response(JSON.stringify({ ok: true }), { status: 200 });
		}
		if (url.endsWith('/deploy/check')) {
			return new Response(JSON.stringify({ ready: true, items: [], data: { first_publish: false, tables: [] } }), { status: 200 });
		}
		if (url.includes('/deploy')) {
			return new Response(
				JSON.stringify({ available: true, role: 'admin', url: null, unpublished_changes: 2, backend_setup: null, publishes: [] }),
				{ status: 200 },
			);
		}
		if (url.includes('/file')) {
			return new Response(
				JSON.stringify({
					binary: false,
					content: overrides?.fileText ?? '<h1>Warung Kopi Bu Siti</h1>\n<p>Kopi susu gula aren</p>\n<p>Es kopi</p>',
				}),
				{ status: 200 },
			);
		}
		if (url.includes('/issues')) {
			return new Response(
				JSON.stringify(
					overrides?.issues ?? {
						columns: [
							{ id: 'ready', fixed: 'ready', name: 'Ready', issues: [] },
							{ id: 'done', fixed: 'done', name: 'Done', issues: [] },
						],
					},
				),
				{ status: 200 },
			);
		}
		if (url.includes('/database/relay')) {
			return new Response(JSON.stringify({ backend: 'postgres' }), { status: 200 });
		}
		if (url.includes('/database')) {
			return new Response(JSON.stringify({ tables: [], table: null, rows: null }), { status: 200 });
		}
		if (url.includes('/export/summary')) {
			return new Response(JSON.stringify({ files: 2, bytes: 2048, database: 'none', env: ['QRIS_KEY'] }), { status: 200 });
		}
		if (url.includes('/skills')) {
			return new Response(JSON.stringify({ skills: overrides?.skills ?? [] }), { status: 200 });
		}
		if (url.includes('/personalize')) {
			return new Response(
				JSON.stringify({
					personal: { content: '', updated_at: null },
					organization: { content: '', updated_at: null },
					app: { content: '', updated_at: null },
					max_chars: 10000,
					can_edit_personalize: true,
					plan_slug: 'pro',
					plan_name: 'Pro',
				}),
				{ status: 200 },
			);
		}
		if (url.includes('/transfer')) {
			return new Response(JSON.stringify([]), { status: 200 });
		}
		return new Response(JSON.stringify({ ok: true }), { status: 200 });
	});
}

beforeEach(() => {
	mockLiveState.people = [];
	mockLiveState.pointers = {};
	mockLiveState.focuses = {};
	toasts.clear();
});

afterEach(() => {
	fetchSpy?.mockRestore();
	toasts.clear();
	vi.restoreAllMocks();
});

describe('WorkspacePage (unified v4 Desktop, Tablet, Mobile)', () => {
	it('renders desktop 1280x800 v4 split workspace in dark & light with tools, CodeBrowser, DesignStudio, BuildConsole, PresenceStrip, and Publish Stop', async () => {
		await page.viewport(1280, 800);
		mockLiveState.people = [
			{ user_id: 'u2', name: 'Sari Wulandari', view: 'code', path: 'index.html' },
		];
		mockLiveState.pointers = {
			u2: { name: 'Sari Wulandari', x: 0.42, y: 0.35, view: 'preview', at: Date.now() },
		};
		setupFetch({
			queue: [
				{ id: 'q1', text: 'Rename the shop', who: 'Mario Prasetyo', mine: true, state: 'running', created_at: '2026-12-18T10:00:00Z' },
				{ id: 'q2', text: 'Make Pre-order green', who: 'Mario Prasetyo', mine: true, state: 'next', created_at: '2026-12-18T10:00:05Z' },
				{ id: 'q3', text: 'Add nasi uduk section', who: 'Sari Wulandari', mine: false, state: 'queued', created_at: '2026-12-18T10:00:10Z' },
			],
			requests: [
				{
					id: 'req-1',
					environment: 'production',
					note: 'Updated menu prices',
					status: 'pending',
					requested_by: 'u2',
					requested_by_name: 'Sari Wulandari',
					decided_by_name: null,
					decided_at: null,
					publish_id: null,
					created_at: '2026-12-18T10:00:00Z',
				},
			],
		});

		const runningData = makeData({
			theme: 'dark',
			liveUrl: 'https://warung-kopi.apps.nomi.build',
			hasDesign: true,
			publishes: [
				{
					id: 'pub-2',
					version: 2,
					environment: 'production',
					status: 'running',
					is_live: false,
					can_roll_back: false,
					rollback_of_version: null,
					created_at: '2026-12-18T09:59:30Z',
					finished_at: null,
					created_by: 'Mario Prasetyo',
					started_by_agent: null,
					error: null,
					failure: null,
				},
			],
		});

		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: { data: runningData },
		});

		const root = container.querySelector('[data-nv-root]');
		expect(root).not.toBeNull();
		expect(root?.getAttribute('data-theme')).toBe('dark');

		await expect.element(page.getByRole('link', { name: 'Back to projects' })).toHaveAttribute('href', '/projects');
		await expect.element(page.getByRole('banner').getByText('warung-kopi-menu', { exact: true })).toBeVisible();
		await expect.element(page.getByRole('separator', { name: 'Resize chat' })).toBeVisible();
		await expect.element(page.getByRole('region', { name: 'Chat' })).toBeVisible();

		const consoleBar = () => container.querySelector('.ws-console-dock .bc-bar') as HTMLButtonElement | null;
		const consoleTool = page.getByRole('navigation', { name: 'Project tools' }).getByRole('button', { name: /^Console/ });
		expect(consoleBar()?.getAttribute('aria-expanded')).toBe('false');
		await userEvent.click(consoleBar()!);
		expect(consoleBar()?.getAttribute('aria-expanded')).toBe('true');
		await page.getByRole('radio', { name: 'Code' }).click();
		await tick();
		expect(consoleBar()?.getAttribute('aria-expanded')).toBe('true');
		await page.getByRole('radio', { name: 'Preview' }).click();
		await tick();
		expect(consoleBar()?.getAttribute('aria-expanded')).toBe('true');
		await consoleTool.click();
		await expect.element(page.getByRole('radio', { name: 'Preview' })).toHaveAttribute('aria-checked', 'true');
		expect(consoleBar()?.getAttribute('aria-expanded')).toBe('false');

		const presenceBtn = page.getByRole('button', { name: 'People here: Sari Wulandari' });
		await expect.element(presenceBtn).toBeVisible();
		await presenceBtn.click();
		await expect.element(page.getByText('In this project · 2')).toBeVisible();
		await expect.element(page.getByText('Mario Prasetyo (you)')).toBeVisible();
		await page.getByRole('button', { name: 'Follow' }).click();
		await expect.element(page.getByText('Following Sari Wulandari · Code · index.html')).toBeVisible();
		await expect.element(page.getByRole('radio', { name: 'Code' })).toHaveAttribute('aria-checked', 'true');
		await page.getByRole('button', { name: 'Stop following' }).click();

		await page.getByRole('radio', { name: 'Preview' }).click();
		await expect.element(page.getByRole('radio', { name: 'Preview' })).toHaveAttribute('aria-checked', 'true');
		expect(container.querySelector('[data-peer-cursor]')).not.toBeNull();

		await page.getByRole('radio', { name: 'Code' }).click();
		await expect.element(page.getByRole('treeitem', { name: /index\.html/ })).toBeVisible();

		await page.getByRole('radio', { name: 'Design' }).click();
		await expect.element(page.getByRole('radio', { name: 'Design' })).toHaveAttribute('aria-checked', 'true');

		const chat = page.getByRole('region', { name: 'Chat' });
		await expect.element(chat.getByRole('region', { name: '3 asks in line' })).toBeVisible();
		await expect.element(chat.getByRole('button', { name: /Do Sari.s first/ })).toBeVisible();
		await expect.element(chat.getByRole('button', { name: 'Review in preview', exact: true })).toBeVisible();
		await expect.element(chat.getByRole('button', { name: 'Decline Sari Wulandari’s request' })).toBeVisible();

		const tools = page.getByRole('navigation', { name: 'Project tools' });
		const spine = container.querySelector('aside[aria-label="Primary navigation"]');
		expect(spine).not.toBeNull();
		expect(Math.round(spine!.getBoundingClientRect().width)).toBe(54);
		expect(Math.round(tools.element().getBoundingClientRect().width)).toBe(256);
		await expect.element(tools.getByRole('tab', { name: 'Crew' })).toBeVisible();
		await expect.element(tools.getByRole('tab', { name: 'App' })).toHaveAttribute('aria-selected', 'true');
		await expect.element(tools.getByRole('link', { name: /Create new app/ })).toBeVisible();
		await expect.element(tools.getByText('Build', { exact: true })).toBeVisible();
		await expect.element(tools.getByText('Data & Ops', { exact: true })).toBeVisible();
		await expect.element(tools.getByText('Publish & Ownership', { exact: true })).toBeVisible();
		await expect.element(tools.getByRole('button', { name: /Export full repo/ })).toBeVisible();

		for (const toolName of ['Deployments', 'Database', 'Issues', 'Domain', 'Settings']) {
			await tools.getByRole('button', { name: toolName }).click();
			await expect.element(tools.getByRole('button', { name: toolName })).toHaveAttribute('aria-pressed', 'true');
			expect(container.querySelector('.ws-drawer-scrim')).toBeNull();
			expect(container.querySelector('.ws-drawer')).toBeNull();
			await userEvent.keyboard('{Escape}');
			await expect.element(tools.getByRole('button', { name: toolName })).toHaveAttribute('aria-pressed', 'false');
		}

		const resizeHandle = page.getByRole('separator', { name: 'Resize chat' }).element() as HTMLElement;
		const beforeWidth = Number(resizeHandle.getAttribute('aria-valuenow'));
		resizeHandle.focus();
		await userEvent.keyboard('{ArrowRight}');
		expect(Number(resizeHandle.getAttribute('aria-valuenow'))).toBeGreaterThan(beforeWidth);
		await userEvent.keyboard('{ArrowLeft}');
		expect(Number(resizeHandle.getAttribute('aria-valuenow'))).toBe(beforeWidth);

		await page.getByRole('banner').getByRole('button', { name: /Publishing/ }).click();
		const stopBtn = page.getByRole('button', { name: 'Stop', exact: true });
		await expect.element(stopBtn).toBeVisible();
		await stopBtn.click();
		expect(fetchSpy).toHaveBeenCalledWith(
			'/projects/p1/deploy?publishId=pub-2',
			expect.objectContaining({ method: 'DELETE' }),
		);

		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
	});

	it('adapts cleanly on tablet 820x1180 in light mode with zero overflow and accessible tools', async () => {
		await page.viewport(820, 1180);
		setupFetch();
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'light', liveUrl: 'https://warung-kopi.apps.nomi.build' }) },
		});

		expect(container.querySelector('[data-nv-root]')?.getAttribute('data-theme')).toBe('light');
		await expect.element(page.getByRole('link', { name: 'Back to projects' })).toBeVisible();
		expect(container.querySelector('nav[aria-label="Project tools"]')).toBeNull();
		await expect.element(page.getByRole('region', { name: 'Chat' })).toBeVisible();

		const toolsTrigger = page.getByRole('button', { name: 'Workspace tools' });
		await expect.element(toolsTrigger).toBeVisible();
		await toolsTrigger.click();
		const tabletTools = page.getByRole('navigation', { name: 'Project tools' });
		await expect.element(tabletTools).toBeVisible();
		await expect.poll(() => Math.round(tabletTools.element().getBoundingClientRect().left)).toBe(54);
		const scrim = container.querySelector('.as-scrim') as HTMLElement | null;
		expect(scrim).not.toBeNull();
		scrim!.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
		await expect.poll(() => container.querySelector('nav[aria-label="Project tools"]')).toBeNull();

		await toolsTrigger.click();
		await page.getByRole('navigation', { name: 'Project tools' }).getByRole('button', { name: 'Settings' }).click();
		expect(container.querySelector('.ws-drawer-scrim')).toBeNull();
		await expect.element(page.getByRole('button', { name: 'Close' })).toBeVisible();
		await page.getByRole('button', { name: 'Close' }).click();

		const headerEl = page.getByRole('banner').element();
		const headerRight = headerEl.getBoundingClientRect().right;
		for (const btn of headerEl.querySelectorAll('button')) {
			const rect = btn.getBoundingClientRect();
			if (rect.width > 0) expect(rect.right).toBeLessThanOrEqual(headerRight + 1);
		}

		const paneSwitch = page.getByRole('radiogroup', { name: 'Workspace pane' });
		await paneSwitch.getByRole('radio', { name: 'Stage' }).click();
		await expect.element(page.getByRole('radio', { name: 'Code' })).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
	});

	it('supports member Ask to publish, Asked to publish, and Take it back with single topbar button', async () => {
		await page.viewport(1280, 800);
		setupFetch({
			requests: [
				{
					id: 'req-self',
					requested_by: 'u1',
					requested_by_name: 'Mario Prasetyo',
					environment: 'production',
					note: 'Ready to go live',
					status: 'pending',
					created_at: '2026-12-18T10:00:00Z',
					decided_by_name: null,
					decided_at: null,
					publish_id: null,
				},
			],
		});
		const memberData = makeData({
			role: 'member',
			available: false,
			liveUrl: null,
			publishes: [],
		});
		await render(WorkspacePage, {
			target: mountTarget(),
			props: { data: memberData },
		});

		const askedBtn = page.getByRole('button', { name: 'Asked to publish' });
		await expect.element(askedBtn).toBeVisible();
		expect(document.querySelectorAll('button').length).toBeGreaterThan(0);
		await askedBtn.click();
		await expect.element(page.getByRole('button', { name: 'Take it back' })).toBeVisible();
	});

	it('shows mobile failed-publish log/fix actions and presence follow banner', async () => {
		await page.viewport(390, 844);
		mockLiveState.people = [
			{ user_id: 'u2', name: 'Sari Wulandari', view: 'preview', path: null },
		];
		setupFetch();
		const failedData = makeData({
			phone: true,
			theme: 'dark',
			liveUrl: 'https://warung-kopi.apps.nomi.build',
			publishes: [
				{
					id: 'pub-fail',
					version: 3,
					environment: 'production',
					status: 'failed',
					is_live: false,
					can_roll_back: false,
					rollback_of_version: null,
					summary: 'Failed build',
					error: 'Missing build entry script',
					created_at: '2026-12-18T10:05:00Z',
					finished_at: '2026-12-18T10:06:00Z',
				},
			],
		});
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: { data: failedData },
		});

		expect(container.querySelector('[data-nv-root]')?.getAttribute('data-theme')).toBe('dark');
		const presenceStrip = page.getByRole('button', { name: /Sari Wulandari/ });
		await expect.element(presenceStrip).toBeVisible();
		await presenceStrip.click();
		await page.getByRole('button', { name: 'Follow Sari Wulandari' }).click();
		await expect.element(page.getByText(/Following Sari Wulandari/)).toBeVisible();
		await page.getByRole('button', { name: 'Stop' }).click();

		await page.getByRole('radiogroup', { name: 'Chat or preview' }).getByRole('radio', { name: 'Chat' }).click();
		const alertEl = page.getByRole('alert');
		await expect.element(alertEl.getByRole('button', { name: 'View log' })).toBeVisible();
		await alertEl.getByRole('button', { name: 'Fix it' }).click();
		await expect.element(page.getByLabelText(/Publish log/)).toBeVisible();
		expect(container.querySelector('.cv-v4-quote-snip')?.textContent).toContain('Missing build entry script');
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(390);
	});

	it('keeps the phone header’s status on one line at 320', async () => {
		await page.viewport(320, 568);
		setupFetch();
		const publish = (version: number, status: string, is_live: boolean) => ({ id: `pub-${version}`, version, environment: 'production', status, is_live, can_roll_back: false, rollback_of_version: null, created_at: '2026-12-18T09:00:00Z', finished_at: '2026-12-18T09:01:00Z', error: null, failure: null });
		const { container } = await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ phone: true, liveUrl: 'https://kopi.apps.nomi.build', publishes: [publish(4, 'failed', false), publish(3, 'succeeded', true)] }) } });
		await expect.element(page.getByText(/live · deploy #3/)).toBeVisible();
		expect(container.querySelector('.ws-m-status')!.getBoundingClientRect().height).toBeLessThan(24);
	});

	describe('a failed publish in the chat', () => {
		const publish = (version: number, at: string, patch: Record<string, unknown> = {}) => ({
			id: `pub-${version}`, version, environment: 'production', status: 'failed', is_live: false, can_roll_back: false, rollback_of_version: null, created_by: 'Mario', started_by_agent: null,
			error: null, failure: { step: 'cloud_run_deploy', message: `Reason ${version}`, tail: [] }, created_at: at, finished_at: at, ...patch,
		});
		const said = (id: string, sender: 'user' | 'assistant', content: string, at: string, blocks: unknown[] | null = null) => ({ id, sender, content, content_html: `<p>${content}</p>`, content_blocks: blocks, created_at: at, my_feedback: null, agent_display_name: sender === 'user' ? null : 'Nomi', memory_count: 0 });
		const note = (id: string, at: string) => said(id, 'assistant', 'Publishing to production failed while building', at, [{ kind: 'project_event', event: 'deploy', ok: false, environment: 'production', text: '' }]);
		const open = async (phone: boolean, publishes: Record<string, unknown>[], messages: unknown[], requests: unknown[] = []) => {
			await page.viewport(phone ? 390 : 1280, phone ? 844 : 800);
			setupFetch();
			const data = makeData({ phone, publishes });
			return render(WorkspacePage, { target: mountTarget(), props: { data: { ...data, messages, requests } as unknown as WorkspaceData } });
		};
		const below = (upper: Element, lower: Element) => Boolean(upper.compareDocumentPosition(lower) & Node.DOCUMENT_POSITION_FOLLOWING);

		it.each([true, false])('stays where it happened, so a newer message comes below it (phone: %s)', async (phone) => {
			const { container } = await open(phone, [publish(2, '2026-12-18T09:00:00Z')], [
				said('u1', 'user', 'Publish it', '2026-12-18T08:59:00Z'),
				note('n1', '2026-12-18T09:00:01Z'),
				said('u2', 'user', 'Make the header green', '2026-12-18T09:30:00Z'),
			]);
			if (phone) await page.getByRole('radiogroup', { name: 'Chat or preview' }).getByRole('radio', { name: 'Chat' }).click();
			const card = page.getByRole('alert');
			await expect.element(card.getByText('Build failed')).toBeVisible();
			expect(below(card.element(), container.querySelector('[data-message-id="u2"]')!)).toBe(true);
			expect(below(container.querySelector('[data-message-id="u1"]')!, card.element())).toBe(true);
			expect(container.querySelector('.ws-together')).toBeNull();
			expect(container.textContent).not.toContain('Publishing to production failed while building');
		});

		it('keeps an older failure as a record, with the actions only on the newest', async () => {
			await open(false, [publish(3, '2026-12-18T09:20:00Z'), publish(2, '2026-12-18T09:00:00Z')], [note('n1', '2026-12-18T09:00:01Z'), note('n2', '2026-12-18T09:20:01Z')]);
			await expect.element(page.getByText('Reason 2')).toBeVisible();
			await expect.element(page.getByText('Reason 3')).toBeVisible();
			expect(page.getByRole('button', { name: 'Fix it' }).elements()).toHaveLength(1);
			expect(page.getByRole('alert').elements()).toHaveLength(1);
			await expect.element(page.getByRole('alert').getByText('Reason 3')).toBeVisible();
		});
	});

	it.each([
		[390, 1, ['SW']],
		[320, 1, ['SW']],
		[390, 3, ['SW', 'BS', '+1']],
		[361, 3, ['SW', 'BS', '+1']],
		[320, 3, ['SW', 'BS', '+1']],
	])('shows teammates as initials beside Chat and Preview, not as a row of their own (%i, %i here)', async (width, count, shown) => {
		await page.viewport(width, 844);
		mockLiveState.people = [
			{ user_id: 'u2', name: 'Sari Wulandari', view: 'preview' as const, path: null },
			{ user_id: 'u3', name: 'Budi Santoso', view: 'code' as const, path: null },
			{ user_id: 'u4', name: 'Citra Lestari', view: 'preview' as const, path: null },
		].slice(0, count);
		setupFetch();
		await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ phone: true }) } });
		const here = page.getByRole('button', { name: /^People here: Sari Wulandari/ });
		await expect.element(here).toBeVisible();
		await expect.element(page.getByText(/is here|are here/)).not.toBeInTheDocument();
		expect([...here.element().children].map((bubble) => bubble.textContent?.trim())).toEqual(shown);

		const bubbles = [...here.element().children].map((bubble) => bubble.getBoundingClientRect());
		bubbles.slice(1).forEach((bubble, n) => expect(bubble.left, 'no bubble covers the initials before it').toBeGreaterThanOrEqual(bubbles[n].right));

		const box = here.element().getBoundingClientRect();
		const row = page.getByRole('radiogroup', { name: 'Chat or preview' }).element();
		const switcher = row.getBoundingClientRect();
		expect(box.top + box.height / 2).toBeCloseTo(switcher.top + switcher.height / 2, 0);
		expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(44);
		for (const tab of row.querySelectorAll('button')) expect(tab.scrollWidth, tab.textContent ?? '').toBeLessThanOrEqual(tab.clientWidth);
		for (const tab of row.querySelectorAll('button')) {
			const words = document.createRange();
			words.selectNodeContents(tab);
			expect(tab.clientWidth - words.getBoundingClientRect().width, `room around ${tab.textContent}`).toBeGreaterThanOrEqual(8);
		}
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(width);

		await here.click();
		await expect.element(page.getByRole('button', { name: 'Follow Sari Wulandari' })).toBeVisible();
	});

	it.each([390, 320])('says a turn failed in a short toast above the composer on a %ipx phone, with a way out', async (width) => {
		await page.viewport(width, 844);
		setupFetch();
		const { container } = await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ phone: true, theme: 'light' }) } });
		await expect.element(page.getByRole('radio', { name: 'Chat' })).toBeVisible();

		chatFeeds.at(-1)!.event({
			kind: 'TurnFailed',
			turn_job_id: 't1',
			error: "I couldn't reply because your AI provider account is out of credits for this request. Add credits or raise the API key's limit with your provider, then send your message again.",
		});

		const stack = container.querySelector('.nv-toast-stack')!;
		await expect.element(page.getByText('Out of credits', { exact: true })).toBeVisible();
		expect(stack.textContent).not.toContain('raise the API key');
		const dock = container.querySelector('[data-chat-dock]')!;
		await expect.poll(() => Math.round(dock.getBoundingClientRect().top - stack.getBoundingClientRect().bottom)).toBe(8);
		expect(stack.getBoundingClientRect().height).toBeLessThanOrEqual(80);
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(width);
		await expect.element(page.getByRole('button', { name: 'Choose a model' })).toBeVisible();

		await page.getByRole('button', { name: 'Dismiss' }).click();
		await expect.element(page.getByText('Out of credits', { exact: true })).not.toBeInTheDocument();
	});

	it('replaces legacy PhoneWorkspace on 390x844 and 320x568 with phone-build contracts, >=44px targets, >=16px inputs, 240px desktop preview card, and mobile Toast', async () => {
		await page.viewport(390, 844);
		setupFetch();
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					phone: true,
					theme: 'light',
					liveUrl: null,
					available: false,
					database: false,
					publishes: [],
				}),
			},
		});

		expect(container.querySelector('[data-nv-root]')?.getAttribute('data-theme')).toBe('light');
		await expect.element(page.getByRole('heading', { level: 1, name: 'warung-kopi-menu' })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Back', exact: true })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Project options' })).toBeVisible();
		expect(document.querySelectorAll('a[aria-label="Back to projects"]').length).toBe(0);
		expect(document.querySelectorAll('nav[aria-label="Project tools"]').length).toBe(0);

		const switcher = page.getByRole('radiogroup', { name: 'Chat or preview' });
		await expect.element(switcher.getByRole('radio', { name: 'Chat' })).toHaveAttribute('aria-checked', 'true');
		expect(document.querySelectorAll('textarea[aria-label="Message"]').length).toBe(1);
		const composer = document.querySelector('textarea[aria-label="Message"]') as HTMLTextAreaElement;
		expect(parseFloat(getComputedStyle(composer).fontSize)).toBeGreaterThanOrEqual(16);

		const backBtn = page.getByRole('button', { name: 'Back', exact: true }).element();
		const optsBtn = page.getByRole('button', { name: 'Project options' }).element();
		expect(backBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(optsBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

		await switcher.getByRole('radio', { name: 'Preview' }).click();
		await expect.element(page.getByRole('button', { name: 'Reload' })).toBeVisible();
		await expect.element(page.getByRole('radio', { name: 'Phone' })).toHaveAttribute('aria-checked', 'true');

		const frameEl = container.querySelector('iframe[title="warung-kopi-menu"]') as HTMLIFrameElement;
		expect(Math.round(frameEl.getBoundingClientRect().width)).toBe(390);

		await page.getByRole('radio', { name: 'Desktop' }).click();
		await expect.element(page.getByText('1440 px wide, scaled to fit · pinch to zoom')).toBeVisible();
		const scaledFrame = container.querySelector('iframe[title="warung-kopi-menu"]') as HTMLIFrameElement;
		expect(scaledFrame.getAttribute('style')).toMatch(/width: 1440px/);
		const cardEl = scaledFrame.parentElement?.parentElement as HTMLElement;
		expect(Math.round(cardEl.getBoundingClientRect().height)).toBe(240);

		await page.getByRole('button', { name: 'Preview tools' }).click();
		const askBar = page.getByRole('button', { name: 'Ask Koda for a change…' });
		expect(askBar.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		await askBar.click();
		await expect.element(switcher.getByRole('radio', { name: 'Chat' })).toHaveAttribute('aria-checked', 'true');

		await page.getByRole('button', { name: 'Project options' }).click();
		const toolsDlg = page.getByRole('dialog', { name: 'warung-kopi-menu' });
		await expect.element(toolsDlg.getByText('No Database: this site doesn’t store data.')).toBeVisible();
		await toolsDlg.getByRole('button', { name: /^Settings/ }).click();
		const settingsDlg = page.getByRole('dialog', { name: 'Settings' });
		await expect.element(settingsDlg.getByRole('button', { name: /^Transfer ownership/ })).toBeVisible();
		expect(settingsDlg.element().querySelectorAll('button').length).toBeGreaterThanOrEqual(3);
		await settingsDlg.getByRole('button', { name: 'Close' }).click();

		toasts.show({ kind: 'success', title: 'Saved menu changes' });
		await tick();
		await expect.element(page.getByText('Saved menu changes')).toBeVisible();

		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(390);

		await page.viewport(320, 568);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(320);
		const compactComposer = document.querySelector('textarea[aria-label="Message"]') as HTMLTextAreaElement;
		expect(compactComposer.getAttribute('placeholder')).toBe('Ask Koda...');
		const compactTitle = page.getByRole('heading', { level: 1, name: 'warung-kopi-menu' }).element();
		expect(compactTitle.getBoundingClientRect().width).toBeGreaterThanOrEqual(80);
		expect(container.querySelector('[data-nv-root]')?.getAttribute('data-mobile-pane')).toBe('chat');
		await page.getByRole('button', { name: 'Toggle console' }).click();
		expect(container.querySelector('[data-nv-root]')?.getAttribute('data-mobile-pane')).toBe('stage');
	});

	it('renders empty state, no way to run it in the browser, zero publish button when unavailable, and never leaks raw HTTP error codes', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'dark',
					preview: null,
					liveUrl: null,
					available: false,
					publishes: [],
				}),
			},
		});

		await expect.element(page.getByText('Nothing to preview yet')).toBeVisible();
		expect(container.querySelectorAll('button[aria-label^="Publish"]').length).toBe(0);
		expect(Array.from(container.querySelectorAll('button')).filter((b) => /^Publish/.test(b.textContent?.trim() ?? '')).length).toBe(0);
		expect(container.querySelector('a[href*="run=device"]')).toBeNull();
		expect(container.textContent).not.toMatch(/\b[45]\d{2}\s*·|\bERR_[A-Z0-9_]+/);
	});

	it('keeps sidebar active state exact for Secrets/Team & Access, reacts to live data-theme mutations, and polishes tablet 820px and mobile 320px layout', async () => {
		await page.viewport(1280, 800);
		mockLiveState.people = [
			{ user_id: 'u2', name: 'Sari Wulandari', view: 'code', path: 'index.html' },
		];
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			if (url.includes('/agent-status')) return new Response('null', { status: 200 });
			return baseFetch(input, init);
		});
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'dark',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 2,
				}),
			},
		});

		const tools = page.getByRole('navigation', { name: 'Project tools' });
		const secretsBtn = tools.getByRole('button', { name: /^Secrets/ });
		const teamBtn = tools.getByRole('button', { name: /^Team & Access/ });
		const settingsBtn = tools.getByRole('button', { name: /^App Settings/ });

		await secretsBtn.click();
		await expect.element(secretsBtn).toHaveAttribute('aria-pressed', 'true');
		await expect.element(settingsBtn).toHaveAttribute('aria-pressed', 'false');
		await secretsBtn.click();
		expect(container.querySelector('.ws-inline-panel')).toBeNull();
		expect(container.querySelector('.ws-topbar')).not.toBeNull();
		await expect.element(settingsBtn).toHaveAttribute('aria-pressed', 'false');

		await teamBtn.click();
		await expect.element(teamBtn).toHaveAttribute('aria-pressed', 'true');
		await expect.element(settingsBtn).toHaveAttribute('aria-pressed', 'false');
		await tools.getByRole('button', { name: 'Preview' }).click();
		expect(container.querySelector('.ws-inline-panel')).toBeNull();
		expect(container.querySelector('.ws-topbar')).not.toBeNull();
		await expect.element(settingsBtn).toHaveAttribute('aria-pressed', 'false');

		const rootEl = container.querySelector('[data-nv-root]') as HTMLElement;
		const surface = () => getComputedStyle(rootEl).backgroundColor;
		const dark = surface();
		rootEl.setAttribute('data-theme', 'light');
		await new Promise((r) => setTimeout(r, 30));
		expect(rootEl.getAttribute('data-theme')).toBe('light');
		expect(surface()).not.toBe(dark);
		document.documentElement.setAttribute('data-theme', 'dark');
		await new Promise((r) => setTimeout(r, 30));
		expect(rootEl.getAttribute('data-theme')).toBe('dark');
		document.documentElement.removeAttribute('data-theme');

		await page.viewport(820, 1180);
		await new Promise((r) => setTimeout(r, 60));
		const resizeHandle = page.getByRole('separator', { name: 'Resize chat' }).element() as HTMLElement;
		expect(Number(resizeHandle.getAttribute('aria-valuenow'))).toBe(320);

		const psStack = container.querySelector('.ws-bar-trail .ps-stack') as HTMLElement | null;
		expect(psStack).not.toBeNull();
		expect(parseFloat(getComputedStyle(psStack!).gap)).toBeGreaterThanOrEqual(8);

		rootEl.setAttribute('data-theme', 'light');
		await new Promise((r) => setTimeout(r, 40));

		const chatRoot = container.querySelector('.cv-root') as HTMLElement;
		expect(chatRoot.getAttribute('data-pane')).toBe('true');
		expect(chatRoot.getAttribute('data-theme')).toBe('light');

		const composerShell = container.querySelector('[data-nv-composer]') as HTMLElement;
		const beforeStyle = getComputedStyle(composerShell, '::before');
		expect(beforeStyle.filter).toBe('blur(12px)');
		expect(parseFloat(beforeStyle.opacity)).toBeGreaterThan(0);

		const sendBtn = container.querySelector('.ac-send-btn') as HTMLButtonElement;
		expect(sendBtn.disabled).toBe(true);
		const probe = document.createElement('div');
		probe.style.background = 'var(--nv-surface-2)';
		probe.style.color = 'var(--nv-text-3)';
		rootEl.append(probe);
		const expectedBg = getComputedStyle(probe).backgroundColor;
		const expectedFg = getComputedStyle(probe).color;
		probe.remove();
		expect(getComputedStyle(sendBtn).backgroundColor).toBe(expectedBg);
		expect(getComputedStyle(sendBtn).color).toBe(expectedFg);

		const tabletInput = container.querySelector('textarea[aria-label="Message"]') as HTMLTextAreaElement;
		expect(tabletInput.getAttribute('placeholder')).toBe('Ask Koda...');
		const inputStyle = getComputedStyle(tabletInput);
		const measureCtx = document.createElement('canvas').getContext('2d')!;
		measureCtx.font = `${inputStyle.fontWeight} ${inputStyle.fontSize} ${inputStyle.fontFamily}`;
		const textWidth = measureCtx.measureText('Ask Koda...').width;
		const innerInputWidth =
			tabletInput.getBoundingClientRect().width -
			parseFloat(inputStyle.paddingLeft) -
			parseFloat(inputStyle.paddingRight);
		expect(innerInputWidth).toBeGreaterThanOrEqual(textWidth);

		await page.viewport(320, 844);
		const mobileRender = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					phone: true,
					theme: 'dark',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 2,
					database: true,
				}),
			},
		});

		const mToolBtn = mobileRender.container.querySelector('.ws-m-tool-btn') as HTMLElement;
		const mPubBtn = mobileRender.container.querySelector('.ws-m-pub') as HTMLElement;
		expect(mToolBtn).not.toBeNull();
		expect(mPubBtn).not.toBeNull();
		expect(Math.round(mToolBtn.getBoundingClientRect().height)).toBe(38);
		expect(Math.round(mPubBtn.getBoundingClientRect().height)).toBe(38);

		const mobileScroller = mobileRender.container.querySelector('.cv-v4-m-pane-scroller') as HTMLElement | null;
		expect(mobileScroller).not.toBeNull();
		expect(parseFloat(getComputedStyle(mobileScroller!).paddingBottom)).toBeGreaterThanOrEqual(24);

		await page.getByRole('button', { name: 'Project options' }).click();
		const sheetScroll = mobileRender.container.querySelector('.ws-m-sheet-scroll') as HTMLElement;
		const sheetFoot = mobileRender.container.querySelector('.ws-m-sheet-foot') as HTMLElement;
		const grids = Array.from(sheetScroll.querySelectorAll('.ws-m-tools-grid')) as HTMLElement[];
		expect(grids.length).toBe(4);
		for (const grid of grids) {
			const tiles = Array.from(grid.querySelectorAll('.ws-m-tool-tile')) as HTMLElement[];
			if (tiles.length % 2 === 1) {
				const last = tiles.at(-1)!;
				expect(Math.round(last.getBoundingClientRect().width)).toBe(Math.round(grid.getBoundingClientRect().width));
			}
			for (const tile of tiles) {
				expect(tile.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
				expect(tile.getBoundingClientRect().height).toBeLessThanOrEqual(60);
			}
		}
		const tileLabels = Array.from(sheetScroll.querySelectorAll('.ws-m-tool-tile')).map((el) => el.textContent?.trim() ?? '');
		for (const required of ['Branding', 'SEO', 'Files & Media', 'Email', 'Showcase', 'Analytics', 'Roadmap', 'Personalize', 'Skills', 'Memory']) {
			expect(tileLabels.some((label) => label.includes(required))).toBe(true);
		}
		expect(tileLabels.some((label) => label.includes('Monitor'))).toBe(false);
		expect(sheetFoot.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(getComputedStyle(sheetScroll).maskImage).toBe('none');
	});

	it('aligns split 52px topbar without ws-chat-head, interactive app switcher, flush 36px console, and Secrets heading', async () => {
		await page.viewport(1280, 800);
		mockLiveState.people = [
			{ user_id: 'u2', name: 'Sari Wulandari', view: 'code', path: 'index.html' },
			{ user_id: 'u3', name: 'Yohan Ong', view: 'preview', path: '' },
		];
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			if (url.includes('/agent-status')) return new Response('null', { status: 200 });
			return baseFetch(input, init);
		});
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'dark',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 2,
				}),
			},
		});

		const headerEl = page.getByRole('banner').element() as HTMLElement;
		expect(Math.round(headerEl.getBoundingClientRect().height)).toBe(52);
		expect(container.querySelector('.ws-chat-head')).toBeNull();
		await expect.element(page.getByRole('region', { name: 'Chat' })).toBeVisible();

		const leftCell = headerEl.querySelector('.ws-topbar-left') as HTMLElement | null;
		const divider = container.querySelector('.sp-divider') as HTMLElement | null;
		expect(leftCell).not.toBeNull();
		expect(divider).not.toBeNull();
		expect(getComputedStyle(leftCell!).borderInlineEndWidth).toBe('1px');
		expect(Math.abs(leftCell!.getBoundingClientRect().right - (divider!.getBoundingClientRect().left + 1))).toBeLessThanOrEqual(2);

		const resizeHandle = page.getByRole('separator', { name: 'Resize chat' }).element() as HTMLElement;
		resizeHandle.focus();
		await userEvent.keyboard('{ArrowRight}');
		await tick();
		expect(Math.abs(leftCell!.getBoundingClientRect().right - (divider!.getBoundingClientRect().left + 1))).toBeLessThanOrEqual(2);
		await userEvent.keyboard('{ArrowLeft}');
		await tick();

		expect(leftCell!.querySelector('.ws-builder-ver')?.textContent?.trim()).toBe('v1');
		const historyBtn = leftCell!.querySelector('button[aria-label="Open deployment history"]') as HTMLButtonElement | null;
		expect(historyBtn).not.toBeNull();

		const rightCell = headerEl.querySelector('.ws-topbar-right') as HTMLElement | null;
		expect(rightCell).not.toBeNull();
		for (const label of ['Preview', 'Design', 'Code']) {
			const radio = page.getByRole('radio', { name: label }).element() as HTMLElement;
			expect(rightCell!.contains(radio)).toBe(true);
			expect(radio.querySelector('svg')).not.toBeNull();
		}

		const shareBtn = page.getByRole('button', { name: 'Share', exact: true }).element() as HTMLElement;
		const exportBtn = page.getByRole('button', { name: 'Export repo', exact: true }).element() as HTMLElement;
		expect(Math.round(shareBtn.getBoundingClientRect().width)).toBe(30);
		expect(Math.round(shareBtn.getBoundingClientRect().height)).toBe(30);
		expect(Math.round(exportBtn.getBoundingClientRect().width)).toBe(30);
		expect(Math.round(exportBtn.getBoundingClientRect().height)).toBe(30);

		const headerRight = headerEl.getBoundingClientRect().right;
		for (const btn of headerEl.querySelectorAll('button')) {
			const rect = btn.getBoundingClientRect();
			if (rect.width > 0) expect(rect.right).toBeLessThanOrEqual(headerRight + 1);
		}

		const appCard = container.querySelector('.ws-app-card') as HTMLButtonElement | null;
		expect(appCard).not.toBeNull();
		expect(appCard?.tagName).toBe('BUTTON');
		expect(appCard?.getAttribute('aria-expanded')).toBe('false');
		expect(appCard?.querySelector('svg')).not.toBeNull();
		await userEvent.click(appCard!);
		expect(appCard?.getAttribute('aria-expanded')).toBe('true');
		const switcherDialog = page.getByRole('dialog', { name: 'Switch app' });
		await expect.element(switcherDialog.getByText('warung-kopi-menu')).toBeVisible();
		await expect.element(switcherDialog.getByRole('link', { name: 'View all apps' })).toHaveAttribute('href', '/projects');
		await expect.element(switcherDialog.getByRole('link', { name: 'Create new app' })).toHaveAttribute('href', '/projects?new=1');
		await userEvent.keyboard('{Escape}');
		expect(appCard?.getAttribute('aria-expanded')).toBe('false');

		expect(container.querySelector('.ws-console-dock')).not.toBeNull();
		await page.getByRole('radio', { name: 'Code' }).click();
		await tick();
		const consoleDockWrap = container.querySelector('.ws-console-dock') as HTMLElement;
		const bcDock = container.querySelector('.bc-dock') as HTMLElement;
		const bcBar = container.querySelector('.bc-bar') as HTMLElement;
		expect(getComputedStyle(consoleDockWrap).paddingTop).toBe('0px');
		expect(getComputedStyle(consoleDockWrap).paddingLeft).toBe('0px');
		expect(getComputedStyle(bcDock).borderRadius).toBe('0px');
		expect(getComputedStyle(bcDock).borderTopWidth).toBe('1px');
		expect(getComputedStyle(bcDock).borderLeftWidth).toBe('0px');
		expect(Math.round(bcBar.getBoundingClientRect().height)).toBe(36);

		await userEvent.click(historyBtn!);
		await expect.element(page.getByRole('heading', { level: 2, name: 'Deployments' })).toBeVisible();

		const tools = page.getByRole('navigation', { name: 'Project tools' });
		await tools.getByRole('button', { name: /^Secrets/ }).click();
		const inlineTitle = container.querySelector('.ws-inline-title') as HTMLElement;
		expect(inlineTitle.textContent?.trim()).toBe('Secrets');
		expect(getComputedStyle(inlineTitle).fontSize).toBe('24px');
		expect(getComputedStyle(inlineTitle).fontWeight).toBe('500');
		expect(container.querySelector('.ws-inline-sub')).toBeNull();

		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
	});

	it('adopts $lib/ui PreviewBar in Preview|Code|Design order, hides v3/history during inline rename without overlap, and uses mobile 2-row bar at 768px', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'light',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 2,
				}),
			},
		});

		const pb = container.querySelector('.ws-topbar-right .pb-shell[data-surface="flush"]') as HTMLElement | null;
		expect(pb).not.toBeNull();
		const radios = Array.from(pb!.querySelectorAll('[role="radio"]')) as HTMLElement[];
		expect(radios.map((el) => el.textContent?.trim())).toEqual(['Preview', 'Code', 'Design']);

		const verBtn = pb!.querySelector('.pb-ver') as HTMLElement | null;
		expect(verBtn).not.toBeNull();
		expect(getComputedStyle(verBtn!).display).not.toBe('none');

		const dbBtn = container.querySelector('nav[aria-label="Project tools"] button[aria-pressed]:has(span)') as HTMLButtonElement | null;
		const issuesNavBtn = Array.from(container.querySelectorAll('nav[aria-label="Project tools"] button')).find((b) =>
			b.textContent?.trim().startsWith('Issues'),
		) as HTMLButtonElement | undefined;
		expect(dbBtn).not.toBeNull();
		if (issuesNavBtn) {
			await userEvent.click(issuesNavBtn);
			await tick();
			expect(container.querySelector('.ws-topbar')).toBeNull();
			await userEvent.click(issuesNavBtn);
			await tick();
		}

		const titleBtn = container.querySelector('.ws-title-btn') as HTMLButtonElement;
		expect(titleBtn).not.toBeNull();
		await userEvent.click(titleBtn);
		await tick();

		const leftCell = container.querySelector('.ws-topbar-left') as HTMLElement;
		expect(leftCell.querySelector('.ws-builder-ver')).toBeNull();
		expect(leftCell.querySelector('.ws-history-btn')).toBeNull();
		const renameInput = leftCell.querySelector('.ws-rename-input') as HTMLInputElement;
		const saveBtn = leftCell.querySelector('.ws-rename-form button[type="submit"]') as HTMLButtonElement;
		expect(renameInput).not.toBeNull();
		expect(saveBtn).not.toBeNull();
		expect(renameInput.getBoundingClientRect().right).toBeLessThanOrEqual(saveBtn.getBoundingClientRect().left + 1);
		expect(saveBtn.getBoundingClientRect().right).toBeLessThanOrEqual(leftCell.getBoundingClientRect().right + 1);

		await page.viewport(768, 1024);
		await new Promise((r) => setTimeout(r, 60));
		const rootAt768 = container.querySelector('[data-nv-root]') as HTMLElement;
		expect(rootAt768.getAttribute('data-mobile')).toBe('true');
		expect(container.querySelector('.ws-m-build-bar')).not.toBeNull();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(768);
	});

	it('loads the design again when the chat comes back after a drop', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		chatFeeds.length = 0;
		await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ hasDesign: true }) } });
		await vi.waitFor(() => expect(chatFeeds.length).toBeGreaterThan(0));

		invalidated.length = 0;
		chatFeeds[0].opened(false);
		expect(invalidated).not.toContain('app:workspace-project');
		chatFeeds[0].opened(true);
		expect(invalidated).toContain('app:workspace-project');
	});

	it('looks at the project again once the crew finishes, so a new build can be previewed', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		chatFeeds.length = 0;
		await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({}) } });
		await vi.waitFor(() => expect(chatFeeds.length).toBeGreaterThan(0));

		invalidated.length = 0;
		chatFeeds[0].event({ kind: 'ChatSettled', outcome: 'done', waiting: null, agent: 'Koda' });
		expect(invalidated).toContain('app:workspace-project');
	});

	const tellPage = (event: string) => projectFeeds.forEach((listener) => listener(event));

	it('loads the project again when someone else changes it, once for a burst of changes', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		projectFeeds.clear();
		await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ hasDesign: true }) } });
		await vi.waitFor(() => expect(projectFeeds.size).toBe(1));
		invalidated.length = 0;

		tellPage('');
		await new Promise((resolve) => setTimeout(resolve, 600));
		expect(invalidated).toEqual([]);

		tellPage('design.changed');
		tellPage('design.approved');
		await vi.waitFor(() => expect(invalidated).toEqual(['app:workspace-project']));
		await new Promise((resolve) => setTimeout(resolve, 600));
		expect(invalidated).toHaveLength(1);

		tellPage('');
		await vi.waitFor(() => expect(invalidated).toHaveLength(2));
	});

	it('says who approved the design, to everyone but them', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const show = vi.spyOn(toasts, 'show');
		onTestFinished(() => show.mockRestore());
		const said = () => show.mock.calls.map(([toast]) => toast.title);
		const data = makeData({ hasDesign: true });
		const approvedBy = (user_id: string, created_at: string) => ({ ...data, design: { ...data.design!, approval: { version: 2, note: null, user_id, created_at } } }) as WorkspaceData;
		const [me, other] = [data.people!.me, data.people!.people.find((one) => one.user_id !== data.people!.me)!];

		const { rerender } = await render(WorkspacePage, { target: mountTarget(), props: { data: approvedBy(other.user_id, '2026-12-27T01:00:00Z') } });
		await tick();
		expect(said()).not.toContain(`${other.name} approved version 2 of the design`);

		await rerender({ data: approvedBy(me, '2026-12-27T02:00:00Z') });
		await tick();
		expect(said().filter((title) => title.includes('approved version'))).toEqual([]);

		await rerender({ data: approvedBy(other.user_id, '2026-12-27T03:00:00Z') });
		await vi.waitFor(() => expect(said()).toContain(`${other.name} approved version 2 of the design`));
	});

	it('shows the app by itself once its first version is ready, also when Sora’s looks were open', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const data = makeData({ hasDesign: true });
		const at = (status: string) => ({ data: { ...data, project: { ...data.project, status } } as unknown as WorkspaceData });
		const { rerender } = await render(WorkspacePage, { target: mountTarget(), props: at('building') });
		await page.getByRole('radio', { name: 'Design' }).click();
		await expect.element(page.getByRole('radio', { name: 'Design' })).toBeChecked();
		await rerender(at('ready'));
		await expect.element(page.getByRole('radio', { name: 'Preview' })).toBeChecked();
	});

	it('leaves someone who reads the code where they are when the first version is ready', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const data = makeData({});
		const at = (status: string) => ({ data: { ...data, project: { ...data.project, status } } as unknown as WorkspaceData });
		const { rerender } = await render(WorkspacePage, { target: mountTarget(), props: at('building') });
		await page.getByRole('radio', { name: 'Code' }).click();
		await rerender(at('ready'));
		await expect.element(page.getByRole('radio', { name: 'Code' })).toBeChecked();
	});

	it.each([
		['phone', 390, 844],
		['computer', 1280, 800],
	] as const)('says the environment can’t start and offers to try again when no sandbox can be used (%s)', async (kind, width, height) => {
		await page.viewport(width, height);
		setupFetch();
		const data = makeData({ phone: kind === 'phone', preview: null, liveUrl: null, sandbox: false });
		const target = mountTarget();
		await render(WorkspacePage, { target, props: { data: { ...data, project: { ...data.project, status: 'ready', stack: 'sveltekit' }, sandboxState: 'disabled' } as unknown as WorkspaceData } });
		await page.getByRole('radio', { name: 'Preview' }).click();
		await expect.element(page.getByText('The environment can’t start right now.', { exact: false })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Start again' })).toBeVisible();
		expect(target.textContent).not.toContain('Open it on a computer');
		expect(target.querySelector('a[href*="run=device"]')).toBeNull();
	});

	it('probes and wakes the sandbox on a phone when the initial server sandbox check failed transiently', async () => {
		await page.viewport(390, 844);
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		const calls: { url: string; method: string }[] = [];
		let started = false;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			const method = init?.method ?? 'GET';
			calls.push({ url, method });
			if (url.endsWith('/sandbox/status')) {
				return new Response(
					JSON.stringify({
						runtime: 'sandbox',
						available: true,
						state: started ? 'starting' : 'stopped',
						phase: started ? 'waking' : 'stopped',
						preview_url: null,
						error: null,
					}),
					{ status: 200 },
				);
			}
			if (url.includes('/sandbox/start') && method === 'POST') {
				started = true;
				return new Response(null, { status: 204 });
			}
			return baseFetch(input, init);
		});
		const data = makeData({ phone: true, preview: null, liveUrl: null, sandbox: false });
		await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: {
					...data,
					sandboxState: 'retry',
					project: { ...data.project, status: 'ready', stack: 'sveltekit' },
				} as unknown as WorkspaceData,
			},
		});
		await page.getByRole('radio', { name: 'Preview' }).click();
		await vi.waitFor(() => expect(calls.some((c) => c.method === 'POST' && c.url.includes('/sandbox/start'))).toBe(true));
		expect(document.body.textContent).not.toContain('Open it on a computer');
	});

	it('keeps the sandbox it already woke when the rest of a new project arrives', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		let arrived = false;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			if (url.endsWith('/sandbox/status')) {
				if (arrived) return new Promise<Response>(() => undefined);
				return new Response(JSON.stringify({ runtime: 'sandbox', available: true, state: 'running', phase: 'running', preview_url: 'https://p1-preview.nomi.test/', error: null }), { status: 200 });
			}
			return baseFetch(input, init);
		});
		const data = makeData({ preview: null, liveUrl: null, sandbox: false });
		const target = mountTarget();
		let arrive!: (extras: object) => void;
		const extras = new Promise<object>((resolve) => (arrive = resolve));
		await render(WorkspacePage, {
			target,
			props: { data: { ...data, sandboxState: 'retry', extras, project: { ...data.project, version: 0, status: 'building', stack: 'sveltekit' } } as unknown as WorkspaceData },
		});
		const preview = () => target.querySelector('iframe[src^="https://p1-preview.nomi.test"]');
		await vi.waitFor(() => expect(preview()).not.toBeNull());
		const shown = preview();
		arrived = true;
		arrive({ secrets: null });
		await new Promise((resolve) => setTimeout(resolve, 200));
		expect(preview()).toBe(shown);
	});

	it('keeps a new project’s open panel, and what is typed in it, while the project reloads', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const person = { user_id: 'u1', name: 'Raka', project_role: 'admin', is_owner: true };
		const people = { access: 'org', my_role: 'admin', me: 'u1', people: [person] };
		const base = makeData({ preview: null, liveUrl: null, sandbox: false });
		const reading = (extras: Promise<object>, id = 'p1') =>
			({ ...base, people: null, secrets: null, extras, project: { ...base.project, id, version: 0, status: 'building' } }) as unknown as WorkspaceData;
		const target = mountTarget();
		const view = await render(WorkspacePage, { target, props: { data: reading(Promise.resolve({ people })) } });
		await vi.waitFor(() => expect(target.textContent).toContain('Team & Access'));
		[...target.querySelectorAll<HTMLButtonElement>('button')].find((one) => one.textContent?.includes('Team & Access'))!.click();
		const email = () => target.querySelector<HTMLInputElement>('input[type="email"]');
		await vi.waitFor(() => expect(email()).not.toBeNull());
		const typing = email()!;
		typing.value = 'budi@kopi.id';
		typing.dispatchEvent(new Event('input', { bubbles: true }));

		let arrive!: (extras: object) => void;
		await view.rerender({ data: reading(new Promise((resolve) => (arrive = resolve))) });
		await new Promise((resolve) => setTimeout(resolve, 50));
		expect(email()).toBe(typing);
		arrive({ people: { ...people, access: 'members' } });
		await vi.waitFor(() => expect(target.querySelector('[role="radio"][aria-checked="true"]')?.textContent).toContain('Only people added'));
		expect(email()).toBe(typing);
		expect(typing.value).toBe('budi@kopi.id');

		await view.rerender({ data: reading(new Promise(() => {}), 'p2') });
		await vi.waitFor(() => expect(email()).toBeNull());
	});

	describe('before it is known how publishing stands', () => {
		const overview = { available: true, role: 'admin', url: null, unpublished_changes: 2, backend_setup: null, publishes: [] };
		const answer = (answers: (asked: number) => Promise<Response> | Response) => {
			setupFetch();
			const base = fetchSpy.getMockImplementation()!;
			const asked = { count: 0 };
			fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
				const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
				if (!url.endsWith('/projects/p1/deploy')) return base(input, init);
				asked.count += 1;
				return answers(asked.count);
			});
			return asked;
		};
		const ok = () => new Response(JSON.stringify(overview), { status: 200 });
		const button = (target: HTMLElement, text: string) => [...target.querySelectorAll<HTMLButtonElement>('button')].find((one) => !one.closest('.dp-root') && one.textContent?.trim().startsWith(text));

		it.each([1280, 390])('shows Publish and Deployments at once at %i, and fills them in by itself', async (width) => {
			await page.viewport(width, 800);
			onTestFinished(initViewport());
			let arrive!: (response: Response) => void;
			answer(() => new Promise((resolve) => (arrive = resolve)));
			const target = mountTarget();
			await render(WorkspacePage, { target, props: { data: { ...makeData({ liveUrl: null }), deploy: null } as unknown as WorkspaceData } });
			await vi.waitFor(() => expect(button(target, 'Publish')?.getAttribute('aria-busy')).toBe('true'));
			if (width > 500) {
				button(target, 'Deployments')!.click();
				await vi.waitFor(() => expect(target.querySelector('.dp-root [aria-label="Loading"]')).not.toBeNull());
			}
			await vi.waitFor(() => expect(arrive).toBeTypeOf('function'));
			arrive(ok());
			if (width > 500) {
				await vi.waitFor(() => expect(target.querySelector('.dp-root')?.textContent).toContain('Publish deploy #1'));
				return;
			}
			await vi.waitFor(() => expect(button(target, 'Publish')?.textContent).toContain('2'));
			expect(button(target, 'Publish')?.getAttribute('aria-busy')).not.toBe('true');
		});

		it('takes the answer the page brought before the rest of its details', async () => {
			await page.viewport(1280, 800);
			const asked = answer(ok);
			const target = mountTarget();
			const base = makeData({ liveUrl: null });
			const data = { ...base, deploy: null, deployReady: Promise.resolve(overview), extras: new Promise(() => {}), project: { ...base.project, version: 0, status: 'building' } };
			await render(WorkspacePage, { target, props: { data: data as unknown as WorkspaceData } });
			await vi.waitFor(() => expect(button(target, 'Publish')?.textContent).toContain('2'));
			expect(asked.count).toBe(0);
		});

		it('looks again after a failed answer, and says so in Deployments when it keeps failing', async () => {
			await page.viewport(1280, 800);
			let works = false;
			const asked = answer(() => (works ? ok() : new Response(null, { status: 503 })));
			const target = mountTarget();
			await render(WorkspacePage, { target, props: { data: { ...makeData({ liveUrl: null }), deploy: null } as unknown as WorkspaceData } });
			await vi.waitFor(() => expect(button(target, 'Deployments')).toBeTruthy());
			button(target, 'Deployments')!.click();
			await vi.waitFor(() => expect(target.querySelector('.dp-root')?.textContent).toContain('Deployments couldn’t load'), { timeout: 10_000 });
			expect(asked.count).toBe(3);
			expect(target.querySelector('.dp-root')?.textContent).not.toContain('503');
			works = true;
			[...target.querySelectorAll<HTMLButtonElement>('.dp-root button')].find((one) => one.textContent?.includes('Retry'))!.click();
			await vi.waitFor(() => expect(target.querySelector('.dp-root')?.textContent).toContain('Publish deploy #1'));
		}, 20_000);

		it('keeps what it knew when a reload comes back without it', async () => {
			await page.viewport(1280, 800);
			answer(ok);
			const target = mountTarget();
			const data = makeData({ liveUrl: null });
			const view = await render(WorkspacePage, { target, props: { data } });
			await vi.waitFor(() => expect(button(target, 'Publish')?.textContent).toContain('2'));
			await view.rerender({ data: { ...data, deploy: null } as unknown as WorkspaceData });
			expect(button(target, 'Publish')?.textContent).toContain('2');
			expect(button(target, 'Publish')?.getAttribute('aria-busy')).not.toBe('true');
		});

		it('asks once more, not once per event, while an answer is on its way', async () => {
			await page.viewport(1280, 800);
			const waiting: ((response: Response) => void)[] = [];
			const asked = answer(() => new Promise((resolve) => waiting.push(resolve)));
			const target = mountTarget();
			await render(WorkspacePage, { target, props: { data: makeData({ liveUrl: null }) } });
			await vi.waitFor(() => expect(projectFeeds.size).toBeGreaterThan(0));
			const hear = (event: string) => projectFeeds.forEach((listener) => listener(event));
			hear('issues.changed');
			hear('memory.updated');
			expect(asked.count).toBe(0);
			for (let i = 0; i < 12; i += 1) hear('backend.changed');
			expect(asked.count).toBe(1);
			waiting[0](ok());
			await vi.waitFor(() => expect(asked.count).toBe(2));
			waiting[1](ok());
			await new Promise((resolve) => setTimeout(resolve, 50));
			expect(asked.count).toBe(2);
		});
	});

	it('shows retry instead of Open it on a computer when the sandbox is cooling down on a phone and retries with retry=true', async () => {
		await page.viewport(390, 844);
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		const calls: { url: string; method: string; retry: boolean }[] = [];
		let retried = false;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			const method = init?.method ?? 'GET';
			calls.push({ url, method, retry: init?.body ? JSON.parse(String(init.body)).retry === true : false });
			if (url.endsWith('/sandbox/status')) {
				return new Response(
					JSON.stringify({
						runtime: 'sandbox',
						available: retried,
						unavailable_reason: retried ? undefined : 'cooling_down',
						state: retried ? 'starting' : 'error',
						phase: retried ? 'waking' : 'error',
						preview_url: null,
						error: retried ? null : 'The workspace needs a fresh start',
					}),
					{ status: 200 },
				);
			}
			if (url.includes('/sandbox/start') && method === 'POST') {
				retried = true;
				return new Response(null, { status: 204 });
			}
			return baseFetch(input, init);
		});
		const data = makeData({ phone: true, preview: null, liveUrl: null, sandbox: false });
		const target = mountTarget();
		await render(WorkspacePage, {
			target,
			props: {
				data: {
					...data,
					sandboxState: 'cooling_down',
					sandboxError: 'The workspace needs a fresh start',
					project: { ...data.project, status: 'ready', stack: 'sveltekit' },
				} as unknown as WorkspaceData,
			},
		});
		await page.getByRole('radio', { name: 'Preview' }).click();
		await expect.element(page.getByRole('button', { name: /Start again/i })).toBeVisible();
		expect(target.textContent).not.toContain('Open it on a computer');
		expect(target.querySelector('a[href*="run=device"]')).toBeNull();
		await page.getByRole('button', { name: /Start again/i }).click();
		await vi.waitFor(() => expect(calls.some((c) => c.method === 'POST' && c.url.endsWith('/sandbox/start') && c.retry)).toBe(true));
	});

	it('explains monthly preview limit reached instead of Open it on a computer on a phone', async () => {
		await page.viewport(390, 844);
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			if (url.endsWith('/sandbox/status')) {
				return new Response(
					JSON.stringify({
						runtime: 'sandbox',
						available: false,
						unavailable_reason: 'allowance_exceeded',
						state: 'stopped',
						phase: 'stopped',
						preview_url: null,
						error: null,
					}),
					{ status: 200 },
				);
			}
			return baseFetch(input, init);
		});
		const data = makeData({ phone: true, preview: null, liveUrl: null, sandbox: false });
		const target = mountTarget();
		await render(WorkspacePage, {
			target,
			props: {
				data: {
					...data,
					sandboxState: 'allowance_exceeded',
					project: { ...data.project, status: 'ready', stack: 'sveltekit' },
				} as unknown as WorkspaceData,
			},
		});
		await page.getByRole('radio', { name: 'Preview' }).click();
		await expect.element(page.getByText('Monthly preview limit reached')).toBeVisible();
		expect(target.textContent).not.toContain('Open it on a computer');
	});

	it('wakes a stopped sandbox when tapping the Preview tab on a phone', async () => {
		await page.viewport(390, 844);
		setupFetch();
		const baseFetch = fetchSpy.getMockImplementation()!;
		const calls: { url: string; method: string }[] = [];
		let phase: 'running' | 'stopped' | 'waking' = 'running';
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
			const method = init?.method ?? 'GET';
			calls.push({ url, method });
			if (url.endsWith('/sandbox/status')) {
				return new Response(
					JSON.stringify({
						runtime: 'sandbox',
						available: true,
						state: phase === 'waking' ? 'starting' : phase,
						phase,
						preview_url: phase === 'running' ? 'https://p1-preview.nomi.test/__nomi/open?grant=s3cr3t' : null,
						error: null,
					}),
					{ status: 200 },
				);
			}
			if (url.includes('/sandbox/start') && method === 'POST') {
				phase = 'waking';
				return new Response(null, { status: 204 });
			}
			return baseFetch(input, init);
		});
		const data = makeData({ phone: true, preview: null, liveUrl: null, sandbox: true });
		await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: {
					...data,
					sandboxState: 'active',
					project: { ...data.project, status: 'ready', stack: 'sveltekit' },
				} as unknown as WorkspaceData,
			},
		});
		await vi.waitFor(() => expect(calls.some((c) => c.url.endsWith('/sandbox/status'))).toBe(true));
		expect(calls.filter((c) => c.method === 'POST' && c.url.includes('/sandbox/start')).length).toBe(0);
		phase = 'stopped';
		await page.getByRole('radio', { name: 'Preview' }).click();
		await vi.waitFor(() => expect(calls.filter((c) => c.method === 'POST' && c.url.includes('/sandbox/start')).length).toBe(1));
	});

	it('opens the page typed into the preview address, and keeps it on reload', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const { container } = await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ preview: '/projects/p1/preview/~g/' }) } });
		const src = () => container.querySelector('.pvs-root iframe')?.getAttribute('src');
		expect(src()).toBe('/projects/p1/preview/~g/');
		await page.getByRole('textbox', { name: 'Page address' }).fill('menu/kopi.html?ukuran=besar');
		await userEvent.keyboard('{Enter}');
		await vi.waitFor(() => expect(src()).toBe('/projects/p1/preview/~g/menu/kopi.html?ukuran=besar'));
		await page.getByRole('button', { name: 'Reload' }).click();
		await tick();
		expect(src()).toBe('/projects/p1/preview/~g/menu/kopi.html?ukuran=besar');
	});

	it('reads a file as text and colours it in the browser', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const { container } = await render(WorkspacePage, { target: mountTarget(), props: { data: makeData() } });
		await userEvent.click(container.querySelector('.ws-topbar-right .pb-tab[role="radio"]:nth-of-type(2)') as HTMLButtonElement);
		await vi.waitFor(() => expect(vi.mocked(fetch).mock.calls.some(([url]) => String(url).includes('/file?path=index.html&plain=1'))).toBe(true));
		await expect.element(page.getByText('Kopi susu gula aren')).toBeVisible();
		await vi.waitFor(() => expect(container.querySelector('.cb-tok[data-token="type"]')).not.toBeNull(), 10_000);
	});

	it('renders plain Console title (never dev server · sandbox), clean Preview URL bar without deploy suffix, and unclipped bottom Console in Code view', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'light',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 1,
				}),
			},
		});

		expect(container.querySelector('.ws-console-dock')).not.toBeNull();
		expect(container.querySelector('.pvs-url-pill .pvs-deploy')).toBeNull();

		const codeTab = container.querySelector('.ws-topbar-right .pb-tab[role="radio"]:nth-of-type(2)') as HTMLButtonElement;
		await userEvent.click(codeTab);
		await tick();

		const consoleTitle = container.querySelector('.ws-console-dock .bc-title') as HTMLElement | null;
		expect(consoleTitle).not.toBeNull();
		expect(consoleTitle!.textContent?.trim()).toBe('Console');
		expect(consoleTitle!.textContent).not.toMatch(/dev server|sandbox/i);

		const consoleDock = container.querySelector('.ws-console-dock') as HTMLElement;
		const dockRect = consoleDock.getBoundingClientRect();
		expect(dockRect.height).toBeGreaterThanOrEqual(36);
		expect(dockRect.bottom).toBeLessThanOrEqual(801);

		const designTab = container.querySelector('.ws-topbar-right .pb-tab[role="radio"]:nth-of-type(3)') as HTMLButtonElement;
		await userEvent.click(designTab);
		await tick();
		expect(container.querySelector('.ws-console-dock')).toBeNull();

		await page.viewport(390, 844);
		await new Promise((r) => setTimeout(r, 60));
		const toolsBtn = container.querySelector('.ws-m-tool-btn') as HTMLButtonElement;
		expect(toolsBtn).not.toBeNull();
		await userEvent.click(toolsBtn);
		await tick();
		const buildTiles = Array.from(container.querySelectorAll('.ws-m-sheet-group:first-child .ws-m-tool-tile span')) as HTMLElement[];
		expect(buildTiles.map((el) => el.textContent?.trim())).toEqual(['Preview', 'Code', 'Design']);

		const closeBtn = container.querySelector('.ws-m-sheet-x') as HTMLButtonElement;
		expect(closeBtn.getBoundingClientRect().width).toBeGreaterThanOrEqual(44);
		expect(closeBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

		const sheet = container.querySelector('.ws-m-sheet') as HTMLElement;
		const head = container.querySelector('.ws-m-sheet-head') as HTMLElement;
		const rect = head.getBoundingClientRect();
		const cx = rect.left + rect.width / 2;
		const sy = rect.top + 8;

		head.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerId: 1, clientX: cx, clientY: sy }));
		window.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerId: 1, clientX: cx, clientY: sy + 90 }));
		await tick();
		expect(sheet.getAttribute('data-swiping')).toBe('true');
		expect(sheet.style.transform).toContain('translateY(');

		window.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerId: 1, clientX: cx, clientY: sy + 320 }));
		window.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1, clientX: cx, clientY: sy + 320 }));
		await tick();
		expect(container.querySelector('.ws-m-sheet')).toBeNull();
	});

	it('keeps 820px tablet topbar non-overlapping with peers and switches cleanly to mobile on live 820 to 768 resize', async () => {
		await page.viewport(820, 1180);
		mockLiveState.people = [
			{ user_id: 'u2', name: 'Sari Wulandari', view: 'code', path: 'index.html' },
			{ user_id: 'u3', name: 'Yohan Ong', view: 'preview', path: '' },
		];
		setupFetch({
			queue: [
				{
					job_id: 'job-q-1',
					text: 'Add promo banner',
					author: 'Mario Prasetyo',
					state: 'waiting',
					created_at: '2026-12-18T10:18:00Z',
				},
			],
		});
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'light',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 2,
				}),
			},
		});
		await new Promise((r) => setTimeout(r, 80));

		const pbLeftChildren = Array.from(
			container.querySelectorAll('.ws-topbar-right .pb-left > *'),
		).filter((el) => (el as HTMLElement).getBoundingClientRect().width > 0) as HTMLElement[];
		const pbRightChildren = Array.from(
			container.querySelectorAll('.ws-topbar-right .pb-right > *'),
		).filter((el) => (el as HTMLElement).getBoundingClientRect().width > 0) as HTMLElement[];

		const leftMaxRight = Math.max(...pbLeftChildren.map((el) => el.getBoundingClientRect().right));
		const rightMinLeft = Math.min(...pbRightChildren.map((el) => el.getBoundingClientRect().left));
		expect(leftMaxRight).toBeLessThanOrEqual(rightMinLeft + 1);

		const orderedTopbarItems = [...pbLeftChildren, ...pbRightChildren];
		for (let i = 0; i < orderedTopbarItems.length - 1; i += 1) {
			const cur = orderedTopbarItems[i].getBoundingClientRect();
			const next = orderedTopbarItems[i + 1].getBoundingClientRect();
			expect(cur.right).toBeLessThanOrEqual(next.left + 1);
		}

		await page.viewport(768, 1024);
		await new Promise((r) => setTimeout(r, 80));
		const rootAt768 = container.querySelector('.ws-root') as HTMLElement;
		expect(rootAt768.getAttribute('data-mobile')).toBe('true');
		expect(container.querySelector('.ws-m-build-bar')).not.toBeNull();
	});

	it('keeps Build Chat @ summon crew popover unclipped, uses 13.5px desktop placeholder, avoids double-active Console rail row, and extends green split highlight through topbar', async () => {
		await page.viewport(1280, 800);
		setupFetch();
		const baseData = makeData({
			theme: 'light',
			liveUrl: 'https://warung-kopi.apps.nomi.build',
		});
		(baseData as unknown as { crew: { summary: { total: number; active: number }; rows: unknown[] } }).crew = {
			summary: { total: 3, active: 0 },
			rows: [
				{ id: 'koda', agent: 'koda', name: 'Koda', role: 'Builder', state: 'idle' },
				{ id: 'sora', agent: 'sora', name: 'Sora', role: 'Designer', state: 'idle' },
				{ id: 'dana', agent: 'dana', name: 'Dana', role: 'Finance', state: 'idle' },
			],
		};
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: { data: baseData },
		});
		await new Promise((r) => setTimeout(r, 60));

		const desktopInput = container.querySelector('.ac-stacked .ac-input') as HTMLTextAreaElement;
		expect(parseFloat(getComputedStyle(desktopInput).fontSize)).toBeLessThanOrEqual(13.5);

		const summonBtn = container.querySelector(
			'.ac-stacked button[aria-label="Bring another crew member into this chat"]',
		) as HTMLButtonElement | null;
		expect(summonBtn).toBeNull();

		const barWho = container.querySelector('.ws-bar-who') as HTMLElement;
		const titleBtn = container.querySelector('.ws-title-btn') as HTMLElement;
		const topbarActions = container.querySelector('.ws-topbar-actions') as HTMLElement;
		const pbRight = container.querySelector('.pb-shell[data-surface="flush"] .pb-right') as HTMLElement;
		expect(getComputedStyle(barWho).gap).toBe('4px');
		expect(getComputedStyle(titleBtn).paddingLeft).toBe('4px');
		expect(getComputedStyle(topbarActions).gap).toBe('4px');
		expect(getComputedStyle(pbRight).gap).toBe('8px');

		const codeNavBtn = Array.from(container.querySelectorAll('nav[aria-label="Project tools"] .ws-tool-row')).find(
			(el) => el.textContent?.trim() === 'Code',
		) as HTMLButtonElement;
		const consoleNavBtn = Array.from(container.querySelectorAll('nav[aria-label="Project tools"] .ws-tool-row')).find(
			(el) => el.textContent?.trim().startsWith('Console'),
		) as HTMLButtonElement;
		await userEvent.click(codeNavBtn);
		await userEvent.click(consoleNavBtn);
		await tick();
		expect(codeNavBtn.getAttribute('data-active')).toBe('true');
		expect(consoleNavBtn.getAttribute('aria-pressed')).toBe('true');
		expect(consoleNavBtn.getAttribute('data-active')).toBeNull();
		expect(consoleNavBtn.querySelector('.ws-tool-pill')?.getAttribute('data-open')).toBe('true');

		const divider = container.querySelector('.sp-divider') as HTMLElement;
		const topbar = container.querySelector('.ws-topbar') as HTMLElement;
		divider.dispatchEvent(new PointerEvent('pointerenter', { bubbles: false }));
		await tick();
		expect(topbar.getAttribute('data-split-active')).toBe('true');
		divider.dispatchEvent(new PointerEvent('pointerleave', { bubbles: false }));
		await tick();
		expect(topbar.getAttribute('data-split-active')).toBeNull();
	});

	it('enforces 0px hairline seam continuity, flush 1px split divider, no orphan divider on collapse, and zero redundant panel titles/subtitles or uppercase Code labels', async () => {
		await page.viewport(1440, 900);
		setupFetch();
		const { container } = await render(WorkspacePage, {
			target: mountTarget(),
			props: {
				data: makeData({
					theme: 'dark',
					liveUrl: 'https://warung-kopi.apps.nomi.build',
					unpublishedChanges: 2,
				}),
			},
		});
		await tick();

		const stage = container.querySelector('.as-stage') as HTMLElement;
		const topbar = container.querySelector('.ws-topbar') as HTMLElement;
		const topbarLeft = container.querySelector('.ws-topbar-left') as HTMLElement;
		const divider = container.querySelector('.sp-divider') as HTMLElement;
		const trailing = container.querySelector('.sp-trailing') as HTMLElement;

		expect(getComputedStyle(stage).borderTopWidth).toBe('0px');
		expect(getComputedStyle(stage).borderLeftWidth).toBe('0px');
		expect(topbarLeft.getBoundingClientRect().bottom).toBeLessThanOrEqual(
			topbar.getBoundingClientRect().bottom - 0.5,
		);
		expect(Math.round(divider.getBoundingClientRect().width)).toBe(1);
		expect(Math.abs(trailing.getBoundingClientRect().left - divider.getBoundingClientRect().right)).toBeLessThanOrEqual(
			0.5,
		);

		const composerShell = container.querySelector('[data-nv-composer]') as HTMLElement | null;
		expect(composerShell).not.toBeNull();
		expect(getComputedStyle(composerShell!).backgroundImage).toContain('gradient');
		expect(getComputedStyle(composerShell!).paddingTop).toBe('1.5px');

		const codeNavBtn = Array.from(container.querySelectorAll('nav[aria-label="Project tools"] .ws-tool-row')).find(
			(el) => el.textContent?.trim() === 'Code',
		) as HTMLButtonElement;
		await userEvent.click(codeNavBtn);
		await tick();
		const filesCap = container.querySelector('.cb-side-caps') as HTMLElement | null;
		expect(filesCap).not.toBeNull();
		expect(getComputedStyle(filesCap!).textTransform).toBe('none');
		expect(Number(getComputedStyle(filesCap!).fontWeight)).toBeLessThanOrEqual(500);

		const chatCloseBtn = topbarLeft.querySelector('button[aria-pressed="true"]') as HTMLButtonElement | null;
		expect(chatCloseBtn).not.toBeNull();
		await userEvent.click(chatCloseBtn!);
		await tick();
		expect(topbar.getAttribute('data-chat-open')).toBe('false');
		expect(getComputedStyle(topbarLeft).borderInlineEndWidth).toBe('0px');
		await userEvent.click(chatCloseBtn!);
		await tick();
		expect(topbar.getAttribute('data-chat-open')).toBe('true');

		const skillsNavBtn = Array.from(container.querySelectorAll('nav[aria-label="Project tools"] .ws-tool-row')).find(
			(el) => el.textContent?.trim() === 'Skills',
		) as HTMLButtonElement;
		await userEvent.click(skillsNavBtn);
		await tick();

		expect(container.querySelector('.ws-topbar')).toBeNull();
		const inlineHead = container.querySelector('.ws-inline-head') as HTMLElement | null;
		expect(inlineHead).not.toBeNull();
		expect(container.querySelector('.ws-inline-sub')).toBeNull();
		const skillsHeadings = Array.from(container.querySelectorAll('.ws-inline-panel h2')).filter(
			(h) => h.textContent?.trim() === 'Skills',
		);
		expect(skillsHeadings).toHaveLength(1);
		expect(container.querySelector('.sk-sub')).toBeNull();

		const personalizeNavBtn = Array.from(
			container.querySelectorAll('nav[aria-label="Project tools"] .ws-tool-row'),
		).find((el) => el.textContent?.trim() === 'Personalize') as HTMLButtonElement;
		await userEvent.click(personalizeNavBtn);
		await tick();

		expect(container.querySelector('.ws-topbar')).toBeNull();
		const personalizeHeadings = Array.from(container.querySelectorAll('.ws-inline-panel h2')).filter(
			(h) => h.textContent?.trim() === 'Personalize',
		);
		expect(personalizeHeadings).toHaveLength(1);
		expect(container.querySelector('.pz-sub')).toBeNull();

		await userEvent.click(personalizeNavBtn);
		await tick();
		expect(container.querySelector('.ws-topbar')).not.toBeNull();
	});

	const kasir = (status: 'planning' | 'ready') => {
		const data = makeData({ theme: 'light' });
		const at = '2026-12-18T09:59:00Z';
		return {
			...data,
			project: { ...data.project, status },
			messages: [
				{ id: 'm1', sender: 'user', content: 'Bikin web kasir buat warung kopi', content_blocks: null, content_html: '', created_at: at, my_feedback: null, agent_display_name: null, memory_count: 0 },
				{ id: 'm2', sender: 'assistant', content: 'Siap, ada menu dan keranjang.', content_blocks: null, content_html: '<p>Siap, ada menu dan keranjang.</p>', created_at: at, my_feedback: null, agent_display_name: 'Rena', memory_count: 0 },
			],
		} as unknown as WorkspaceData;
	};

	it.each([
		[1280, 800, false],
		[390, 844, true],
	])('starts the build with one press before the first version, at %i wide', async (width, height, phone) => {
		await page.viewport(width, height);
		setupFetch({ idle: true });
		await render(WorkspacePage, { target: mountTarget(), props: { data: { ...kasir('planning'), phone } as WorkspaceData } });
		const build = page.getByRole('button', { name: 'Build now' });
		await expect.element(build).toBeVisible();
		await build.click();
		await vi.waitFor(() => {
			const sent = (fetchSpy.mock.calls as [RequestInfo | URL, RequestInit?][]).filter(([url, init]) => String(url).endsWith('/messages') && init?.method === 'POST');
			expect(sent).toHaveLength(1);
			expect(JSON.parse(String(sent[0][1]?.body)).text).toMatch(/^@Koda /);
		});
		await expect.element(build).not.toBeInTheDocument();
	});

	it('has no build button once the app has a first version', async () => {
		await page.viewport(1280, 800);
		setupFetch({ idle: true });
		await render(WorkspacePage, { target: mountTarget(), props: { data: kasir('ready') } });
		await expect.element(page.getByText('Siap, ada menu dan keranjang.')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Build now' })).not.toBeInTheDocument();
	});

	const asking = () => {
		const data = kasir('planning');
		const messages = data.messages.map((message, index) =>
			index === 1
				? {
						...message,
						content_blocks: [
							{
								kind: 'questions',
								questions: [
									{ question: 'Siapa yang pakai kasirnya?', helper: 'Ini menentukan perlu akun atau tidak.', options: [{ label: 'Pemilik saja' }, { label: 'Beberapa kasir' }] },
									{ question: 'Bayarnya pakai apa?', options: [{ label: 'Tunai' }, { label: 'QRIS' }], multiple: true },
								],
							},
						],
					}
				: message,
		);
		return { ...data, messages } as unknown as WorkspaceData;
	};
	const sentTexts = () =>
		(fetchSpy.mock.calls as [RequestInfo | URL, RequestInit?][])
			.filter(([url, init]) => String(url).endsWith('/messages') && init?.method === 'POST')
			.map(([, init]) => JSON.parse(String(init?.body)).text as string);

	const screens = [
		['desktop', 1280, 800, false],
		['small phone', 320, 568, true],
	] as const;

	const modelsOf = (label: string) => ({ groups: [{ source: 'nomi', label: 'Nomi', models: [{ key: 'sonnet', label, enabled: true }] }], current: { key: 'sonnet', label } });

	async function ask(width: number, height: number, phone: boolean, { model }: { model?: string } = {}) {
		await page.viewport(width, height);
		setupFetch({ idle: true });
		const target = mountTarget();
		await render(WorkspacePage, { target, props: { data: { ...asking(), phone, ...(model && { models: modelsOf(model) }) } as WorkspaceData } });
		await expect.element(page.getByRole('region', { name: 'Siapa yang pakai kasirnya?' })).toBeVisible();
		return target;
	}

	it.each(screens)('asks inside the message box on a %s and sends the answers together', async (_, width, height, phone) => {
		await ask(width, height, phone);
		const box = page.getByRole('region', { name: 'Siapa yang pakai kasirnya?' }).element().closest('[data-composer]')!;
		expect(box.querySelectorAll('textarea')).toHaveLength(1);
		await expect.element(page.getByText('Waiting for your answers')).toBeVisible();
		await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'Beberapa kasir' }).click();
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).toBeVisible();
		await page.getByRole('button', { name: 'Tunai' }).click();
		await page.getByRole('button', { name: 'QRIS' }).click();
		await page.getByRole('button', { name: 'Send answers' }).click();
		await vi.waitFor(() => expect(sentTexts()).toEqual(['Siapa yang pakai kasirnya? Beberapa kasir\nBayarnya pakai apa? Tunai, QRIS']));
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).not.toBeInTheDocument();
	});

	it.each([...screens, ['tablet', 820, 1180, false]] as const)('keeps every control of the message box inside it, the model picker too, on a %s', async (_, width, height, phone) => {
		await ask(width, height, phone, { model: 'Claude Sonnet 5.6 dengan nama panjang' });
		const box = page.getByRole('region', { name: 'Siapa yang pakai kasirnya?' }).element().closest('[data-nv-composer-inner]')!;
		await expect.element(page.getByRole('button', { name: /Claude Sonnet 5.6/ })).toBeInTheDocument();
		const edge = box.getBoundingClientRect();
		const controls = [...box.querySelectorAll('button')].map((button) => button.getBoundingClientRect());
		for (const control of controls) {
			expect(control.left).toBeGreaterThanOrEqual(edge.left + 8);
			expect(control.right).toBeLessThanOrEqual(edge.right - 8);
		}
		const bar = box.querySelector('.ac-stacked-bar')!;
		const inBar = [...bar.querySelectorAll('button')].map((button) => button.getBoundingClientRect()).sort((a, b) => a.left - b.left);
		inBar.slice(1).forEach((button, index) => expect(button.left).toBeGreaterThanOrEqual(inBar[index].right));
	});

	const inner = () => page.getByRole('region', { name: 'Siapa yang pakai kasirnya?' }).element().closest<HTMLElement>('[data-nv-composer-inner]')!;

	it('fits a phone held sideways, answers still in reach', async () => {
		onTestFinished(initViewport());
		await ask(844, 390, false);
		await vi.waitFor(() => expect(inner().getBoundingClientRect().bottom).toBeLessThanOrEqual(390));
		expect(inner().getBoundingClientRect().top).toBeGreaterThanOrEqual(0);
		expect(page.getByRole('button', { name: 'Pemilik saja' }).element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
	});

	it('makes way for the keyboard on a small phone: the question and the field stay, the answers come back after', async () => {
		onTestFinished(initViewport());
		await ask(320, 568, true);
		const field = page.getByRole('textbox', { name: 'Your answer' });
		(field.element() as HTMLElement).focus();
		await page.viewport(320, 280);
		await vi.waitFor(() => {
			const box = inner().getBoundingClientRect();
			expect(box.bottom).toBeLessThanOrEqual(280);
			expect(inner().querySelector('h3')!.getBoundingClientRect().top).toBeGreaterThan(box.top);
		});
		await page.viewport(320, 568);
		(field.element() as HTMLElement).blur();
		await vi.waitFor(() => expect(inner().querySelector('.qp-scroll')!.getBoundingClientRect().height).toBeGreaterThanOrEqual(88));
	});

	it('has nothing to copy or rate under a reply that only asks', async () => {
		await page.viewport(1280, 800);
		setupFetch({ idle: true });
		const data = asking();
		const messages = data.messages.map((message, index) => (index === 1 ? { ...message, content: 'Siapa yang pakai kasirnya?\n- Pemilik saja\n- Beberapa kasir\n\nBayarnya pakai apa?\n- Tunai\n- QRIS' } : message));
		await render(WorkspacePage, { target: mountTarget(), props: { data: { ...data, messages } as WorkspaceData } });
		await expect.element(page.getByText('Waiting for your answers')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Good reply' })).not.toBeInTheDocument();
	});

	it('builds straight from the questions, with what was answered so far', async () => {
		await ask(1280, 800, false);
		await page.getByRole('button', { name: 'Beberapa kasir' }).click();
		expect(page.getByRole('button', { name: 'Build now' }).elements()).toHaveLength(1);
		await page.getByRole('button', { name: 'Build now' }).click();
		await vi.waitFor(() => expect(sentTexts()).toEqual(['@Koda build it now\nSiapa yang pakai kasirnya? Beberapa kasir']));
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).not.toBeInTheDocument();
	});

	it('takes a typed answer in the same field and keeps the cursor there', async () => {
		await ask(1280, 800, false);
		const field = page.getByRole('textbox', { name: 'Your answer' });
		await userEvent.fill(field, 'Aku dan adikku');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).toBeVisible();
		await expect.element(field).toHaveFocus();
		await userEvent.keyboard('Kasbon{Enter}');
		await vi.waitFor(() => expect(sentTexts()).toEqual(['Siapa yang pakai kasirnya? Aku dan adikku\nBayarnya pakai apa? Kasbon']));
	});

	it('hands a message for someone in the crew over as it is, not as an answer', async () => {
		await ask(1280, 800, false);
		await userEvent.fill(page.getByRole('textbox', { name: 'Your answer' }), '@Koda bikin aja dulu');
		await page.getByRole('button', { name: 'Next', exact: true }).click();
		await vi.waitFor(() => expect(sentTexts()).toEqual(['@Koda bikin aja dulu']));
	});

	it('sets the questions aside for a normal message, and brings them back', async () => {
		await ask(1280, 800, false);
		await page.getByRole('button', { name: 'Beberapa kasir' }).click();
		await page.getByRole('button', { name: 'Answer later' }).click();
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).not.toBeInTheDocument();
		await expect.element(page.getByText('1 question waiting')).toBeVisible();
		await page.getByRole('button', { name: 'Answer', exact: true }).click();
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).toBeVisible();
	});

	it('never opens the keyboard by itself on a phone', async () => {
		await ask(390, 844, true);
		await page.getByRole('button', { name: 'Beberapa kasir' }).click();
		await expect.element(page.getByRole('region', { name: 'Bayarnya pakai apa?' })).toBeVisible();
		expect(document.activeElement?.tagName).not.toBe('TEXTAREA');
	});

	const APP = '<main style="font: 16px sans-serif; padding: 24px"><h1>Kopi Teduh</h1><p>Buka sampai malam</p><button>Bayar</button></main>';

	async function openApp(width: number, height: number, phone: boolean, { clickable = true, role }: { clickable?: boolean; role?: 'viewer' } = {}) {
		await page.viewport(width, height);
		setupFetch({ idle: true });
		const url = URL.createObjectURL(new Blob([`<!doctype html><body>${APP}${clickable ? `<script>${inside}</script>` : ''}</body>`], { type: 'text/html' }));
		onTestFinished(() => URL.revokeObjectURL(url));
		const target = mountTarget();
		const data = { ...kasir('ready'), phone, preview: url } as WorkspaceData;
		if (role) data.deploy = { ...data.deploy!, role };
		await render(WorkspacePage, { target, props: { data } });
		if (phone) {
			await page.getByRole('radio', { name: 'Preview' }).click();
			await page.getByRole('button', { name: 'Preview tools' }).click();
		} else if (width < 841) {
			await page.getByRole('radio', { name: 'Preview' }).click();
		}
		const frame = await vi.waitFor(() => {
			const found = target.querySelector('iframe')!;
			expect(found.contentDocument?.querySelector('button')).toBeTruthy();
			return found;
		});
		return { target, inApp: (selector: string) => frame.contentDocument!.querySelector<HTMLElement>(selector)! };
	}

	const appSizes = [
		['desktop', 1280, 800, false],
		['phone', 390, 844, true],
		['small phone', 320, 568, true],
	] as const;

	it.each(appSizes)('the toolbar is on the page: on a %s', async (_, width, height, phone) => {
		const { target } = await openApp(width, height, phone);
		const toolbar = page.getByRole('toolbar', { name: 'Preview tools' });
		await expect.element(toolbar).toBeVisible();
		for (const name of ['Select', 'Draw', 'Comment']) await expect.element(toolbar.getByRole('button', { name })).toBeVisible();
		expect(target.scrollWidth).toBeLessThanOrEqual(width);
	});

	it.each([
		[390, 844],
		[320, 568],
	])('a phone gives the app the whole screen until the pencil brings the composer (%ix%i)', async (width, height) => {
		const { target } = await openApp(width, height, true);
		const ask = page.getByRole('button', { name: 'Ask Koda for a change…' });
		const toolbar = page.getByRole('toolbar', { name: 'Preview tools' });
		const pencil = page.getByRole('button', { name: 'Preview tools' });
		await expect.element(ask).toBeVisible();
		await expect.element(toolbar).toBeVisible();
		await expect.element(pencil).not.toBeInTheDocument();

		await toolbar.getByRole('button', { name: 'Done' }).click();
		await expect.element(ask).not.toBeInTheDocument();
		await expect.element(toolbar).not.toBeInTheDocument();
		await expect.element(pencil).toHaveFocus();
		const frame = target.querySelector('iframe')!;
		const app = frame.getBoundingClientRect();
		const float = pencil.element().getBoundingClientRect();
		expect(app.bottom).toBe(target.querySelector('[data-nv-root]')!.getBoundingClientRect().bottom);
		expect(app.width).toBe(width);
		expect(Math.min(float.width, float.height)).toBeGreaterThanOrEqual(44);
		expect(document.elementFromPoint(float.left + float.width / 2, float.top + float.height / 2)?.closest('button')).toBe(pencil.element());
		for (let box: Element | null = frame; box && box !== target; box = box.parentElement) expect(getComputedStyle(box).borderRadius, box.className).toBe('0px');

		await page.getByRole('button', { name: 'Toggle console' }).click();
		const dock = await vi.waitFor(() => target.querySelector('.ws-m-console-dock')!.getBoundingClientRect());
		expect(pencil.element().getBoundingClientRect().bottom, 'the pencil stays off the console').toBeLessThanOrEqual(dock.top);
		await page.getByRole('button', { name: 'Toggle console' }).click();

		await pencil.click();
		await toolbar.getByRole('button', { name: 'Select' }).click();
		await expect.element(ask).not.toBeInTheDocument();
		await toolbar.getByRole('button', { name: 'Select' }).click();
		await ask.click();
		await expect.element(page.getByRole('textbox', { name: 'Message' })).toHaveFocus();
		await page.getByRole('radio', { name: 'Preview' }).click();
		await expect.element(pencil).toBeVisible();
		await expect.element(ask).not.toBeInTheDocument();
	});

	it('an element can be taken off again, and what stays goes along with the message', async () => {
		const { inApp } = await openApp(1280, 800, false);
		await page.getByRole('toolbar', { name: 'Preview tools' }).getByRole('button', { name: 'Select' }).click();
		await vi.waitFor(() => expect(inApp('html').style.cursor).toBe('default'));
		inApp('button').click();
		inApp('h1').click();
		await expect.element(page.getByText('Button “Bayar”')).toBeVisible();
		await page.getByRole('button', { name: 'Remove Heading “Kopi Teduh”' }).click();
		await expect.element(page.getByText('Heading “Kopi Teduh”')).not.toBeInTheDocument();
		await page.getByRole('textbox', { name: 'Message' }).fill('Bikin lebih besar');
		await userEvent.keyboard('{Enter}');
		await vi.waitFor(() => expect(sentTexts()).toEqual([expect.stringMatching(/^About Button “Bayar” on \S+:\n\nBikin lebih besar$/)]));
		await expect.element(page.getByText('Button “Bayar”', { exact: true })).not.toBeInTheDocument();
	});

	it('it works on a phone: tap a part, then ask Koda', async () => {
		const { inApp } = await openApp(390, 844, true);
		await page.getByRole('button', { name: 'Select' }).click();
		await expect.element(page.getByText('Click the parts you want to ask about')).toBeVisible();
		await vi.waitFor(() => expect(inApp('html').style.cursor).toBe('default'));
		inApp('button').click();
		await expect.element(page.getByText('1 part selected')).toBeVisible();
		await page.getByRole('button', { name: 'Ask Koda', exact: true }).click();
		await expect.element(page.getByText('Button “Bayar”')).toBeVisible();
		const remove = page.getByRole('button', { name: 'Remove Button “Bayar”' }).element().getBoundingClientRect();
		expect(Math.min(remove.width, remove.height)).toBeGreaterThanOrEqual(44);
	});

	it('a message from another window is ignored', async () => {
		await openApp(1280, 800, false);
		const message = { type: 'nomi:element-selected', key: '9', tag: 'button', kind: 'button', name: 'Palsu', path: '/' };
		window.dispatchEvent(new MessageEvent('message', { data: message, source: window }));
		window.dispatchEvent(new MessageEvent('message', { data: message }));
		await tick();
		await expect.element(page.getByText('Button “Palsu”')).not.toBeInTheDocument();
	});

	it('reads only the comments again when a teammate comments, once they have been opened', async () => {
		projectFeeds.clear();
		await openApp(1280, 800, false);
		await vi.waitFor(() => expect(projectFeeds.size).toBe(1));
		const reads = () => fetchSpy.mock.calls.filter(([url, init]: unknown[]) => String(url).endsWith('/comments') && !(init as RequestInit | undefined)?.method).length;
		const hear = async () => {
			projectFeeds.forEach((listener) => listener('comments.changed'));
			await new Promise((resolve) => setTimeout(resolve, 600));
		};
		invalidated.length = 0;
		await hear();
		expect(reads()).toBe(0);
		await page.getByRole('toolbar', { name: 'Preview tools' }).getByRole('button', { name: 'Comment' }).click();
		await vi.waitFor(() => expect(reads()).toBe(1));
		await hear();
		expect(reads()).toBe(2);
		expect(invalidated).toEqual([]);
	});

	it('leaves a comment where the person clicks', async () => {
		const { inApp } = await openApp(1280, 800, false);
		await page.getByRole('toolbar', { name: 'Preview tools' }).getByRole('button', { name: 'Comment' }).click();
		await vi.waitFor(() => expect(inApp('html').style.cursor).toBe('crosshair'));
		inApp('button').click();
		await page.getByRole('textbox', { name: 'Your comment' }).fill('Warnanya kurang jelas');
		await page.getByRole('button', { name: 'Send', exact: true }).last().click();
		await vi.waitFor(() => {
			const saved = (fetchSpy.mock.calls as [RequestInfo | URL, RequestInit?][]).find(([url, init]) => String(url).endsWith('/comments') && init?.method === 'POST');
			expect(JSON.parse(String(saved?.[1]?.body))).toMatchObject({ body: 'Warnanya kurang jelas', selector: 'main > button' });
		});
	});

	it('gives someone who may only look nothing but comments', async () => {
		await openApp(1280, 800, false, { role: 'viewer' });
		const toolbar = page.getByRole('toolbar', { name: 'Preview tools' });
		await expect.element(toolbar.getByRole('button', { name: 'Comment' })).toBeVisible();
		expect(toolbar.getByRole('button').elements()).toHaveLength(1);
	});
});

describe('a plan in a project Koda builds alone', () => {
	const at = '2026-12-18T10:00:00Z';
	const parts = {
		purpose: 'Mencatat pesanan',
		pages: [{ id: 'p1', name: 'Menu', detail: null, status: 'todo', why: null }],
		data: 'Hanya kamu yang bisa melihat',
		look: null,
		not_included: [],
		assumed: [],
		technical: '',
		existing: null,
	};
	const plan = (id: string, version: number, withParts = true) => ({
		id,
		sender: 'agent',
		content: 'Rencana',
		content_html: '',
		content_blocks: [{ kind: 'plan', plan_id: `plan-${version}`, agent_session_id: 'a1', title: 'Kasir Teduh', version, ...(withParts && { parts }) }],
		created_at: at,
		my_feedback: null,
		agent_display_name: 'Rena',
		memory_count: 0,
	});
	const asked = { ...plan('u1', 0), sender: 'user', content: 'Buat kasir', content_blocks: null, agent_display_name: null };
	let calls: { method: string; path: string; body: Record<string, unknown> | null }[] = [];

	async function planned(cards: ReturnType<typeof plan>[], role = 'admin') {
		await page.viewport(1280, 800);
		calls = [];
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			const method = init?.method ?? 'GET';
			if (method !== 'GET') calls.push({ method, path, body: init?.body ? JSON.parse(String(init.body)) : null });
			if (path.endsWith('/plan/build')) return new Response(JSON.stringify({ turn_job_id: 'j1', user_message_id: 'm9' }), { status: 202 });
			if (path.includes('/agent-plans/')) return new Response(JSON.stringify({ plans: [{ id: 'plan-1', title: 'Kasir Teduh', version: 1, content: '- [ ] Halaman menu', state: 'proposed' }], build: null }), { status: 200 });
			return base(input, init);
		});
		const data = makeData();
		const deploy = data.deploy ? { ...data.deploy, role } : { role };
		await render(WorkspacePage, { target: mountTarget(), props: { data: { ...data, deploy, project: { ...data.project, build_order: 'build_first', chat_mode: 'plan' }, messages: [asked, ...cards] } as unknown as WorkspaceData } });
	}

	it('after the yes it says Build again', async () => {
		await planned([plan('r1', 1)]);
		await expect.element(page.getByText('Plan mode: the app doesn’t change')).toBeVisible();
		await page.getByRole('button', { name: 'Build it now' }).click();
		await vi.waitFor(() => expect(calls.at(-1)).toMatchObject({ method: 'POST', body: { version: 1 } }));
		await expect.element(page.getByText('Plan mode: the app doesn’t change')).not.toBeInTheDocument();
	});

	it('only the newest plan can be built', async () => {
		await planned([plan('r1', 1), plan('r2', 2)]);
		await expect.element(page.getByText('Earlier plan, version 1')).toBeVisible();
		expect(page.getByRole('button', { name: 'Build it now' }).elements()).toHaveLength(1);
	});

	it('someone who may only look sees the plan and no button', async () => {
		await planned([plan('r1', 1)], 'viewer');
		await expect.element(page.getByText('Mencatat pesanan')).toBeVisible();
		expect(page.getByRole('button', { name: 'Build it now' }).elements()).toHaveLength(0);
	});

	it('an old plan without parts still shows its old card', async () => {
		await planned([plan('r1', 1, false)]);
		await expect.element(page.getByText('Halaman menu')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Start plan' })).toBeVisible();
	});
});

describe('the first version is ready, in a project Koda builds alone', () => {
	const at = '2026-12-18T10:00:00Z';
	const said = (id: string, sender: 'user' | 'agent', content: string, blocks: unknown[] | null = null) => ({
		id,
		sender,
		content,
		content_html: `<p>${content}</p>`,
		content_blocks: blocks,
		created_at: at,
		my_feedback: null,
		agent_display_name: sender === 'agent' ? 'Koda' : null,
		memory_count: 0,
	});
	const ready = (problems: string[] = []) => ({ kind: 'build_ready', version: 4, first: true, pages: [{ name: 'Kasir', path: '/kasir' }], left_out: ['Stok bahan'], problems });
	let sent: Record<string, unknown>[] = [];

	async function open(block: Record<string, unknown>) {
		await page.viewport(1280, 800);
		sent = [];
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			if (path.endsWith('/messages') && init?.method === 'POST') {
				const body = JSON.parse(String(init.body));
				sent.push(body);
				return new Response(JSON.stringify({ message: said('m8', 'user', body.text), reply: null, stopped: false, taken: 'now' }), { status: 200 });
			}
			return base(input, init);
		});
		const data = makeData();
		const project = { ...data.project, build_order: 'build_first', chat_mode: 'build' };
		const messages = [said('u1', 'user', 'Buat kasir'), said('r1', 'agent', 'Siap dicoba: Kasir.', [block]), said('r2', 'agent', 'Kasirnya sudah bisa dipakai.')];
		await render(WorkspacePage, { target: mountTarget(), props: { data: { ...data, crew: { ...data.crew, rows: [{ id: 'sora', name: 'Sora', role: 'Designer' }] }, project, messages } as unknown as WorkspaceData } });
	}

	it('one card, then his closing words, and other looks are asked in the chat', async () => {
		await open(ready());
		await expect.element(page.getByRole('heading', { name: 'Ready to try' })).toBeVisible();
		await expect.element(page.getByText('Kasirnya sudah bisa dipakai.')).toBeVisible();
		await expect.element(page.getByText('Siap dicoba: Kasir.')).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'See other looks' }).click();
		await vi.waitFor(() => expect(sent[0]).toMatchObject({ text: '@Sora show me three other looks for this app' }));
	});

	it('something that doesn’t work is tried again with its name', async () => {
		await open(ready(['Laporan belum menghitung kembalian']));
		await page.getByRole('button', { name: 'Try again' }).click();
		await vi.waitFor(() => expect(sent[0]).toMatchObject({ text: 'Try again to fix what doesn’t work yet: Laporan belum menghitung kembalian' }));
	});
});

describe('sharing an app to try', () => {
	const at = '2026-12-18T10:00:00Z';
	const said = (id: string, sender: 'user' | 'agent', content: string, blocks: unknown[] | null = null) => ({ id, sender, content, content_html: `<p>${content}</p>`, content_blocks: blocks, created_at: at, my_feedback: null, agent_display_name: sender === 'agent' ? 'Koda' : null, memory_count: 0 });
	const link = { id: 's1', url: 'https://ab12.cobain.app/', created_at: at, expires_at: '2027-01-01T10:00:00Z' };
	const messages = [said('u1', 'user', 'Buat kasir'), said('r1', 'agent', 'Siap dicoba.', [{ kind: 'build_ready', version: 4, first: true, pages: [{ name: 'Kasir', path: '/kasir' }], left_out: [], problems: [] }]), said('r2', 'agent', 'Kasirnya sudah bisa dipakai.')];
	let asked: string[] = [];

	async function open({ role = 'admin', available = true } = {}) {
		await page.viewport(1280, 800);
		asked = [];
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			if (!path.endsWith('/preview-shares')) return base(input, init);
			asked.push(init?.method ?? 'GET');
			return new Response(JSON.stringify(init?.method === 'POST' ? link : { available, shares: [], closed_by: null }), { status: 200 });
		});
		vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue();
		const data = makeData({ liveUrl: null });
		const target = mountTarget();
		await render(WorkspacePage, { target, props: { data: { ...data, sandbox: true, deploy: { ...data.deploy, role }, project: { ...data.project, build_order: 'build_first', chat_mode: 'build' }, messages } as unknown as WorkspaceData } });
		await expect.element(page.getByText('Kasirnya sudah bisa dipakai.')).toBeVisible();
		return () => [...target.querySelectorAll<HTMLElement>('[data-card] [data-actions] button, .pb-share-btn')].filter((one) => one.textContent?.trim() === 'Share' || one.ariaLabel === 'Share');
	}

	it('the ready card shares it with one click', async () => {
		const ways = await open();
		await vi.waitFor(() => expect(ways()).toHaveLength(2));
		ways()[0].click();
		await expect.element(page.getByRole('textbox', { name: 'Link to your app' })).toHaveValue(link.url);
		expect(asked).toEqual(['GET', 'POST']);
	});

	it('a viewer doesn’t get the button', async () => {
		const ways = await open({ role: 'viewer' });
		expect(ways()).toEqual([]);
		expect(asked).toEqual([]);
	});

	it('nothing to share, no button', async () => {
		const ways = await open({ available: false });
		await vi.waitFor(() => expect(asked).toEqual(['GET']));
		expect(ways()).toEqual([]);
	});
});

describe('publishing on one screen', () => {
	const check = { ready: true, items: [{ id: 'tables_locked', ok: true, detail: null }], data: { first_publish: true, tables: [{ name: 'menu', rows: 24, suggested: true, cannot: null, needs: [] }] } };
	let sent: unknown[] = [];

	async function open(answer: { status: number; body: unknown }) {
		await page.viewport(1280, 800);
		sent = [];
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			if (path.endsWith('/deploy/check')) return new Response(JSON.stringify(check), { status: 200 });
			if (!path.endsWith('/deploy') || init?.method !== 'POST') return base(input, init);
			sent.push(JSON.parse(String(init.body)));
			return new Response(JSON.stringify(answer.body), { status: answer.status });
		});
		await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ unpublishedChanges: 2 }) } });
		await page.getByRole('banner').getByRole('button', { name: /^Publish/ }).click();
		const dialog = page.getByRole('dialog', { name: 'Publish warung-kopi-menu' });
		await expect.element(dialog.getByRole('checkbox', { name: 'menu' })).toBeChecked();
		await dialog.getByRole('button', { name: 'Publish', exact: true }).click();
		return dialog;
	}

	it('checks, brings the ticked data along and closes when it has started', async () => {
		const dialog = await open({ status: 202, body: { id: 'x', status: 'running' } });
		await expect.element(dialog).not.toBeInTheDocument();
		expect(sent).toEqual([{ data_tables: ['menu'] }]);
	});

	it('moves to the next step as soon as the publish says so', async () => {
		await page.viewport(1280, 800);
		stepFeeds.clear();
		setupFetch({ idle: true });
		const running = { id: 'pub-2', version: 2, environment: 'production', status: 'running', step: 'cloud_run_secrets', is_live: false, can_roll_back: false, rollback_of_version: null, created_at: new Date().toISOString(), finished_at: null, created_by: 'Mario', started_by_agent: null, error: null, failure: null };
		await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ publishes: [running] }) } });
		await page.getByRole('banner').getByRole('button', { name: /Publishing/ }).click();
		const dialog = page.getByRole('dialog', { name: 'Publish warung-kopi-menu' });
		const now = () => dialog.element().querySelector('[data-status="current"]')?.textContent ?? '';
		await vi.waitFor(() => expect(now()).toContain('Connecting secrets'));
		stepFeeds.forEach((tell) => tell('another-publish', 'image'));
		stepFeeds.forEach((tell) => tell('pub-2', 'build'));
		await vi.waitFor(() => expect(now()).toContain('Building your app'));
	});

	it('stays open when it isn’t safe', async () => {
		const unsafe = { ...check, ready: false, items: [{ id: 'tables_locked', ok: false, detail: 'Anyone can read the orders table' }] };
		const dialog = await open({ status: 409, body: { error: 'check_failed', check: unsafe, fixing: true } });
		await expect.element(dialog.getByText(/Koda is fixing it/)).toBeVisible();
	});
});

describe('going back, in a project Koda builds alone', () => {
	const at = '2026-12-18T10:00:00Z';
	const said = (id: string, sender: 'user' | 'agent', content: string, extra: Record<string, unknown> = {}) => ({
		id,
		sender,
		content,
		content_html: `<p>${content}</p>`,
		content_blocks: null,
		created_at: at,
		my_feedback: null,
		agent_display_name: sender === 'agent' ? 'Koda' : null,
		memory_count: 0,
		...extra,
	});
	const wentBack = { kind: 'went_back', user_id: 'u-ana', name: 'Ana', version: 13, restored_from: 11, before: 12, made_for: null, database: [] };
	let restored: string[] = [];

	async function open({ messages, version = 12, order = 'build_first' }: { messages: unknown[]; version?: number; order?: string }) {
		await page.viewport(1280, 800);
		restored = [];
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			if (path.endsWith('/restore')) {
				restored.push(path);
				return new Response(null, { status: 204 });
			}
			if (/\/versions(\?|$)/.test(path)) return new Response(JSON.stringify({ current: version, has_more: false, versions: [{ version: 12, by: { name: null, agent: 'Koda' }, at, summary: 'Tambah laporan', files: 20, restorable: true, restored_from: null, current: true }, { version: 11, by: { name: null, agent: 'Koda' }, at, summary: 'Buat kasir', files: 18, restorable: true, restored_from: null, current: false }] }), { status: 200 });
			return base(input, init);
		});
		const data = makeData();
		await render(WorkspacePage, { target: mountTarget(), props: { data: { ...data, project: { ...data.project, version, build_order: order, chat_mode: 'build' }, messages } as unknown as WorkspaceData } });
	}

	const back = () => page.getByRole('button', { name: 'Back to before this' });

	it('goes back to before this change, not to it', async () => {
		await open({ messages: [said('u1', 'user', 'Tambah laporan'), said('r1', 'agent', 'Laporannya sudah ada.', { project_version: 12 })] });
		await back().click();
		await page.getByRole('button', { name: 'Go back', exact: true }).click();
		await vi.waitFor(() => expect(restored).toEqual(['/projects/p1/versions/11/restore']));
	});

	it('a message that changed nothing has no button', async () => {
		await open({ messages: [said('u1', 'user', 'Jam bukanya?'), said('r1', 'agent', 'Jam delapan.')] });
		await expect.element(page.getByText('Jam delapan.')).toBeVisible();
		await expect.element(back()).not.toBeInTheDocument();
	});

	it('going back can be undone', async () => {
		await open({ version: 13, messages: [said('u1', 'user', 'Tambah laporan'), said('r1', 'agent', 'Laporannya sudah ada.', { project_version: 12 }), said('n1', 'agent', 'Ana took the app back to version 11', { agent_display_name: null, content_blocks: [wentBack] })] });
		await expect.element(page.getByText('Ana took the app back to version 11')).toBeVisible();
		await expect.element(back()).not.toBeInTheDocument();
		await page.getByRole('button', { name: 'Use version 12 again' }).click();
		await vi.waitFor(() => expect(restored).toEqual(['/projects/p1/versions/12/restore']));
	});

	it('an older version is picked from the list', async () => {
		await open({ messages: [said('u1', 'user', 'Tambah laporan'), said('r1', 'agent', 'Laporannya sudah ada.', { project_version: 12 })] });
		await back().click();
		await page.getByRole('button', { name: 'All versions' }).click();
		await page.getByRole('button', { name: 'Use this version: Buat kasir' }).click();
		await vi.waitFor(() => expect(restored).toEqual(['/projects/p1/versions/11/restore']));
		await expect.element(page.getByRole('dialog', { name: 'All versions' })).not.toBeInTheDocument();
	});

	it('stays as it was in a project that still works the old way', async () => {
		await open({ order: 'relay', messages: [said('u1', 'user', 'Tambah laporan'), said('r1', 'agent', 'Laporannya sudah ada.', { project_version: 12 })] });
		await expect.element(page.getByText('Laporannya sudah ada.')).toBeVisible();
		await expect.element(back()).not.toBeInTheDocument();
	});
});

describe('when something isn’t right, in a project Koda builds alone', () => {
	const at = '2026-12-18T10:00:00Z';
	const said = (id: string, sender: 'user' | 'agent', content: string, blocks: unknown[] | null = null) => ({
		id,
		sender,
		content,
		content_html: `<p>${content}</p>`,
		content_blocks: blocks,
		created_at: at,
		my_feedback: null,
		agent_display_name: sender === 'agent' ? 'Koda' : null,
		memory_count: 0,
	});
	const mine = { id: 'job-u1', message_id: 'u1', text: 'Buat kasir', who: 'Mario Prasetyo', mine: true, state: 'next', when: 'after', created_at: at };
	let line: Record<string, unknown> = {};
	let sent: Record<string, unknown>[] = [];
	let looked = 0;
	let atWork = false;

	async function open({ messages = [said('u1', 'user', 'Buat kasir')], queue = {}, working = false, askLater = null, crew, awaySince = null }: { messages?: unknown[]; queue?: Record<string, unknown>; working?: boolean; askLater?: unknown; crew?: unknown[]; awaySince?: string | null } = {}) {
		await page.viewport(1280, 800);
		chatFeeds.length = 0;
		sent = [];
		looked = 0;
		atWork = working;
		line = { asks: [], ahead: null, fixing: null, ...queue };
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			if (path.endsWith('/agent-status') && atWork) return new Response(JSON.stringify({ agent_session_id: 'a1', agent_type: 'coding', current_phase: 'thinking', current_phase_detail: null }), { status: 200 });
			if (path.endsWith('/queue')) {
				looked += 1;
				return new Response(JSON.stringify(line), { status: 200 });
			}
			if (path.endsWith('/messages') && init?.method === 'POST') {
				const body = JSON.parse(String(init.body));
				sent.push(body);
				return new Response(JSON.stringify({ message: said(`s${sent.length}`, 'user', body.text), reply: null, stopped: body.text === 'stop', taken: 'now' }), { status: 200 });
			}
			return base(input, init);
		});
		const data = makeData();
		const target = mountTarget();
		await render(WorkspacePage, { target, props: { data: { ...data, project: { ...data.project, build_order: 'build_first', chat_mode: 'build', away_since: awaySince }, messages, askLater, ...(crew && { crew: { ...data.crew, rows: crew } }) } as unknown as WorkspaceData } });
		await vi.waitFor(() => expect(chatFeeds.length).toBeGreaterThan(0));
		return target;
	}

	const changed = () => chatFeeds.at(-1)!.event({ kind: 'QueueChanged' } as never);

	it('his own mistake is one line, without the error and without using the allowance', async () => {
		await open({ queue: { fixing: { free: true } } });
		await expect.element(page.getByText('Something isn’t right yet, Koda is fixing it')).toBeVisible();
		await expect.element(page.getByText('This doesn’t use your allowance')).toBeVisible();
		line = { ...line, fixing: { free: false } };
		changed();
		await expect.element(page.getByText('This doesn’t use your allowance')).not.toBeInTheDocument();
		line = { ...line, fixing: null };
		changed();
		await expect.element(page.getByText('Something isn’t right yet, Koda is fixing it')).not.toBeInTheDocument();
	});

	it('the number in line only goes down or away', async () => {
		await open({ queue: { asks: [mine], ahead: 2 } });
		await expect.element(page.getByText('You’re number 3 in line')).toBeVisible();
		line = { ...line, ahead: 5 };
		const before = looked;
		changed();
		await vi.waitFor(() => expect(looked).toBeGreaterThan(before));
		await expect.element(page.getByText('You’re number 3 in line')).toBeVisible();
		line = { ...line, ahead: 1 };
		changed();
		await expect.element(page.getByText('You’re number 2 in line')).toBeVisible();
		line = { ...line, ahead: 0 };
		changed();
		await expect.element(page.getByText(/number \d in line/)).not.toBeInTheDocument();
		line = { ...line, ahead: 3 };
		changed();
		await vi.waitFor(() => expect(looked).toBeGreaterThan(before + 3));
		await expect.element(page.getByText(/number \d in line/)).not.toBeInTheDocument();
	});

	it('asks who the person is only when Koda rests, and keeps their place when he starts again', async () => {
		const role = page.getByRole('button', { name: 'Answer', exact: true });
		await open({ askLater: { role: null, businessType: null, heardFrom: null }, queue: { asks: [mine] } });
		await vi.waitFor(() => expect(looked).toBeGreaterThan(0));
		await expect.element(role).not.toBeInTheDocument();
		line = { ...line, asks: [] };
		changed();
		await expect.element(role).toBeVisible();
		await role.click();
		await page.getByRole('button', { name: 'Freelancer' }).click();
		const business = page.getByRole('heading', { name: 'What kind of business is it?' });
		await expect.element(business).toBeVisible();
		line = { ...line, asks: [mine] };
		changed();
		await expect.element(business).not.toBeInTheDocument();
		line = { ...line, asks: [] };
		changed();
		await expect.element(business).toBeVisible();
	});

	it('a build that ended while away shows its ready card, with one line that steps aside when work starts', async () => {
		const done = said('a1', 'agent', 'Kasirmu siap.', [{ kind: 'build_ready', version: 1, first: true, pages: [{ name: 'Kasir', path: '/' }], left_out: [], problems: [] }]);
		await open({ messages: [said('u1', 'user', 'Buat kasir'), done], awaySince: '2020-01-01T00:00:00Z' });
		const news = page.getByText('While you were away, your app got its first version.');
		await expect.element(page.getByRole('heading', { name: 'Ready to try' })).toBeVisible();
		await expect.element(news).toBeVisible();
		line = { ...line, asks: [mine] };
		changed();
		await expect.element(news).not.toBeInTheDocument();
		line = { ...line, asks: [] };
		const before = looked;
		changed();
		await vi.waitFor(() => expect(looked).toBeGreaterThan(before));
		await expect.element(news).not.toBeInTheDocument();
	});

	it('after three failed tries the Nomi team is one click away, with the project along', async () => {
		const stopped = (id: string) => said(id, 'agent', 'Koda stopped.', [{ kind: 'run_failed', reason: 'other', retry: { message_id: 'u1' } }]);
		const help = page.getByRole('link', { name: 'Ask the Nomi team for help' });
		await open({ messages: [said('u1', 'user', 'Buat kasir'), stopped('a1'), said('u2', 'user', 'Lagi'), stopped('a2'), said('u3', 'user', 'Lagi'), stopped('a3')] });
		await expect.element(help).toHaveAttribute('href', '/settings/help');
		(help.element() as HTMLElement).addEventListener('click', (event) => event.preventDefault());
		await help.click();
		expect(helpDraft.take().project).toEqual({ id: makeData().project.id, name: makeData().project.name });
	});

	it('offers only the builders and your own agents after an @', async () => {
		await open({ crew: ['nomi', 'koda', 'sora', 'iris', 'rena', 'dana'].map((agent) => ({ agent, name: agent[0].toUpperCase() + agent.slice(1), role: 'Helps' })).concat([{ look: 'tara', agentType: 'a1', isOwn: true, name: 'Oda', role: 'Writes' } as never, { look: 'tara', agentType: 'a2', name: 'Shared', role: 'Writes' } as never]) });
		await page.getByRole('textbox').first().fill('@');
		await expect.element(page.getByRole('option', { name: /Koda/ })).toBeVisible();
		const names = page.getByRole('option').elements().map((option) => /Nomi|Koda|Sora|Iris|Rena|Dana|Oda|Shared/.exec(option.textContent ?? '')?.[0]);
		expect(names).toEqual(['Nomi', 'Koda', 'Sora', 'Iris', 'Rena', 'Oda']);
	});

	it('used up never hides the app, and says the work is kept', async () => {
		const target = await open({ messages: [said('u1', 'user', 'Tambah laporan'), said('r1', 'agent', 'You’ve used this month’s allowance on Nomi’s models.', [{ kind: 'quota_notice' }])] });
		await expect.element(page.getByText(/Your work is saved, and the app still opens as it is now/)).toBeVisible();
		expect(target.querySelector('.pvs-root')).not.toBeNull();
	});

	it('stopped keeps what is finished, and goes on from there', async () => {
		await open({ working: true });
		chatFeeds.at(-1)!.event({ kind: 'AgentPhaseChanged', agent_session_id: 'a1', agent_display_name: 'Koda', turn_job_id: 'job-u1', phase: 'thinking', detail: null, subject: null } as never);
		await page.getByRole('button', { name: 'Stop reply' }).click();
		atWork = false;
		await expect.element(page.getByText('Stopped. What was finished stays.')).toBeVisible();
		await page.getByRole('button', { name: 'Continue' }).click();
		await vi.waitFor(() => expect(sent.at(-1)).toMatchObject({ text: 'Pick up where you left off' }));
		await expect.element(page.getByText('Stopped. What was finished stays.')).not.toBeInTheDocument();
	});
});

describe('writing while Koda works, in a project Koda builds alone', () => {
	type Ask = { id: string; message_id: string; text: string; who: string; mine: boolean; state: string; when: string; created_at: string };
	const at = '2026-12-18T10:00:00Z';
	const message = (id: string, text: string) => ({ id, sender: 'user', content: text, content_html: '', content_blocks: null, created_at: at, my_feedback: null, agent_display_name: null, memory_count: 0 });
	const ask = (id: string, text: string, state: string, when = 'next'): Ask => ({ id: `job-${id}`, message_id: id, text, who: 'Mario Prasetyo', mine: true, state, when, created_at: at });
	let line: Ask[] = [];
	let calls: { method: string; path: string; body: Record<string, unknown> | null }[] = [];

	const tell = (event: Record<string, unknown>) => chatFeeds.at(-1)!.event(event as never);

	async function building(phone = false, mode: 'build' | 'plan' = 'build') {
		await page.viewport(phone ? 390 : 1280, phone ? 844 : 800);
		chatFeeds.length = 0;
		calls = [];
		line = [ask('m1', 'Buat kasir', 'running')];
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			const method = init?.method ?? 'GET';
			if (method !== 'GET') calls.push({ method, path, body: init?.body ? JSON.parse(String(init.body)) : null });
			if (path.endsWith('/agent-status')) return new Response(JSON.stringify({ agent_session_id: 'a1', agent_type: 'coding', current_phase: 'thinking', current_phase_detail: null }), { status: 200 });
			if (path.endsWith('/messages') && method === 'POST') {
				const sent = JSON.parse(String(init?.body)) as { text: string; when?: string };
				const id = `m${line.length + 1}`;
				line = [...line, ask(id, sent.text, line.length === 1 ? 'next' : 'queued', sent.when)];
				return new Response(JSON.stringify({ message: message(id, sent.text), reply: null, stopped: false, taken: sent.when }), { status: 200 });
			}
			if (path.includes('/queue')) {
				const job = path.split('/queue/')[1];
				if (method === 'DELETE') line = line.filter((one) => one.id !== job);
				if (method === 'POST') line = line.map((one) => (one.id === job ? { ...one, when: 'next' } : one));
				return new Response(JSON.stringify({ asks: line, ahead: null }), { status: 200 });
			}
			return base(input, init);
		});
		const data = makeData({ phone });
		const project = { ...data.project, build_order: 'build_first', chat_mode: mode };
		const target = mountTarget();
		await render(WorkspacePage, { target, props: { data: { ...data, project, messages: [message('m1', 'Buat kasir')] } as unknown as WorkspaceData } });
		await vi.waitFor(() => expect(chatFeeds.length).toBeGreaterThan(0));
		tell({ kind: 'AgentPhaseChanged', agent_session_id: 'a1', agent_display_name: 'Koda', turn_job_id: 'job-m1', phase: 'thinking', detail: null, subject: null });
		tell({ kind: 'Delta', turn_job_id: 'job-m1', agent_session_id: 'a1', event: { ThinkingDelta: { index: 0, text: 'Halaman kasir dulu' } } });
		await expect.element(page.getByRole('button', { name: 'Stop reply' })).toBeVisible();
		return target;
	}

	const box = () => page.getByRole('textbox', { name: 'Message' });
	const sent = () => calls.filter((call) => call.path.endsWith('/messages')).map((call) => call.body);

	it.each([['desktop', false], ['phone', true]] as const)('waits for the next step and can be taken back, words and all, on a %s', async (_, phone) => {
		await building(phone);
		await box().fill('Tombolnya merah');
		await page.getByRole('button', { name: 'Send', exact: true }).click();
		await expect.element(page.getByText('Koda picks this up in the next step')).toBeVisible();
		expect(sent()).toEqual([{ text: 'Tombolnya merah', when: 'next', mode: 'build' }]);
		await page.getByRole('button', { name: 'Take back' }).click();
		await expect.element(page.getByText('Koda picks this up in the next step')).not.toBeInTheDocument();
		await expect.element(box()).toHaveValue('Tombolnya merah');
		expect(calls.at(-1)).toMatchObject({ method: 'DELETE', path: '/projects/p1/queue/job-m2' });
		await expect.element(page.getByRole('button', { name: 'Stop reply' })).toBeVisible();
	});

	it('says once that Koda has it', async () => {
		const target = await building();
		await box().fill('Tombolnya merah');
		await userEvent.keyboard('{Enter}');
		await expect.element(page.getByText('Koda picks this up in the next step')).toBeVisible();
		line = [line[0]];
		tell({ kind: 'QueueChanged' });
		await expect.element(page.getByText('Koda has this now')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Take back' })).not.toBeInTheDocument();
		expect(target.textContent!.split('Koda has this now')).toHaveLength(2);
	});

	it('keeps one for later above the box, and lets it go sooner', async () => {
		await building();
		await box().fill('Tambah laporan');
		await page.getByRole('button', { name: 'When Koda picks it up' }).click();
		await page.getByRole('menuitem', { name: 'After this' }).click();
		await expect.element(page.getByText('Waits until this work is finished')).toBeVisible();
		await page.getByRole('button', { name: 'Do it now' }).click();
		await expect.element(page.getByText('Koda picks this up in the next step')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Do it now' })).not.toBeInTheDocument();
		expect(calls.at(-1)).toMatchObject({ method: 'POST', path: '/projects/p1/queue/job-m2' });
	});

	it('opens in its own way of working, sends it along, and goes back to Build after the yes', async () => {
		await building(false, 'plan');
		await expect.element(page.getByText('Plan mode: the app doesn’t change')).toBeVisible();
		await box().fill('Rencanakan stok');
		await userEvent.keyboard('{Enter}');
		await vi.waitFor(() => expect(sent()).toEqual([{ text: 'Rencanakan stok', when: 'after', mode: 'plan' }]));
		await page.getByRole('button', { name: 'How Koda works on it' }).click();
		await page.getByRole('menuitemradio', { name: 'Build' }).click();
		await expect.element(page.getByText('Plan mode: the app doesn’t change')).not.toBeInTheDocument();
		await box().fill('Tombolnya merah');
		await userEvent.keyboard('{Enter}');
		await vi.waitFor(() => expect(sent().at(-1)).toEqual({ text: 'Tombolnya merah', when: 'next', mode: 'build' }));
	});
});

describe('on a phone and a tablet, in a project Koda builds alone', () => {
	const live = 'https://kopi-teduh.apps.nomi.build';

	async function open(width: number, height: number, { liveUrl = live, order = 'build_first', working = false }: { liveUrl?: string | null; order?: string; working?: boolean } = {}) {
		await page.viewport(width, height);
		chatFeeds.length = 0;
		setupFetch({ idle: true });
		const base = fetchSpy.getMockImplementation()!;
		fetchSpy.mockImplementation(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = String(input instanceof Request ? input.url : input);
			if (path.endsWith('/agent-status') && working) return new Response(JSON.stringify({ agent_session_id: 'a1', agent_type: 'coding', current_phase: 'thinking', current_phase_detail: null }), { status: 200 });
			return base(input, init);
		});
		const data = makeData({ phone: width <= 768, liveUrl, preview: null });
		const target = mountTarget();
		await render(WorkspacePage, { target, props: { data: { ...data, project: { ...data.project, build_order: order, chat_mode: 'build' } } as unknown as WorkspaceData } });
		await vi.waitFor(() => expect(chatFeeds.length).toBeGreaterThan(0));
		if (width <= 768) await page.getByRole('radio', { name: 'Chat' }).click();
		return target;
	}

	const rect = (element: Element) => element.getBoundingClientRect();

	it('a small live picture of the app sits above the box, and opens without loading again', async () => {
		const target = await open(390, 844);
		const peek = page.getByRole('button', { name: 'See the app' });
		await expect.element(peek).toBeVisible();
		const app = target.querySelector('iframe')!;
		app.dataset.kept = 'yes';
		await vi.waitFor(() => expect(rect(app).width).toBeLessThan(120));
		const box = target.querySelector('[data-composer]')!;
		expect(rect(peek.element()).bottom).toBeLessThanOrEqual(rect(box).top + 1);
		expect(rect(app).top).toBeGreaterThanOrEqual(rect(peek.element()).top);

		await peek.click();
		await expect.element(page.getByRole('radio', { name: 'Preview' })).toBeChecked();
		await expect.element(peek).not.toBeInTheDocument();
		await vi.waitFor(() => expect(rect(target.querySelector('iframe')!).width).toBeGreaterThan(300));
		expect(target.querySelector('iframe')!.dataset.kept).toBe('yes');

		await page.getByRole('radio', { name: 'Chat' }).click();
		await expect.element(peek).toBeVisible();
		expect(target.querySelector('iframe')!.dataset.kept).toBe('yes');
	});

	it('nothing to look at yet means no picture', async () => {
		await open(390, 844, { liveUrl: null });
		await expect.element(page.getByRole('radio', { name: 'Chat' })).toBeVisible();
		expect(page.getByRole('button', { name: 'See the app' }).elements()).toHaveLength(0);
	});

	it.each([
		['Android', async () => page.viewport(390, 420)],
		['an iPhone', async () => {
			vi.spyOn(window.visualViewport!, 'height', 'get').mockReturnValue(420);
			window.visualViewport!.dispatchEvent(new Event('resize'));
		}],
	])('the keyboard never covers the box or Stop on %s', async (_, openKeyboard) => {
		const target = await open(390, 844, { working: true });
		chatFeeds.at(-1)!.event({ kind: 'AgentPhaseChanged', agent_session_id: 'a1', agent_display_name: 'Koda', turn_job_id: 'job-u1', phase: 'thinking', detail: null, subject: null } as never);
		const stop = page.getByRole('button', { name: 'Stop reply' });
		await expect.element(stop).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Stop all' })).not.toBeInTheDocument();
		const forget = initViewport();
		try {
			await openKeyboard();
			await expect.element(page.getByRole('button', { name: 'See the app' })).not.toBeInTheDocument();
			await vi.waitFor(() => expect(rect(target.querySelector('[data-composer]')!).bottom).toBeLessThanOrEqual(420));
			expect(rect(stop.element()).bottom).toBeLessThanOrEqual(420);
			expect(rect(stop.element()).top).toBeGreaterThanOrEqual(0);
		} finally {
			forget();
			vi.restoreAllMocks();
			document.documentElement.style.removeProperty('--viewport-height');
		}
	});

	it('from 820 wide the chat and the app stand side by side, with a line that moves', async () => {
		const target = await open(820, 1180);
		const line = page.getByRole('separator', { name: 'Resize chat' });
		await expect.element(line).toBeVisible();
		await expect.element(page.getByRole('radiogroup', { name: 'Workspace pane' })).not.toBeInTheDocument();
		const app = target.querySelector('iframe')!;
		expect(rect(app).width).toBeGreaterThan(300);
		const before = rect(app).left;
		(line.element() as HTMLElement).focus();
		line.element().dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', shiftKey: true, bubbles: true }));
		await vi.waitFor(() => expect(rect(app).left).toBeGreaterThan(before));
		const header = page.getByRole('banner').element();
		for (const button of header.querySelectorAll('button')) if (rect(button).width > 0) expect(rect(button).right).toBeLessThanOrEqual(rect(header).right + 1);
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
	});

	it('narrower than that keeps one at a time', async () => {
		await open(800, 1100);
		await expect.element(page.getByRole('radiogroup', { name: 'Workspace pane' })).toBeVisible();
	});
});

describe('Build pages', () => {
	const open = async (width: number, name: string | RegExp, overrides?: Parameters<typeof setupFetch>[0]) => {
		await page.viewport(width, 900);
		setupFetch(overrides);
		const { container } = await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ theme: 'dark' }) } });
		const tools = page.getByRole('navigation', { name: 'Project tools' });
		await tools.getByRole('button', { name }).click();
		return { container, tools };
	};
	const box = (el: Element | null) => (el as HTMLElement).getBoundingClientRect();
	const audited = { latest: { id: 'run-1', audit_type: 'quick', created_at: '2026-12-18T10:00:00Z', code_version: 1, published_version: null, performance_score: 90, accessibility_score: 90, best_practices_score: 90, seo_score: 90, checks_passed: 1, checks_total: 1, checks: [] }, history: [], autopilot: { audit_frequency: 'off', auto_fix_mode: 'off' } };

	it('have no header bar: a large title over one centred column', async () => {
		const { container } = await open(1920, /^Issues/);
		const head = container.querySelector('.ws-inline-head') as HTMLElement;
		const body = container.querySelector('.ws-inline-body') as HTMLElement;
		const panel = box(container.querySelector('.ws-inline-panel'));
		expect(getComputedStyle(head).borderBottomWidth).toBe('0px');
		expect(getComputedStyle(container.querySelector('.ws-inline-title')!).fontSize).toBe('24px');
		expect(container.querySelector('.ws-inline-title')!.parentElement!.querySelector(':scope > span')).toBeNull();
		const content = box(body.firstElementChild);
		expect(Math.round(content.width)).toBe(1080);
		expect(Math.abs(content.left - panel.left - (panel.right - content.right))).toBeLessThanOrEqual(1);
		expect(Math.round(box(container.querySelector('.ws-inline-title')).left)).toBe(Math.round(content.left));
		expect(getComputedStyle(container.querySelector('.ws-inline-close')!).display).toBe('none');
	});

	it('are titled as the menu names them', async () => {
		const { container, tools } = await open(1440, /^Issues/, { down: true });
		const names = Array.from(container.querySelectorAll('nav[aria-label="Project tools"] .ws-tool-row')).map((row) => row.querySelector('span')!.textContent!.trim());
		const pages = names.filter((name) => !['Preview', 'Code', 'Design', 'Console', 'Issues'].includes(name));
		expect(pages).toEqual(expect.arrayContaining(['Team & Access', 'App Settings', 'Showcase']));
		for (const name of pages) {
			await tools.getByRole('button', { name: new RegExp(`^${name}`) }).click();
			await expect.element(page.getByRole('region', { name, exact: true }).getByRole('heading', { level: 2, name, exact: true }).first()).toBeVisible();
		}
	});

	it('keep a way back and to the menu on a tablet', async () => {
		await page.viewport(900, 900);
		setupFetch();
		const { container } = await render(WorkspacePage, { target: mountTarget(), props: { data: makeData({ theme: 'dark' }) } });
		await page.getByRole('button', { name: 'Workspace tools' }).click();
		await page.getByRole('navigation', { name: 'Project tools' }).getByRole('button', { name: /^Issues/ }).click();
		await expect.element(page.getByRole('region', { name: 'Issues' }).getByRole('button', { name: 'Workspace tools' })).toBeVisible();
		await page.getByRole('region', { name: 'Issues' }).getByRole('button', { name: 'Close' }).click();
		await expect.poll(() => container.querySelector('.ws-inline-panel')).toBeNull();
	});

	it('Branding shows what is saved', async () => {
		await open(1440, 'Branding', {
			branding: { title: 'Warung Kopi Bu Siti', description: null, og_title: null, og_description: null, og_image_url: null, twitter_card: 'summary', favicon_url: null, branding_theme: 'dark', branding_accent: '#16a34a', show_nomi_badge: true, can_hide_badge: false, plan_slug: 'free', plan_name: 'Free' },
		});
		await expect.element(page.getByRole('textbox', { name: /tab title/i })).toHaveValue('Warung Kopi Bu Siti');
	});

	it('SEO has Run audit beside its title once there is an audit, and only in the empty message before that', async () => {
		const { container } = await open(1440, 'SEO', { seoAudit: { ...audited, latest: null } });
		await expect.element(page.getByText('No audits run yet')).toBeVisible();
		expect(page.getByRole('button', { name: 'Run audit' }).all()).toHaveLength(1);
		expect(container.querySelector('.ws-inline-head')!.textContent).not.toContain('Run audit');
	});

	it('SEO runs an audit from beside its title', async () => {
		const { container } = await open(1440, 'SEO', { seoAudit: audited });
		await expect.poll(() => container.querySelector('.ws-inline-head')!.textContent).toContain('Run audit');
		await page.getByRole('button', { name: 'Run audit' }).click();
		await expect.poll(() => fetchSpy.mock.calls.some(([url]: unknown[]) => String(url).includes('/seo/audit/run'))).toBe(true);
	});

	it('Skills adds one from beside its title', async () => {
		const skill = { id: 's1', name: 'QRIS Checkout Guard', description: 'Checks QRIS', target_agent: 'koda', instructions: 'Check', enabled: true, updated_at: '2026-12-18T10:00:00Z' };
		const { container } = await open(1440, 'Skills', { skills: [skill] });
		await expect.poll(() => container.querySelector('.ws-inline-head')!.textContent).toContain('Add skill');
		await page.getByRole('button', { name: 'Add skill' }).click();
		await expect.element(page.getByRole('textbox', { name: 'Skill name' })).toBeVisible();
	});

	it('Files & Media makes a folder from beside its title, and offers Upload there once there are files', async () => {
		const item = { id: 'f1', name: 'kopi-hero.png', folder: '', is_folder: false, category: 'image', content_type: 'image/png', size_bytes: 2048, public_url: null, created_at: '2026-12-18T10:00:00Z' };
		const { container } = await open(1440, 'Files & Media', { media: { folder: '', items: [item], total_bytes: 2048, count: 1 } });
		await expect.poll(() => container.querySelector('.ws-inline-head')!.textContent).toContain('Upload');
		await page.getByRole('button', { name: 'New folder' }).click();
		await expect.element(page.getByRole('textbox', { name: 'Folder name' })).toBeVisible();
	});
});
