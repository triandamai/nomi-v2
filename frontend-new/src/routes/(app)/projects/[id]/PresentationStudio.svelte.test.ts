import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';

vi.mock('$lib/chat/events', () => ({
	connectChat: () => () => {},
}));

import PresentationStudio from './PresentationStudio.svelte';
import type { PageData } from './$types';

type PresentationData = Extract<PageData, { kind: 'presentation' }>;

const TOKEN = 'ab'.repeat(32);

function makeData(overrides?: {
	deck?: PresentationData['studio']['deck'];
	slides?: PresentationData['studio']['slides'];
	approval?: PresentationData['studio']['approval'];
	phone?: boolean;
	theme?: 'dark' | 'light' | 'system';
	name?: string;
}): PresentationData {
	const slides =
		overrides && 'slides' in overrides
			? overrides.slides!
			: [
					{ title: 'Es Kopi Cekek', notes: 'Open with the queue at 06:30.' },
					{ title: 'Read from the queue', notes: 'Point at the price board. People decide while they queue.' },
					{ title: 'Rp 18.000 a cup', notes: 'Close on the price and the pre-order link.' },
				];
	const deck =
		overrides && 'deck' in overrides
			? overrides.deck!
			: {
					version: 1,
					kind: 'deck',
					direction_id: 'deck-v1',
					title: 'Pitch deck',
					pages: [{ path: 'index.html', title: 'Deck' }],
					elements: [],
					preview_token: TOKEN,
					published_url: null,
					created_at: '2026-12-18T10:00:00Z',
				};

	return {
		v4: true,
		kind: 'presentation',
		title: overrides?.name ?? 'New project',
		meta: 'Pitch deck',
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
		person: { id: 'u1', name: 'Bu Siti', email: 'siti@kopikita.id', avatar: null },
		usage: null,
		crew: {
			summary: { total: 1, active: 0 },
			rows: [{ id: 'sora', name: 'Sora', role: 'Designer', state: 'idle' }],
		},
		releaseNotes: [],
		legal: null,
		restored: false,
		chat: {
			id: 's1',
			title: overrides?.name ?? 'New project',
			meta: 'Pitch deck',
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
		project: {
			id: 'p1',
			name: overrides?.name ?? 'New project',
			kind: 'presentation',
			session_id: 's1',
			stack: 'static',
			files: [],
		},
		studio: {
			deck,
			slides,
			approval: overrides?.approval ?? null,
			versions: deck ? 1 : 0,
		},
	} as unknown as PresentationData;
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

describe('PresentationStudio (BUILD-03 v4)', () => {
	it('renders desktop v4 studio in dark and light themes with slide nav, keyboard arrows, notes, and emerald approve', async () => {
		await page.viewport(1280, 800);
		const fetcher = vi.fn(async () => new Response(JSON.stringify({ ok: true }), { status: 200 }));
		const { container } = await render(PresentationStudio, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'dark' }), fetcher: fetcher as unknown as typeof fetch },
		});

		const root = container.querySelector('[data-nv-root]');
		expect(root).not.toBeNull();
		expect(root?.getAttribute('data-theme')).toBe('dark');

		await expect.element(page.getByRole('link', { name: 'Projects' })).toHaveAttribute('href', '/projects');
		await expect.element(page.getByRole('heading', { level: 1, name: 'New project' })).toBeVisible();
		await expect.element(page.getByText('3 slides · version 1')).toBeVisible();
		await expect.element(page.getByRole('complementary', { name: 'Sora' })).toBeVisible();
		expect(document.body.textContent ?? '').not.toContain('Â·');
		expect(document.title).not.toContain('Â·');
		expect(document.title).toContain('·');

		const idlePrompt = container.querySelector('[data-testid="sora-idle-prompt"]');
		expect(idlePrompt).not.toBeNull();
		expect(idlePrompt?.textContent ?? '').not.toMatch(/\bAgents?\b/);

		const thumbBox = container.querySelector('.ps-thumb-box') as HTMLElement | null;
		const thumbFrame = container.querySelector('.ps-thumb-frame') as HTMLIFrameElement | null;
		expect(thumbBox).not.toBeNull();
		expect(thumbFrame).not.toBeNull();
		expect(getComputedStyle(thumbBox!).overflow).toBe('hidden');
		expect(parseFloat(getComputedStyle(thumbFrame!).width)).toBe(1280);
		expect(parseFloat(getComputedStyle(thumbFrame!).height)).toBe(720);
		expect(getComputedStyle(thumbFrame!).transform).toContain('matrix(');
		expect(getComputedStyle(thumbFrame!).transformOrigin).toBe('0px 0px');

		const activeThumb = container.querySelector('.ps-thumb[data-active="true"]') as HTMLElement | null;
		expect(activeThumb).not.toBeNull();
		expect(getComputedStyle(activeThumb!).boxShadow).not.toBe('none');

		const fakeStepTime = document.createElement('span');
		fakeStepTime.className = 'cv-v4-step-time';
		fakeStepTime.textContent = '00:12';
		const fakeLiveStep = document.createElement('div');
		fakeLiveStep.className = 'cv-v4-live-step';
		fakeLiveStep.append(fakeStepTime);
		container.querySelector('.ps-chat-body')?.append(fakeLiveStep);
		expect(getComputedStyle(fakeStepTime).display).toBe('none');
		fakeLiveStep.remove();

		const notes = page.getByRole('region', { name: 'Speaker notes' });
		await expect.element(page.getByText('1 / 3')).toBeVisible();
		await expect.element(notes).toHaveTextContent('Open with the queue at 06:30.');

		const chatBox = page.getByRole('textbox', { name: 'Message' }).element() as HTMLTextAreaElement;
		chatBox.focus();
		await userEvent.keyboard('{ArrowRight}');
		await expect.element(page.getByText('1 / 3')).toBeVisible();

		chatBox.blur();
		await userEvent.keyboard('{ArrowRight}');
		await expect.element(page.getByText('2 / 3')).toBeVisible();
		await expect.element(notes).toHaveTextContent('Point at the price board.');

		await userEvent.keyboard('{ArrowLeft}');
		await expect.element(page.getByText('1 / 3')).toBeVisible();

		const strip = page.getByRole('navigation', { name: 'Slides' });
		await strip.getByRole('button', { name: /^Slide 3:/ }).click();
		await expect.element(page.getByText('3 / 3')).toBeVisible();
		await expect.element(strip.getByRole('button', { name: /^Slide 3:/ })).toHaveAttribute('aria-current', 'true');
		await expect.element(notes).toHaveTextContent('Close on the price');

		const approveBtn = page.getByRole('button', { name: 'Approve v1' });
		await expect.element(approveBtn).toHaveAttribute('data-variant', 'primary');
		await approveBtn.click();
		await expect.element(page.getByText('Approved v1')).toBeVisible();
		expect(fetcher).toHaveBeenCalledWith(
			'/chat/s1/api/design/approval',
			expect.objectContaining({ method: 'POST' }),
		);

		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

		await page.viewport(820, 1180);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
		await expect.element(page.getByRole('button', { name: 'Sora' })).toBeVisible();
		const tabletHeader = container.querySelector('header.tb-bar') as HTMLElement | null;
		const tabletRail = container.querySelector('nav[aria-label="Slides"]') as HTMLElement | null;
		expect(tabletHeader).not.toBeNull();
		expect(tabletRail).not.toBeNull();
		expect(tabletRail!.getBoundingClientRect().top).toBeGreaterThanOrEqual(
			tabletHeader!.getBoundingClientRect().bottom - 1,
		);
	});

	it('preserves exact 390x844 mobile 16:9 stage geometry, swipe, >=44px targets, >=16px chat input, and 320px zero overflow', async () => {
		await page.viewport(390, 844);
		const fetcher = vi.fn(async () => new Response(JSON.stringify({ ok: true }), { status: 200 }));
		const { container } = await render(PresentationStudio, {
			target: mountTarget(),
			props: { data: makeData({ phone: true, theme: 'light' }), fetcher: fetcher as unknown as typeof fetch },
		});

		const root = container.querySelector('[data-nv-root]');
		expect(root?.getAttribute('data-theme')).toBe('light');

		expect(document.querySelectorAll('nav[aria-label="Main"]').length).toBe(0);
		expect(document.querySelectorAll('aside[aria-label="Sora"]').length).toBe(0);
		await expect.element(page.getByRole('link', { name: 'Projects' })).toHaveAttribute('href', '/projects');
		await expect.element(page.getByRole('heading', { level: 1, name: 'New project' })).toBeVisible();
		await expect.element(page.getByText('3 slides · version 1')).toBeVisible();

		const stage = container.querySelector('iframe[title^="Slide "]')!;
		expect(stage).not.toBeNull();
		const box = stage.getBoundingClientRect();
		expect(Math.round(box.x)).toBeGreaterThanOrEqual(14);
		expect(Math.round(box.x)).toBeLessThanOrEqual(18);
		expect(Math.round(box.width)).toBeGreaterThanOrEqual(356);
		expect(Math.round(box.width)).toBeLessThanOrEqual(360);
		expect(Math.round(box.height)).toBeGreaterThanOrEqual(199);
		expect(Math.round(box.height)).toBeLessThanOrEqual(203);

		for (const el of [
			page.getByRole('link', { name: 'Projects' }).element(),
			page.getByRole('button', { name: 'Next slide' }).element(),
			page.getByRole('link', { name: 'Present' }).element(),
			page.getByRole('button', { name: 'Export' }).element(),
			page.getByRole('button', { name: 'Approve', exact: true }).element(),
			page.getByRole('button', { name: 'Ask Sora for a change…' }).element(),
		]) {
			expect(el.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		}

		await page.getByRole('button', { name: 'Next slide' }).click();
		await expect.element(page.getByText('2 / 3')).toBeVisible();

		const swipe = container.querySelector('[data-part="swipe"]')!;
		swipe.dispatchEvent(new PointerEvent('pointerdown', { clientX: 80, bubbles: true }));
		swipe.dispatchEvent(new PointerEvent('pointerup', { clientX: 240, bubbles: true }));
		await expect.element(page.getByText('1 / 3')).toBeVisible();

		await page.getByRole('button', { name: 'Approve', exact: true }).click();
		await expect.element(page.getByRole('button', { name: 'Approved' })).toBeDisabled();

		await page.getByRole('button', { name: 'Ask Sora for a change…' }).click();
		await expect.element(page.getByRole('heading', { name: 'New project' })).toBeVisible();
		const input = page.getByRole('textbox', { name: 'Message' });
		await expect.element(input).toHaveAttribute('placeholder', 'Message Sora');
		expect(parseFloat(getComputedStyle(input.element()).fontSize)).toBeGreaterThanOrEqual(16);
		expect(page.getByRole('button', { name: 'Back' }).element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

		await page.getByRole('button', { name: 'Back' }).click();
		await expect.element(page.getByText('3 slides · version 1')).toBeVisible();
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

		await page.viewport(320, 640);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
		const mScroll = container.querySelector('.ps-m-scroll') as HTMLElement | null;
		const mStage = container.querySelector('.ps-m-stage') as HTMLElement | null;
		const mStrip = container.querySelector('.ps-m-strip') as HTMLElement | null;
		expect(mScroll).not.toBeNull();
		expect(mStage).not.toBeNull();
		expect(mStrip).not.toBeNull();
		expect(mStage!.getBoundingClientRect().top).toBeGreaterThanOrEqual(
			mScroll!.getBoundingClientRect().top + 4,
		);
		expect(parseFloat(getComputedStyle(mStage!).borderTopLeftRadius)).toBeGreaterThanOrEqual(6);
		expect(getComputedStyle(mStage!).overflow).toBe('hidden');
		expect(getComputedStyle(mStrip!).overflowX).toBe('auto');
		expect(parseFloat(getComputedStyle(mStrip!).paddingTop)).toBeGreaterThanOrEqual(6);
		expect(parseFloat(getComputedStyle(mStrip!).paddingLeft)).toBeGreaterThanOrEqual(12);
	});

	it('opens Export PDF/PPTX dialog with ProgressBlock scaleX progress, file size, and sanitizes raw backend errors', async () => {
		await page.viewport(390, 844);
		let resolveExport: ((r: Response) => void) | undefined;
		const fetcher = vi.fn(
			() =>
				new Promise<Response>((resolve) => {
					resolveExport = resolve;
				}),
		);
		await render(PresentationStudio, {
			target: mountTarget(),
			props: { data: makeData({ phone: true, theme: 'dark' }), fetcher: fetcher as unknown as typeof fetch },
		});

		await page.getByRole('button', { name: 'Export' }).click();
		const sheet = page.getByRole('dialog', { name: 'Export version 1' });
		await expect.element(sheet).toBeVisible();
		await expect.element(sheet.getByText('Pick a file type')).toBeVisible();
		await expect.element(sheet.getByRole('button', { name: /PDF/ })).toHaveTextContent('1 slide a page');
		await expect.element(sheet.getByRole('button', { name: /PowerPoint/ })).toHaveTextContent('notes kept');

		await sheet.getByRole('button', { name: /PDF/ }).click();
		const bar = sheet.getByRole('progressbar');
		await expect.element(bar).toBeVisible();
		const fill = bar.element().querySelector('.pb-fill') as HTMLElement | null;
		expect(fill?.style.transform).toContain('scaleX');

		resolveExport?.(
			new Response(new Uint8Array(2048), {
				status: 200,
				headers: {
					'content-type': 'application/pdf',
					'content-disposition': 'attachment; filename="pitch-deck-v1.pdf"',
				},
			}),
		);
		await expect.element(sheet.getByText(/pitch-deck-v1\.pdf/)).toBeVisible();
		await expect.element(sheet.getByText(/2\s*KB/)).toBeVisible();
		await expect.element(sheet.getByRole('button', { name: 'Download' })).toBeVisible();
		await expect.element(sheet.getByRole('button', { name: 'Export again' })).toBeVisible();

		fetcher.mockImplementationOnce(async () =>
			Response.json({ error: '503 · ERR_CHROMIUM_CRASH: too_many_codes' }, { status: 503 }),
		);
		await sheet.getByRole('button', { name: /PowerPoint/ }).click();
		const alert = sheet.getByRole('alert');
		await expect.element(alert).toBeVisible();
		expect(alert.element().textContent).not.toMatch(/503|ERR_CHROMIUM_CRASH|too_many_codes/);
		await expect.element(sheet.getByRole('button', { name: 'Try again' })).toBeVisible();

		await userEvent.keyboard('{Escape}');
		expect(document.querySelector('[role="dialog"]')).toBeNull();
	});

	it('renders Empty, Loading, and sanitized Error states cleanly', async () => {
		await page.viewport(1280, 800);
		const emptyTarget = mountTarget();
		await render(PresentationStudio, {
			target: emptyTarget,
			props: { data: makeData({ deck: null, slides: [], theme: 'dark' }) },
		});
		await expect.element(page.getByText('Sora is making the deck', { exact: true })).toBeVisible();
		await expect.element(page.getByRole('status').getByText('No slides yet')).toBeVisible();

		const loadTarget = mountTarget();
		await render(PresentationStudio, {
			target: loadTarget,
			props: { data: makeData({ theme: 'light' }), loading: true },
		});
		await expect.element(page.getByTestId('deck-loading')).toHaveAttribute('aria-busy', 'true');

		const errTarget = mountTarget();
		const onretry = vi.fn();
		await render(PresentationStudio, {
			target: errTarget,
			props: { data: makeData({ theme: 'dark' }), error: '502 · upstream_timeout', onretry },
		});
		const alert = page.getByRole('alert');
		await expect.element(alert).toBeVisible();
		expect(alert.element().textContent).not.toMatch(/502|upstream_timeout/);
		expect(errTarget.querySelector('.ps-stage-col [role="alert"]')).not.toBeNull();
		expect(errTarget.querySelector('.ps-desk-body .ps-rail')).not.toBeNull();
		await page.getByRole('button', { name: 'Try again' }).click();
		expect(onretry).toHaveBeenCalledOnce();
	});

	it('uses Nomi studio dot canvas, compact pill slide nav, and avoids duplicate Version badge in Sora header', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(PresentationStudio, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'light' }) },
		});

		const stageCol = container.querySelector('.ps-stage-col') as HTMLElement | null;
		expect(stageCol?.hasAttribute('data-nv-dot-canvas')).toBe(true);

		const soraHead = container.querySelector('.ps-sora-head') as HTMLElement | null;
		expect(soraHead).not.toBeNull();
		expect(soraHead!.textContent ?? '').not.toContain('Version 1');

		const navPill = container.querySelector('.ps-desk-nav') as HTMLElement | null;
		expect(navPill).not.toBeNull();
		expect(parseFloat(getComputedStyle(navPill!).borderTopWidth)).toBeGreaterThanOrEqual(1);
		expect(parseFloat(getComputedStyle(navPill!).borderTopLeftRadius)).toBeGreaterThanOrEqual(999);
	});
});
