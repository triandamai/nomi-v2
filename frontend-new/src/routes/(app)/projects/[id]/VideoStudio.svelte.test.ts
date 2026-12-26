import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';

vi.mock('$lib/chat/events', () => ({
	connectChat: () => () => {},
}));

import VideoStudio from './VideoStudio.svelte';
import type { PageData } from './$types';

type VideoData = Extract<PageData, { kind: 'video' }>;

const TOKEN = 'cd'.repeat(32);

function makeData(overrides?: {
	video?: VideoData['studio']['video'];
	outline?: VideoData['studio']['outline'];
	approval?: VideoData['studio']['approval'];
	phone?: boolean;
	theme?: 'dark' | 'light' | 'system';
	name?: string;
}): VideoData {
	const video =
		overrides && 'video' in overrides
			? overrides.video!
			: {
					version: 1,
					kind: 'video',
					direction_id: 'video-v1',
					title: '12-second promo',
					pages: [{ path: 'index.html', title: 'Video' }],
					elements: [],
					preview_token: TOKEN,
					published_url: null,
					created_at: '2026-12-18T10:00:00Z',
				};

	const outline =
		overrides && 'outline' in overrides
			? overrides.outline!
			: video
				? {
						duration: 6000,
						width: 640,
						height: 360,
						fps: 30,
						scenes: [
							{ id: 'intro', name: 'Intro', start: 0, duration: 2000, notes: 'Steam rising off the kopi.' },
							{ id: 'order', name: 'Pre-order', start: 2000, duration: 4000, notes: 'Close on the order link.' },
						],
					}
				: null;

	return {
		v4: true,
		kind: 'video',
		title: overrides?.name ?? 'New project',
		meta: '12-second promo',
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
			meta: '12-second promo',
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
			kind: 'video',
			session_id: 's1',
			stack: 'static',
			files: [],
		},
		studio: {
			video,
			outline,
			approval: overrides?.approval ?? null,
		},
	} as unknown as VideoData;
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

describe('VideoStudio (BUILD-04 v4)', () => {
	it('renders desktop v4 video studio with scene rail, scrubber, postMessage sync, notes, and emerald approve', async () => {
		await page.viewport(1280, 800);
		const fetcher = vi.fn(async () => new Response(JSON.stringify({ ok: true }), { status: 200 }));
		const { container } = await render(VideoStudio, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'dark' }), fetcher: fetcher as unknown as typeof fetch },
		});

		const root = container.querySelector('[data-nv-root]');
		expect(root).not.toBeNull();
		expect(root?.getAttribute('data-theme')).toBe('dark');

		await expect.element(page.getByRole('heading', { level: 1, name: 'New project' })).toBeVisible();
		await expect.element(page.getByText('2 scenes · 0:06 · version 1')).toBeVisible();
		await expect.element(page.getByText('360p · 30 fps')).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Export MP4' })).toBeVisible();
		await expect.element(page.getByRole('complementary', { name: 'Sora' })).toBeVisible();
		expect(document.body.textContent ?? '').not.toContain('Â·');
		expect(document.title).not.toContain('Â·');
		expect(document.title).toContain('·');

		const idlePrompt = container.querySelector('[data-testid="sora-idle-prompt"]');
		expect(idlePrompt).not.toBeNull();
		expect(idlePrompt?.textContent ?? '').not.toMatch(/\bAgents?\b/);

		const activeSceneRow = container.querySelector('.vs-scene-row[data-active="true"]') as HTMLElement | null;
		expect(activeSceneRow).not.toBeNull();
		expect(getComputedStyle(activeSceneRow!).boxShadow).not.toBe('none');

		const fakeStepTime = document.createElement('span');
		fakeStepTime.className = 'cv-v4-step-time';
		fakeStepTime.textContent = '00:12';
		const fakeLiveStep = document.createElement('div');
		fakeLiveStep.className = 'cv-v4-live-step';
		fakeLiveStep.append(fakeStepTime);
		container.querySelector('.vs-chat-body')?.append(fakeLiveStep);
		expect(getComputedStyle(fakeStepTime).display).toBe('none');
		fakeLiveStep.remove();

		const scenes = page.getByRole('navigation', { name: 'Scenes' });
		const s1 = scenes.getByRole('button', { name: 'Scene 1: Intro, at 00:00, 2s' });
		const s2 = scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' });
		await expect.element(s1).toHaveAttribute('aria-current', 'true');
		await expect.element(page.getByRole('region', { name: 'Scene 1 · Intro · 2s' })).toHaveTextContent('Steam rising off the kopi.');

		const frame = container.querySelector('iframe[title="Video: New project"]') as HTMLIFrameElement;
		expect(frame).not.toBeNull();
		const slider = page.getByRole('slider', { name: 'Position in the video' });
		await expect.element(slider).toHaveAttribute('aria-valuetext', '00:00 of 00:06');

		window.dispatchEvent(
			new MessageEvent('message', {
				source: frame.contentWindow,
				data: {
					type: 'nomi-video-state',
					time: 2000,
					duration: 6000,
					playing: true,
					scene: 'order',
					width: 640,
					height: 360,
					fps: 30,
					scenes: [
						{ id: 'intro', name: 'Intro', start: 0, duration: 2000, notes: 'Steam rising off the kopi.' },
						{ id: 'order', name: 'Pre-order', start: 2000, duration: 4000, notes: 'Close on the order link.' },
					],
				},
			}),
		);

		await expect.element(page.getByRole('button', { name: 'Pause' })).toBeVisible();
		await expect.element(page.getByText('00:02 / 00:06')).toBeVisible();
		await expect.element(s2).toHaveAttribute('aria-current', 'true');
		await expect.element(page.getByRole('region', { name: 'Scene 2 · Pre-order · 4s' })).toHaveTextContent('Close on the order link.');

		const approveBtn = page.getByRole('button', { name: 'Approve v1' });
		await expect.element(approveBtn).toHaveAttribute('data-variant', 'primary');
		await approveBtn.click();
		await expect.element(page.getByText('Approved v1')).toBeVisible();

		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

		await page.viewport(820, 1180);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
		await expect.element(page.getByRole('button', { name: 'Sora' })).toBeVisible();
		const tabletHeader = container.querySelector('header.tb-bar') as HTMLElement | null;
		const tabletRail = container.querySelector('nav[aria-label="Scenes"]') as HTMLElement | null;
		const tabletStage = container.querySelector('.vs-desk-stage-shell') as HTMLElement | null;
		expect(tabletHeader).not.toBeNull();
		expect(tabletRail).not.toBeNull();
		expect(tabletStage).not.toBeNull();
		expect(tabletRail!.getBoundingClientRect().top).toBeGreaterThanOrEqual(
			tabletHeader!.getBoundingClientRect().bottom - 1,
		);
		const tBox = tabletStage!.getBoundingClientRect();
		expect(Math.abs(tBox.width / tBox.height - 16 / 9)).toBeLessThan(0.05);
	});

	it('preserves exact 390x844 mobile 16:9 stage geometry, >=44px controls, >=16px chat input, and 320px zero overflow', async () => {
		await page.viewport(390, 844);
		const fetcher = vi.fn(async () => new Response(JSON.stringify({ ok: true }), { status: 200 }));
		const { container } = await render(VideoStudio, {
			target: mountTarget(),
			props: { data: makeData({ phone: true, theme: 'light' }), fetcher: fetcher as unknown as typeof fetch },
		});

		expect(container.querySelector('[data-nv-root]')?.getAttribute('data-theme')).toBe('light');
		expect(document.querySelectorAll('nav[aria-label="Main"]').length).toBe(0);
		expect(document.querySelectorAll('aside[aria-label="Sora"]').length).toBe(0);
		await expect.element(page.getByRole('link', { name: 'Projects' })).toHaveAttribute('href', '/projects');
		await expect.element(page.getByRole('heading', { level: 1, name: 'New project' })).toBeVisible();
		await expect.element(page.getByText('2 scenes · 0:06 · version 1')).toBeVisible();

		const frame = container.querySelector('iframe[title="Video: New project"]')!;
		const box = frame.getBoundingClientRect();
		expect(Math.round(box.x)).toBeGreaterThanOrEqual(14);
		expect(Math.round(box.x)).toBeLessThanOrEqual(18);
		expect(Math.round(box.width)).toBeGreaterThanOrEqual(356);
		expect(Math.round(box.width)).toBeLessThanOrEqual(360);
		expect(Math.round(box.height)).toBeGreaterThanOrEqual(199);
		expect(Math.round(box.height)).toBeLessThanOrEqual(203);

		const scenes = page.getByRole('navigation', { name: 'Scenes' });
		for (const el of [
			page.getByRole('link', { name: 'Projects' }).element(),
			page.getByRole('button', { name: 'Play', exact: true }).element(),
			page.getByRole('button', { name: 'Play from the start' }).element(),
			page.getByRole('button', { name: 'Full screen' }).element(),
			scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' }).element(),
			page.getByRole('button', { name: 'Export MP4' }).element(),
			page.getByRole('button', { name: 'Approve', exact: true }).element(),
			page.getByRole('button', { name: 'Ask Sora for a change…' }).element(),
		]) {
			expect(el.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		}

		await scenes.getByRole('button', { name: 'Scene 2: Pre-order, at 00:02, 4s' }).click();
		await expect.element(page.getByRole('region', { name: 'Scene 2 · Pre-order · 4s' })).toHaveTextContent('Close on the order link.');

		await page.getByRole('button', { name: 'Approve', exact: true }).click();
		await expect.element(page.getByRole('button', { name: 'Approved' })).toBeDisabled();

		await page.getByRole('button', { name: 'Ask Sora for a change…' }).click();
		const input = page.getByRole('textbox', { name: 'Message' });
		await expect.element(input).toHaveAttribute('placeholder', 'Message Sora');
		expect(parseFloat(getComputedStyle(input.element()).fontSize)).toBeGreaterThanOrEqual(16);
		expect(page.getByRole('button', { name: 'Back' }).element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		await page.getByRole('button', { name: 'Back' }).click();
		await expect.element(page.getByText('2 scenes · 0:06 · version 1')).toBeVisible();

		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

		await page.viewport(320, 640);
		await new Promise((r) => setTimeout(r, 50));
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
		const mScroll = container.querySelector('.vs-m-scroll') as HTMLElement | null;
		const mStage = container.querySelector('.vs-m-stage-shell') as HTMLElement | null;
		const mCard = container.querySelector('.vs-m-controls-card') as HTMLElement | null;
		const mTransport = container.querySelector('.vs-transport-mobile') as HTMLElement | null;
		expect(mScroll).not.toBeNull();
		expect(mStage).not.toBeNull();
		expect(mCard).not.toBeNull();
		expect(mTransport).not.toBeNull();
		expect(mStage!.getBoundingClientRect().top).toBeGreaterThanOrEqual(
			mScroll!.getBoundingClientRect().top + 4,
		);
		expect(parseFloat(getComputedStyle(mCard!).borderTopWidth)).toBeGreaterThanOrEqual(1);
		expect(mCard!.scrollWidth).toBeLessThanOrEqual(mCard!.clientWidth + 1);
		const ctlButtons = [...mTransport!.querySelectorAll('button')] as HTMLButtonElement[];
		expect(ctlButtons.length).toBeGreaterThanOrEqual(3);
		const firstCenterY =
			ctlButtons[0].getBoundingClientRect().top + ctlButtons[0].getBoundingClientRect().height / 2;
		for (const btn of ctlButtons) {
			const r = btn.getBoundingClientRect();
			expect(r.width).toBeGreaterThanOrEqual(38);
			expect(r.height).toBeGreaterThanOrEqual(38);
			expect(Math.abs(r.top + r.height / 2 - firstCenterY)).toBeLessThanOrEqual(4);
		}
	});

	it('opens Export MP4 dialog with ProgressBlock scaleX progress, file size, and sanitizes raw errors', async () => {
		await page.viewport(1280, 800);
		let resolveExport: ((r: Response) => void) | undefined;
		const fetcher = vi.fn(
			() =>
				new Promise<Response>((resolve) => {
					resolveExport = resolve;
				}),
		);
		await render(VideoStudio, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'dark' }), fetcher: fetcher as unknown as typeof fetch },
		});

		await page.getByRole('button', { name: 'Export MP4' }).click();
		const dialog = page.getByRole('dialog', { name: 'Export version 1' });
		await expect.element(dialog).toBeVisible();

		const bar = dialog.getByRole('progressbar');
		await expect.element(bar).toBeVisible();
		const fill = bar.element().querySelector('.pb-fill') as HTMLElement | null;
		expect(fill?.style.transform).toContain('scaleX');

		resolveExport?.(
			new Response(new Uint8Array(Math.round(1.5 * 1024 * 1024)), {
				status: 200,
				headers: {
					'content-type': 'video/mp4',
					'content-disposition': 'attachment; filename="promo-v1.mp4"',
				},
			}),
		);
		await expect.element(dialog.getByText(/promo-v1\.mp4/)).toBeVisible();
		await expect.element(dialog.getByText(/1\.5\s*MB/)).toBeVisible();
		await expect.element(dialog.getByRole('button', { name: 'Download' })).toBeVisible();
		await expect.element(dialog.getByRole('button', { name: 'Export again' })).toBeVisible();

		await userEvent.keyboard('{Escape}');
		expect(document.querySelector('[role="dialog"]')).toBeNull();

		fetcher.mockImplementationOnce(async () =>
			Response.json({ error: '504 · ERR_FFMPEG_FAIL: render_timeout' }, { status: 504 }),
		);
		await page.getByRole('button', { name: 'Export MP4' }).click();
		const retryDialog = page.getByRole('dialog', { name: 'Export version 1' });
		await retryDialog.getByRole('button', { name: 'Export again' }).click();
		const alert = retryDialog.getByRole('alert');
		await expect.element(alert).toBeVisible();
		expect(alert.element().textContent).not.toMatch(/504|ERR_FFMPEG_FAIL|render_timeout/);
		await expect.element(retryDialog.getByRole('button', { name: 'Try again' })).toBeVisible();
	});

	it('renders Empty waiting state, Loading skeleton state, and sanitized Error state cleanly', async () => {
		await page.viewport(1280, 800);
		await render(VideoStudio, {
			target: mountTarget(),
			props: { data: makeData({ video: null, outline: null, theme: 'dark' }) },
		});
		await expect.element(page.getByText('Sora is making the video', { exact: true })).toBeVisible();
		await expect.element(page.getByRole('status').getByText('No video yet')).toBeVisible();
		await expect.element(page.getByRole('complementary', { name: 'Sora' })).toBeVisible();

		await render(VideoStudio, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'light' }), loading: true },
		});
		await expect.element(page.getByTestId('video-loading')).toHaveAttribute('aria-busy', 'true');

		const onretry = vi.fn();
		const errTarget = mountTarget();
		await render(VideoStudio, {
			target: errTarget,
			props: { data: makeData({ theme: 'dark' }), error: '500 · ERR_STREAM_LOST', onretry },
		});
		const alert = page.getByRole('alert');
		await expect.element(alert).toBeVisible();
		expect(alert.element().textContent).not.toMatch(/500|ERR_STREAM_LOST/);
		expect(errTarget.querySelector('.vs-stage-col [role="alert"]')).not.toBeNull();
		expect(errTarget.querySelector('.vs-desk-body .vs-rail')).not.toBeNull();
		await page.getByRole('button', { name: 'Try again' }).click();
		expect(onretry).toHaveBeenCalledOnce();
	});

	it('uses Nomi studio dot canvas, unified single dock for controls and scene notes, and omits duplicate Version badge in Sora header', async () => {
		await page.viewport(1280, 800);
		const { container } = await render(VideoStudio, {
			target: mountTarget(),
			props: { data: makeData({ theme: 'light' }) },
		});

		const stageCol = container.querySelector('.vs-stage-col') as HTMLElement | null;
		expect(stageCol?.hasAttribute('data-nv-dot-canvas')).toBe(true);

		const soraHead = container.querySelector('.vs-sora-head') as HTMLElement | null;
		expect(soraHead).not.toBeNull();
		expect(soraHead!.textContent ?? '').not.toContain('Version 1');

		const dock = container.querySelector('.vs-stage-dock') as HTMLElement | null;
		expect(dock).not.toBeNull();
		expect(dock!.querySelector('.vs-scrubber-wrap')).not.toBeNull();
		expect(dock!.querySelector('.vs-notes-section')).not.toBeNull();
	});
});
