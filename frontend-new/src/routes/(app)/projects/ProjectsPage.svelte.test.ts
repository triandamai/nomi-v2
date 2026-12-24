import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import '$lib/ui/tokens.css';

const mockState = vi.hoisted(() => ({
	url: new URL('http://localhost/projects'),
	workspaces: [
		{ id: 'org-1', name: 'Personal', meta: '1 member', chosen: true },
		{ id: 'org-2', name: 'Kopi Kita', meta: '3 members', chosen: false },
	],
	phone: false,
	invalidate: vi.fn(async () => {}),
	goto: vi.fn(async () => {}),
}));

vi.mock('$app/state', () => ({
	page: {
		get url() {
			return mockState.url;
		},
		get route() {
			return { id: '/(app)/projects' };
		},
		get error() {
			return null;
		},
		get data() {
			return {
				phone: mockState.phone,
				workspaces: mockState.workspaces,
				projectsWorkspace: mockState.workspaces.find((w) => w.chosen) ?? null,
			};
		},
	},
}));

vi.mock('$app/navigation', () => ({
	goto: (...args: unknown[]) => mockState.goto(...(args as [])),
	invalidate: (...args: unknown[]) => mockState.invalidate(...(args as [])),
	invalidateAll: async () => {},
	afterNavigate: () => {},
	beforeNavigate: () => {},
	onNavigate: () => {},
}));

vi.mock('$lib/pageAction', () => ({
	pageAction: vi.fn(async (_path: string, action: string, fields: Record<string, unknown>) => {
		if (action === 'duplicate') return { ok: true, data: { duplicated: 'p-copy' } };
		if (action === 'delete') return { ok: true, data: { deleted: fields.id } };
		return { ok: true, data: {} };
	}),
}));

vi.mock('$lib/navigation/refresh', () => ({
	refreshInBackground: vi.fn(async () => {}),
}));

import { toasts } from '$lib/toasts';
import { pageAction } from '$lib/pageAction';
import ProjectsPage from './+page.svelte';
import type { ProjectSummary } from '$lib/adapters/api';
import type { ProjectChatRow } from '$lib/server/projects';

function makeProject(overrides: Partial<ProjectSummary> = {}): ProjectSummary {
	return {
		id: 'p-live',
		session_id: 's-live',
		name: 'warung-kopi',
		kind: 'web',
		description: 'Menu and pre-order app for Warung Kopi Bu Siti',
		status: 'ready',
		created_at: '2026-12-10T08:00:00Z',
		updated_at: '2026-12-18T09:30:00Z',
		created_by: 'Mario',
		open_issues: 0,
		chats_count: 2,
		deploys_count: 3,
		files_count: 14,
		deploy_url: 'https://warung-kopi.apps.nomi.build',
		waiting_on_you: 0,
		last_deploy: { status: 'ok', at: '2026-12-18T09:00:00Z' },
		live_status: 'up',
		...overrides,
	};
}

function makeData(overrides?: {
	theme?: 'dark' | 'light' | 'system';
	phone?: boolean;
	orgId?: string | null;
	projects?: ProjectSummary[];
	listNull?: boolean;
	failureStatus?: number;
	chats?: ProjectChatRow[];
	publishing?: boolean;
}) {
	const listNull = overrides?.listNull ?? false;
	const orgId = overrides && 'orgId' in overrides ? overrides.orgId : 'org-1';
	const projects = overrides?.projects ?? [
		makeProject(),
		makeProject({
			id: 'p-build',
			session_id: 's-build',
			name: 'barbershop-booking',
			description: 'Appointment scheduler with WhatsApp reminders',
			status: 'building',
			deploy_url: null,
			deploys_count: 0,
			files_count: 6,
			last_deploy: null,
			live_status: null,
			updated_at: '2026-12-18T09:50:00Z',
		}),
		makeProject({
			id: 'p-attn',
			session_id: 's-attn',
			name: 'bakery-pos',
			description: 'Point of sale and daily dough tracker',
			status: 'ready',
			deploy_url: null,
			deploys_count: 0,
			files_count: 8,
			waiting_on_you: 2,
			last_deploy: null,
			live_status: null,
			updated_at: '2026-12-18T09:55:00Z',
		}),
		makeProject({
			id: 'p-draft',
			session_id: 's-draft',
			name: 'studio-portfolio',
			description: 'Minimal portfolio site with contact form',
			status: 'ready',
			deploy_url: null,
			deploys_count: 0,
			files_count: 4,
			last_deploy: null,
			live_status: null,
			updated_at: '2026-12-18T08:00:00Z',
		}),
	];

	return {
		v4: true as const,
		title: 'Projects',
		meta: `${projects.length} projects`,
		phone: overrides?.phone ?? false,
		theme: overrides?.theme ?? 'dark',
		now: '2026-12-18T10:00:00Z',
		timeZone: 'Asia/Jakarta',
		deviceId: 'dev-1',
		unread: 0,
		recents: [],
		workspaces: mockState.workspaces,
		projectsWorkspace: mockState.workspaces.find((w) => w.chosen) ?? null,
		person: { id: 'u1', name: 'Mario Prasetyo', email: 'mario@kopi.id', avatar: null },
		usage: null,
		crew: {
			summary: { total: 2, active: 0 },
			rows: [
				{ id: 'nomi', name: 'Nomi', role: 'Lead', state: 'idle' },
				{ id: 'koda', name: 'Koda', role: 'Builder', state: 'idle' },
			],
		},
		releaseNotes: [],
		legal: null,
		restored: false,
		list: listNull
			? null
			: {
					org_id: orgId ?? null,
					base_domain: 'apps.nomi.build',
					projects,
				},
		failure: listNull
			? { status: overrides?.failureStatus ?? 503, at: '2026-12-18T09:59:00Z' }
			: null,
		members: [{ name: 'Mario Prasetyo' }],
		chats: overrides?.chats ?? [
			{ id: 's-live', title: 'Building it with Koda', updated_at: '2026-12-18T09:30:00Z', project: 'p-live', own: true, active: false },
			{ id: 's-build', title: 'Booking flow chat', updated_at: '2026-12-18T09:50:00Z', project: 'p-build', own: true, active: true },
		],
		publishing: overrides?.publishing ?? true,
	};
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

function setupFetch() {
	fetchSpy = vi.spyOn(globalThis, 'fetch').mockImplementation(async (input) => {
		const url = typeof input === 'string' ? input : input instanceof URL ? input.toString() : input.url;
		if (url.includes('/about')) {
			return new Response(
				JSON.stringify({
					files: 14,
					stack: 'sveltekit',
					database: 'postgres',
					people: [{ name: 'Mario', owner: true, me: true }],
					deploys: { count: 3, builtIn: 41, liveNumber: 3, liveAt: '2026-12-18T09:00:00Z', failedNumber: null },
				}),
				{ status: 200 },
			);
		}
		if (url.includes('/move')) {
			return new Response(
				JSON.stringify({
					current: { id: 'org-1', name: 'Personal', members: 1 },
					targets: [{ id: 'org-2', name: 'Kopi Kita', members: 3, role: 'owner', owner: 'Mario' }],
				}),
				{ status: 200 },
			);
		}
		if (url.includes('/summary')) {
			return new Response(JSON.stringify({ slides: 8, versions: 2, files: ['deck.pdf'] }), { status: 200 });
		}
		return new Response(JSON.stringify({ ok: true }), { status: 200 });
	});
}

beforeEach(() => {
	mockState.url = new URL('http://localhost/projects');
	mockState.phone = false;
	mockState.workspaces = [
		{ id: 'org-1', name: 'Personal', meta: '1 member', chosen: true },
		{ id: 'org-2', name: 'Kopi Kita', meta: '3 members', chosen: false },
	];
	mockState.invalidate.mockClear();
	mockState.goto.mockClear();
	vi.mocked(pageAction).mockClear();
	toasts.clear();
	setupFetch();
});

afterEach(() => {
	fetchSpy?.mockRestore();
	toasts.clear();
	vi.restoreAllMocks();
});

describe('ProjectsPage (v4 Apps Hub inside ChatWorkspaceShell)', () => {
	it('renders unified v4 ChatWorkspaceShell on desktop with heading, starters, composer, kind switcher, and collapsible Admin/SEO options', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ projects: [] }) as never },
		});

		expect(container.querySelector('[data-nv-root]')).not.toBeNull();
		await expect.element(page.getByRole('heading', { level: 1, name: 'Projects' })).toBeVisible();

		await expect.element(page.getByRole('button', { name: /Booking/ })).toBeVisible();
		await expect.element(page.getByRole('button', { name: /Menu and pre-order page for a warung/ })).toBeVisible();
		await expect.element(page.getByRole('button', { name: /Portfolio|portfolio/ })).toBeVisible();

		await page.getByRole('button', { name: /Menu and pre-order page for a warung/ }).click();
		const composer = page.getByRole('textbox', { name: 'Describe an app to build' });
		await expect.element(composer).toHaveValue('Menu and pre-order page for a warung');
		await expect.element(page.getByRole('button', { name: 'Start building' })).toBeVisible();

		const kindGroup = page.getByRole('radiogroup', { name: /kind|type/i });
		await expect.element(kindGroup.getByRole('radio', { name: /Web app/i })).toHaveAttribute('aria-checked', 'true');
		await kindGroup.getByRole('radio', { name: /Presentation/i }).click();
		await expect.element(kindGroup.getByRole('radio', { name: /Presentation/i })).toHaveAttribute('aria-checked', 'true');
		await kindGroup.getByRole('radio', { name: /Video/i }).click();
		await expect.element(kindGroup.getByRole('radio', { name: /Video/i })).toHaveAttribute('aria-checked', 'true');
		await kindGroup.getByRole('radio', { name: /Web app/i }).click();

		const optionsToggle = page.getByRole('button', { name: /SEO/i });
		await optionsToggle.click();
		await expect.element(page.getByRole('switch', { name: /admin/i })).toBeVisible();

		await page.getByRole('button', { name: 'Start building' }).click();
		expect(pageAction).toHaveBeenCalledWith(
			'/projects',
			'start',
			expect.objectContaining({ description: 'Menu and pre-order page for a warung', org: 'org-1', kind: 'web' }),
		);
	});

	it('renders filter radios, search + clear, article cards with state actions, More menu, and Delete confirm dialog', async () => {
		await page.viewport(1280, 800);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'light' }) as never },
		});

		const articles = page.getByRole('article');
		await expect.element(articles.first()).toBeVisible();
		expect(document.querySelectorAll('article').length).toBe(4);

		const liveCard = page.getByRole('article', { name: 'warung-kopi' });
		await expect.element(liveCard.getByRole('link', { name: 'Open workspace' })).toHaveAttribute('href', '/projects/p-live');

		const buildingCard = page.getByRole('article', { name: 'barbershop-booking' });
		await expect.element(buildingCard.getByRole('button', { name: 'Stop' })).toBeVisible();

		const attnCard = page.getByRole('article', { name: 'bakery-pos' });
		await expect.element(attnCard.getByRole('button', { name: 'Answer' })).toBeVisible();

		const draftCard = page.getByRole('article', { name: 'studio-portfolio' });
		await expect.element(draftCard.getByRole('button', { name: 'Deploy' })).toBeVisible();

		await page.getByRole('radio', { name: /^Live/ }).click();
		expect(document.querySelectorAll('article').length).toBe(1);
		await page.getByRole('radio', { name: /^Building/ }).click();
		expect(document.querySelectorAll('article').length).toBe(1);
		await page.getByRole('radio', { name: /^Needs attention/ }).click();
		expect(document.querySelectorAll('article').length).toBe(1);
		await page.getByRole('radio', { name: /^All/ }).click();
		expect(document.querySelectorAll('article').length).toBe(4);

		const searchbox = page.getByRole('searchbox', { name: 'Search projects' });
		await searchbox.fill('nothing like it');
		await expect.element(page.getByText('No projects match “nothing like it”')).toBeVisible();
		await page.getByRole('button', { name: 'Clear search' }).last().click();
		expect(document.querySelectorAll('article').length).toBe(4);

		await liveCard.getByRole('button', { name: 'warung-kopi actions' }).click();
		await expect.element(page.getByRole('menuitem', { name: /Visit/ })).toBeVisible();
		await expect.element(page.getByRole('menuitem', { name: /Rename/ })).toBeVisible();
		await expect.element(page.getByRole('menuitem', { name: /Duplicate/ })).toBeVisible();
		await expect.element(page.getByRole('menuitem', { name: /Move/ })).toBeVisible();
		await expect.element(page.getByRole('menuitem', { name: /Export/ })).toBeVisible();
		await page.getByRole('menuitem', { name: /Delete/ }).click();

		const deleteDialog = page.getByRole('dialog', { name: 'Delete warung-kopi?' });
		await expect.element(deleteDialog).toBeVisible();
		await deleteDialog.getByRole('button', { name: 'Delete project' }).click();
		expect(pageAction).toHaveBeenCalledWith('/projects', 'delete', { id: 'p-live' });
	});

	it('renders direct title links with no side panel, auto-width desktop footer buttons, and popover stacking above card actions', async () => {
		await page.viewport(1280, 800);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData() as never },
		});

		const liveCard = page.getByRole('article', { name: 'warung-kopi' });
		const titleLink = liveCard.getByRole('heading', { level: 3 }).getByRole('link', { name: 'warung-kopi' });
		await expect.element(titleLink).toHaveAttribute('href', '/projects/p-live');

		const blockNav = (event: MouseEvent) => event.preventDefault();
		document.addEventListener('click', blockNav, true);
		try {
			await titleLink.click();
		} finally {
			document.removeEventListener('click', blockNav, true);
		}
		expect(document.querySelector('.dp-panel')).toBeNull();
		await expect.element(page.getByRole('complementary', { name: 'warung-kopi' })).not.toBeInTheDocument();

		const cardEl = liveCard.element() as HTMLElement;
		const cardWidth = cardEl.getBoundingClientRect().width;
		const actionsEl = cardEl.querySelector('.pj-actions') as HTMLElement;
		expect(getComputedStyle(actionsEl).justifyContent).toBe('space-between');

		const exportBtn = liveCard.getByRole('link', { name: 'Export' }).element() as HTMLElement;
		const openBtn = liveCard.getByRole('link', { name: 'Open workspace' }).element() as HTMLElement;
		expect(exportBtn.getBoundingClientRect().width).toBeLessThan(cardWidth * 0.45);
		expect(openBtn.getBoundingClientRect().width).toBeLessThan(cardWidth * 0.45);

		const attnCard = page.getByRole('article', { name: 'bakery-pos' });
		const attnWidth = (attnCard.element() as HTMLElement).getBoundingClientRect().width;
		const attnExport = attnCard.getByRole('link', { name: 'Export' }).element() as HTMLElement;
		const attnCta = attnCard.getByRole('button', { name: 'Answer' }).element() as HTMLElement;
		expect(attnExport.getBoundingClientRect().width).toBeLessThan(attnWidth * 0.45);
		expect(attnCta.getBoundingClientRect().width).toBeLessThan(attnWidth * 0.45);

		await liveCard.getByRole('button', { name: 'warung-kopi actions' }).click();
		expect(cardEl.getAttribute('data-menu-open')).toBe('true');
		const cardZ = Number(getComputedStyle(cardEl).zIndex);
		expect(Number.isFinite(cardZ) && cardZ > 0).toBe(true);
		const moreWrapEl = cardEl.querySelector('.pj-more-wrap') as HTMLElement;
		const moreWrapZ = Number(getComputedStyle(moreWrapEl).zIndex);
		const actionsZ = Number(getComputedStyle(actionsEl).zIndex);
		expect(Number.isFinite(moreWrapZ)).toBe(true);
		expect(moreWrapZ).toBeGreaterThan(Number.isFinite(actionsZ) ? actionsZ : 0);
	});

	it('renders plain human error state with Retry and ZERO raw HTTP codes, plus loading skeleton on retry', async () => {
		await page.viewport(1280, 800);
		let releaseRetry = () => {};
		mockState.invalidate.mockImplementationOnce(
			() =>
				new Promise<void>((resolve) => {
					releaseRetry = resolve;
				}),
		);

		const { container } = await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ listNull: true, failureStatus: 503 }) as never },
		});

		await expect.element(page.getByRole('alert')).toBeVisible();
		expect(container.textContent).not.toMatch(/\b503\b|\b500\b|\b429\b|\bERR_[A-Z0-9_]+/);
		expect(container.textContent).not.toMatch(/\b[45]\d{2}\s*·/);

		await page.getByRole('button', { name: 'Retry' }).click();
		await tick();
		expect(container.querySelector('[aria-busy="true"]')).not.toBeNull();
		releaseRetry();
		await tick();
		expect(mockState.invalidate).toHaveBeenCalledWith('app:projects');
	});

	it('renders Ask Koda to fix and Ask Koda to check actions on failed and down projects', async () => {
		await page.viewport(1280, 800);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: {
				data: makeData({
					projects: [
						makeProject({
							id: 'p-fail',
							session_id: 's-fail',
							name: 'failed-app',
							deploy_url: null,
							last_deploy: { status: 'failed', at: '2026-12-18T09:00:00Z' },
						}),
						makeProject({
							id: 'p-down',
							session_id: 's-down',
							name: 'down-app',
							live_status: 'down',
						}),
					],
				}) as never,
			},
		});

		await expect.element(page.getByRole('article', { name: 'failed-app' }).getByRole('button', { name: 'Ask Koda to fix' })).toBeVisible();
		await expect.element(page.getByRole('article', { name: 'down-app' }).getByRole('button', { name: 'Ask Koda to check' })).toBeVisible();
	});

	it('renders choose workspace state when no workspace is selected', async () => {
		mockState.workspaces = [];
		await page.viewport(1280, 800);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ orgId: null, projects: [] }) as never },
		});

		await expect.element(page.getByText('Choose where your projects live')).toBeVisible();
		await expect.element(page.getByRole('link', { name: 'Choose a workspace' })).toHaveAttribute('href', '/settings/workspaces');
	});

	it('fits tablet 820x1180 and mobile 390x844 and 320x568 with zero horizontal overflow, 16px inputs, and direct title links without mobile detail screen', async () => {
		mockState.phone = false;
		await page.viewport(820, 1180);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ phone: false, theme: 'light' }) as never },
		});
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(820);

		mockState.phone = true;
		await page.viewport(390, 844);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ phone: true, theme: 'dark' }) as never },
		});

		await expect.element(page.getByRole('article', { name: 'warung-kopi' })).toBeVisible();
		const searchEl = page.getByRole('searchbox').element() as HTMLInputElement;
		expect(parseFloat(getComputedStyle(searchEl).fontSize)).toBeGreaterThanOrEqual(16);
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(390);

		const mobileTitleLink = page.getByRole('article', { name: 'warung-kopi' }).getByRole('heading', { level: 3 }).getByRole('link', { name: 'warung-kopi' });
		await expect.element(mobileTitleLink).toHaveAttribute('href', '/projects/p-live');
		const blockNav = (event: MouseEvent) => event.preventDefault();
		document.addEventListener('click', blockNav, true);
		try {
			await mobileTitleLink.click();
		} finally {
			document.removeEventListener('click', blockNav, true);
		}
		expect(document.querySelector('.mp-root')).toBeNull();
		await expect.element(page.getByRole('region', { name: 'warung-kopi' })).not.toBeInTheDocument();

		await page.viewport(320, 568);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(320);
	});

	it('aligns desktop rail, modal creation, neutral filters, and card anatomy with /redesign', async () => {
		await page.viewport(1280, 800);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData() as never },
		});

		await expect.element(page.getByRole('article', { name: 'warung-kopi' })).toBeVisible();
		expect(document.querySelector('.as-rail')).toBeNull();
		const here = document.querySelector<HTMLAnchorElement>('.nv-spine-btn[aria-current="page"]')!;
		here.click();
		await expect.poll(() => document.querySelector('.as-rail')).not.toBeNull();
		here.click();
		await expect.poll(() => document.querySelector('.as-rail')).toBeNull();
		expect(document.querySelector('.as-rail')).toBeNull();
		expect(document.querySelector('aside[aria-label="warung-kopi"]')).toBeNull();
		expect(document.querySelector('form[data-nv-composer]')).toBeNull();
		expect(document.querySelector('.pj-tile')).toBeNull();
		expect(document.querySelector('.pj-status')).toBeNull();

		const createBtn = page.getByRole('button', { name: 'Create new app' });
		await expect.element(createBtn).toBeVisible();
		const activeFilter = page.getByRole('radio', { name: /^All/ }).element() as HTMLButtonElement;
		expect(getComputedStyle(activeFilter).borderTopColor).not.toBe(getComputedStyle(createBtn.element()).backgroundColor);

		const liveCard = page.getByRole('article', { name: 'warung-kopi' });
		await expect.element(liveCard.getByText('Live v3')).toBeVisible();
		await expect.element(liveCard.getByRole('link', { name: 'Export' })).toHaveAttribute('href', '/projects/p-live?open=export');

		await createBtn.click();
		const dlg = page.getByRole('dialog', { name: 'Create a new project' });
		await expect.element(dlg).toBeVisible();
		await expect.element(dlg.getByRole('radio', { name: /Web app/i })).toHaveAttribute('aria-checked', 'true');
		await expect.element(dlg.getByRole('radio', { name: /Presentation/i })).toBeVisible();
		await expect.element(dlg.getByRole('radio', { name: /Video/i })).toBeVisible();
		await expect.element(dlg.getByRole('button', { name: /SEO/i })).toBeVisible();
		await dlg.getByRole('button', { name: 'Cancel' }).click();
		await expect.element(dlg).not.toBeInTheDocument();

		await createBtn.click();
		const dlgAgain = page.getByRole('dialog', { name: 'Create a new project' });
		await dlgAgain.getByRole('textbox', { name: 'Describe an app to build' }).fill('Kasir Kedai Bakmi');
		await dlgAgain.getByRole('button', { name: 'Start building' }).click();
		expect(pageAction).toHaveBeenCalledWith(
			'/projects',
			'start',
			expect.objectContaining({ description: 'Kasir Kedai Bakmi', org: 'org-1', kind: 'web' }),
		);

		mockState.url = new URL('http://localhost/projects?new=1');
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData() as never },
		});
		await expect.element(page.getByRole('dialog', { name: 'Create a new project' })).toBeVisible();
	});

	it('collapses rail on tablet and renders unified mobile sticky header, bottom clearance, and adaptive cards at 390 and 320', async () => {
		mockState.phone = false;
		await page.viewport(820, 1180);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ phone: false }) as never },
		});
		await expect.element(page.getByRole('article', { name: 'warung-kopi' })).toBeVisible();
		expect(document.querySelector('.as-rail')).toBeNull();

		mockState.phone = true;
		await page.viewport(390, 844);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ phone: true, theme: 'light' }) as never },
		});
		await expect.element(page.getByRole('article', { name: 'warung-kopi' })).toBeVisible();
		expect(document.querySelector('.as-rail')).toBeNull();
		const heading = page.getByRole('heading', { level: 1, name: 'Projects' }).element() as HTMLElement;
		expect(heading.closest('.apps-head')).not.toBeNull();
		expect(heading.classList.contains('sr-only')).toBe(false);
		await expect.element(page.getByRole('button', { name: 'Create new app' })).toBeVisible();
		const body = document.querySelector('.apps-body') as HTMLElement;
		expect(parseFloat(getComputedStyle(body).paddingBottom)).toBeGreaterThanOrEqual(24);
		const card = page.getByRole('article', { name: 'warung-kopi' }).element() as HTMLElement;
		expect(getComputedStyle(card).containerType).toBe('inline-size');

		await page.viewport(320, 844);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(320);
	});

	it('adopts $lib/ui ProjectCard on desktop and slide-push MobileDrawer (no bottom menu) on mobile Apps Hub', async () => {
		await page.viewport(1280, 800);
		await render(ProjectsPage, {
			target: mountTarget(),
			props: { data: makeData({ phone: false }) as never },
		});

		const card = page.getByRole('article', { name: 'warung-kopi' }).element() as HTMLElement;
		expect(card.getAttribute('data-pj-card')).toBe('true');
		expect(card.querySelector('.pj-actions')).not.toBeNull();

		mockState.phone = true;
		await page.viewport(390, 844);
		const mobileHost = mountTarget();
		await render(ProjectsPage, {
			target: mobileHost,
			props: { data: makeData({ phone: true }) as never },
		});

		expect(mobileHost.querySelector('nav.mtb-nav')).toBeNull();
		expect(mobileHost.querySelector('.cws-mobile-tabbar')).toBeNull();
		const drawerBtn = page.getByRole('button', { name: 'Open navigation menu' });
		await expect.element(drawerBtn).toBeVisible();
		await drawerBtn.click();
		await expect
			.poll(() => mobileHost.querySelector('.cws-canvas')?.getAttribute('data-shifted'))
			.toBe('true');
	});
});
