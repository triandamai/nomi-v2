import { createRawSnippet, tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import '$lib/ui/tokens.css';
import SplitPane from './SplitPane.svelte';
import PreviewStage from './PreviewStage.svelte';
import CodeBrowser, { FILE_DRAG_TYPE } from './CodeBrowser.svelte';
import TurnQueueTray from './TurnQueueTray.svelte';
import ChatView from '$lib/chat/ChatView.svelte';
import type { ChatPageData } from '$lib/server/chatPage';
import type { Shell } from '$lib/server/shell';

const hosts: HTMLElement[] = [];

function inRoot(width = 1280, height = 800, theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = `${width}px`;
	host.style.height = `${height}px`;
	host.style.display = 'flex';
	host.style.flexDirection = 'column';
	document.body.append(host);
	hosts.push(host);
	return host;
}

afterEach(() => {
	while (hosts.length) hosts.pop()?.remove();
	vi.restoreAllMocks();
});

const snippet = (html: string) => createRawSnippet(() => ({ render: () => html }));

describe('SplitPane', () => {
	it('resizes via keyboard (arrows, Home, End), resets on double-click, and supports pointer drag', async () => {
		await page.viewport(1280, 800);
		const onResize = vi.fn();
		const host = inRoot(1280, 760, 'dark');
		await render(SplitPane, {
			target: host,
			props: {
				width: 420,
				min: 270,
				max: 620,
				defaultWidth: 420,
				onResize,
				leading: snippet('<div data-leading>Chat pane</div>'),
				trailing: snippet('<div data-trailing>Stage pane</div>'),
			},
		});

		const sep = page.getByRole('separator', { name: 'Resize chat' });
		await expect.element(sep).toHaveAttribute('aria-orientation', 'vertical');
		await expect.element(sep).toHaveAttribute('aria-valuenow', '420');
		await expect.element(sep).toHaveAttribute('aria-valuemin', '270');
		await expect.element(sep).toHaveAttribute('aria-valuemax', '620');

		(sep.element() as HTMLElement).focus();
		await userEvent.keyboard('{ArrowRight}');
		expect(onResize).toHaveBeenLastCalledWith(436);
		await expect.element(sep).toHaveAttribute('aria-valuenow', '436');

		await userEvent.keyboard('{Shift>}{ArrowRight}{/Shift}');
		expect(onResize).toHaveBeenLastCalledWith(500);

		await userEvent.keyboard('{Home}');
		expect(onResize).toHaveBeenLastCalledWith(270);

		await userEvent.keyboard('{End}');
		expect(onResize).toHaveBeenLastCalledWith(620);

		await userEvent.dblClick(sep);
		expect(onResize).toHaveBeenLastCalledWith(420);

		const sepEl = sep.element() as HTMLElement;
		sepEl.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, pointerId: 1, clientX: 420 }));
		await tick();
		expect(host.querySelector('[data-split-dragging="true"]')).not.toBeNull();
		sepEl.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerId: 1, clientX: 480 }));
		expect(onResize).toHaveBeenLastCalledWith(480);
		sepEl.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1, clientX: 480 }));
		await tick();
		expect(host.querySelector('[data-split-dragging="true"]')).toBeNull();
	});

	it('renders single pane without horizontal overflow at 390px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [390, 320]) {
			const host = inRoot(width, 740, 'light');
			await render(SplitPane, {
				target: host,
				props: {
					mobilePane: 'trailing',
					leading: snippet('<div data-leading>Chat pane</div>'),
					trailing: snippet('<div data-trailing>Stage pane</div>'),
				},
			});
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			await expect.element(page.getByText('Stage pane')).toBeVisible();
			host.remove();
		}
	});
});

describe('PreviewStage', () => {
	it('renders empty, loading, and sanitized error states with data-sveltekit-reload WebContainer link', async () => {
		await page.viewport(1280, 800);
		const onFocusChat = vi.fn();
		const emptyHost = inRoot(840, 680, 'dark');
		await render(PreviewStage, {
			target: emptyHost,
			props: {
				title: 'Warung Kopi Menu',
				state: 'empty',
				deviceLink: '/projects/p1?run=device',
				onFocusChat,
			},
		});
		await expect.element(page.getByText('Nothing to preview yet')).toBeVisible();
		const deviceAnchor = emptyHost.querySelector('a[href="/projects/p1?run=device"]') as HTMLAnchorElement;
		expect(deviceAnchor).not.toBeNull();
		expect(deviceAnchor.hasAttribute('data-sveltekit-reload')).toBe(true);
		emptyHost.remove();

		const loadHost = inRoot(840, 680, 'light');
		await render(PreviewStage, {
			target: loadHost,
			props: {
				title: 'Warung Kopi Menu',
				sandboxOn: true,
				sandboxPhase: 'waking',
				sandboxLog: 'Starting vite dev server…',
			},
		});
		expect(loadHost.querySelectorAll('.nv-skel').length).toBeGreaterThanOrEqual(2);
		expect(loadHost.textContent).toContain('Waking');
		loadHost.remove();

		const onRetry = vi.fn();
		const onAskToFix = vi.fn();
		const errHost = inRoot(390, 740, 'dark');
		await page.viewport(390, 844);
		await render(PreviewStage, {
			target: errHost,
			props: {
				title: 'Warung Kopi Menu',
				sandboxOn: true,
				sandboxPhase: 'failed',
				error: '502 · bad_gateway: ERR_CONNECTION_REFUSED at Object.connect (node:net:120:14)',
				deviceLink: '/projects/p1?run=device',
				onRetry,
				onAskToFix,
			},
		});
		expect(errHost.textContent).not.toMatch(/\b502\b|bad_gateway|ERR_CONNECTION_REFUSED|node:net/);
		const fixBtn = page.getByRole('button', { name: 'Ask Koda to fix' });
		const retryBtn = page.getByRole('button', { name: 'Start again' });
		const errDevice = errHost.querySelector('a[href="/projects/p1?run=device"]') as HTMLAnchorElement;
		expect(errDevice).not.toBeNull();
		expect(errDevice.hasAttribute('data-sveltekit-reload')).toBe(true);
		expect(fixBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(retryBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(errDevice.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(errHost.scrollWidth).toBeLessThanOrEqual(errHost.clientWidth);
		await userEvent.click(fixBtn);
		await userEvent.click(retryBtn);
		expect(onAskToFix).toHaveBeenCalledTimes(1);
		expect(onRetry).toHaveBeenCalledTimes(1);
		errHost.remove();
	});

	it('never leaks sandbox preview_url, mounts PeerCursor inside overflow:clip, and preserves PREVIEW_BRIDGE', async () => {
		await page.viewport(1280, 800);
		const onPreviewMessage = vi.fn();
		const onReload = vi.fn();
		const secretUrl = 'about:blank?secret=top-secret-sandbox-token';
		const host = inRoot(840, 700, 'dark');
		await render(PreviewStage, {
			target: host,
			props: {
				title: 'Warung Kopi Menu',
				frameUrl: secretUrl,
				shownUrl: 'Preview · sandbox',
				sandboxOn: true,
				sandboxPhase: 'running',
				cursors: [{ id: 'u2', name: 'Sari', x: 94, y: 90, tone: 'teal', active: true }],
				onPreviewMessage,
				onReload,
			},
		});

		expect(host.textContent).not.toContain('top-secret-sandbox-token');
		expect(host.querySelector('a[target="_blank"]')).toBeNull();
		expect(host.querySelector('[data-sandbox-status]')?.textContent?.trim().length).toBeGreaterThan(0);

		const cursorHost = host.querySelector('[data-peer-cursor-host]') as HTMLElement;
		expect(cursorHost).not.toBeNull();
		expect(getComputedStyle(cursorHost).overflow).toBe('clip');
		expect(host.querySelector('[data-peer-cursor]')).not.toBeNull();
		expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

		const state = { type: 'nomi:preview-state', scrollX: 0, scrollY: 120, path: '/menu', rx: 0.4, ry: 0.3 };
		window.dispatchEvent(new MessageEvent('message', { data: state, source: window }));
		expect(onPreviewMessage).not.toHaveBeenCalled();
		window.dispatchEvent(new MessageEvent('message', { data: state, source: host.querySelector('iframe')!.contentWindow }));
		expect(onPreviewMessage).toHaveBeenCalledWith(
			expect.objectContaining({ type: 'nomi:preview-state', scrollY: 120, path: '/menu' }),
		);

		await userEvent.click(page.getByRole('button', { name: 'Reload' }));
		expect(onReload).toHaveBeenCalledTimes(1);
	});

	it('preserves mobile 240px Desktop preview card height and zero overflow at 390px and 320px', async () => {
		await page.viewport(390, 844);
		for (const width of [390, 320]) {
			const host = inRoot(width, 680, 'light');
			await render(PreviewStage, {
				target: host,
				props: {
					title: 'Warung Kopi Menu',
					frameUrl: 'about:blank',
					shownUrl: 'warung-kopi.nomi.app',
					openUrl: 'https://warung-kopi.nomi.app',
					liveLabel: 'live',
					device: 'desktop',
					mobileLayout: true,
					showDeviceSwitch: true,
				},
			});

			const iframe = host.querySelector('iframe') as HTMLIFrameElement;
			expect(iframe).not.toBeNull();
			expect(iframe.getAttribute('style')).toContain('width: 1440px');
			const card = iframe.parentElement?.parentElement as HTMLElement;
			expect(Math.round(card.getBoundingClientRect().height)).toBe(240);
			await expect.element(page.getByText('1440 px wide, scaled to fit · pinch to zoom')).toBeVisible();
			expect(host.querySelector('[data-sandbox-status]')?.textContent?.trim().length).toBeGreaterThan(0);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			const desktopRadio = page.getByRole('radio', { name: 'Desktop' });
			(desktopRadio.element() as HTMLElement).focus();
			await userEvent.keyboard('{ArrowLeft}');
			await expect.element(page.getByRole('radio', { name: 'Phone' })).toHaveAttribute('aria-checked', 'true');
			expect(document.activeElement?.getAttribute('aria-label')).toBe('Phone');
			host.remove();
		}
	});
});

describe('CodeBrowser', () => {
	const tree = [
		{ name: 'src', depth: 0, kind: 'folder' as const, path: 'src' },
		{ name: 'App.svelte', depth: 1, kind: 'file' as const, path: 'src/App.svelte', active: true },
		{ name: 'menu.ts', depth: 1, kind: 'file' as const, path: 'src/menu.ts' },
	];
	const lines = [
		[{ text: 'export ', kind: 'keyword' as const }, { text: 'const ', kind: 'keyword' as const }, { text: 'shop', kind: 'fn' as const }, { text: ' = ', kind: 'punct' as const }, { text: '"Warung Kopi"', kind: 'string' as const }],
		[{ text: 'const ', kind: 'keyword' as const }, { text: 'price', kind: 'fn' as const }, { text: ' = ', kind: 'punct' as const }, { text: '24000', kind: 'number' as const }],
		[{ text: '// Ready for QRIS', kind: 'comment' as const }],
	];
	const content = 'export const shop = "Warung Kopi"\nconst price = 24000\n// Ready for QRIS';

	it('renders tree, syntax tokens, drag-to-chat, keyboard line-range quote, and zero-CLS copy on desktop', async () => {
		await page.viewport(1280, 800);
		expect(FILE_DRAG_TYPE).toBe('application/x-nomi-file');
		const onOpen = vi.fn();
		const onAskFile = vi.fn();
		const onAskLines = vi.fn();
		const onSave = vi.fn().mockResolvedValue(true);
		vi.spyOn(navigator.clipboard, 'writeText').mockResolvedValue();

		const host = inRoot(920, 680, 'dark');
		await render(CodeBrowser, {
			target: host,
			props: {
				tree,
				path: 'src/App.svelte',
				meta: 'read-only · 3 lines',
				lines,
				content,
				editable: true,
				followLine: 2,
				followName: 'Sari',
				cursors: [{ id: 'u2', name: 'Sari', x: 50, y: 40, tone: 'teal' }],
				onOpen,
				onAskFile,
				onAskLines,
				onSave,
			},
		});

		await expect.element(page.getByRole('treeitem', { name: /App\.svelte/ })).toHaveAttribute('aria-selected', 'true');
		expect(host.querySelector('[data-token="keyword"]')).not.toBeNull();
		expect(host.querySelector('[data-follow-badge]')?.textContent).toContain('Sari');
		expect(host.querySelector('[data-peer-cursor]')).not.toBeNull();

		const draggableFile = page.getByRole('treeitem', { name: /menu\.ts/ }).element() as HTMLElement;
		expect(draggableFile.draggable).toBe(true);
		const dt = new DataTransfer();
		draggableFile.dispatchEvent(new DragEvent('dragstart', { bubbles: true, dataTransfer: dt }));
		expect(dt.getData(FILE_DRAG_TYPE)).toBe('src/menu.ts');

		const copyBtn = host.querySelector('[data-code-copy]') as HTMLElement;
		const copyW = Math.round(copyBtn.getBoundingClientRect().width);
		await userEvent.click(page.elementLocator(copyBtn));
		expect(Math.round(copyBtn.getBoundingClientRect().width)).toBe(copyW);

		expect(host.querySelector('.cb-ask-btn')).toBeNull();
		const line2AskBtn = host.querySelector('[data-line="2"] .cb-line-ask') as HTMLButtonElement | null;
		expect(line2AskBtn).not.toBeNull();
		expect(line2AskBtn?.getAttribute('aria-label')).toBe('Ask Koda about line 2');
		expect(getComputedStyle(line2AskBtn!).cursor).toBe('pointer');
		await userEvent.click(page.elementLocator(line2AskBtn!));
		expect(onAskLines).toHaveBeenCalledWith(2, 2);

		const line2 = page.getByRole('button', { name: 'Line 2', exact: true });
		(line2.element() as HTMLElement).focus();
		await userEvent.keyboard('{Enter}');
		await userEvent.keyboard('{Shift>}{ArrowDown}{/Shift}');
		await expect.element(page.getByRole('button', { name: 'Line 3', exact: true })).toHaveAttribute('aria-pressed', 'true');
		await userEvent.click(page.getByRole('button', { name: 'Ask Koda about lines 2–3' }));
		expect(onAskLines).toHaveBeenCalledWith(2, 3);
	});

	it('stacks cleanly on mobile 390px and 320px with >=44px controls, >=16px editor, data-nv-scroll, and zero overflow', async () => {
		await page.viewport(390, 844);
		for (const width of [390, 320]) {
			const host = inRoot(width, 680, 'light');
			await render(CodeBrowser, {
				target: host,
				props: {
					tree,
					path: 'src/App.svelte',
					lines: [
						[{ text: 'const longUrl = "https://warungkopinusantara.co.id/assets/menu-item-very-long-unbreakable-identifier-2026.webp";', kind: 'string' as const }],
					],
					content: 'const longUrl = "https://warungkopinusantara.co.id/assets/menu-item-very-long-unbreakable-identifier-2026.webp";',
					editable: true,
					onSave: vi.fn().mockResolvedValue(true),
					onAskFile: vi.fn(),
					onAskLines: vi.fn(),
				},
			});

			const scrollRegion = host.querySelector('.cb-code-scroll[data-nv-scroll]') as HTMLElement;
			expect(scrollRegion).not.toBeNull();
			expect(scrollRegion.getAttribute('tabindex')).toBe('0');

			const pickerBtn = page.getByRole('button', { name: /Files/i });
			expect(pickerBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(host.textContent).not.toContain('Ask Koda about this file');
			const editBtn = page.getByRole('button', { name: 'Edit' });
			expect(editBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			await userEvent.click(page.getByRole('button', { name: 'Edit' }));
			const textarea = host.querySelector('textarea') as HTMLTextAreaElement;
			expect(textarea).not.toBeNull();
			expect(parseFloat(getComputedStyle(textarea).fontSize)).toBeGreaterThanOrEqual(16);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});

	it('covers empty, loading, sanitized error, binary, create, delete, and import dialog states', async () => {
		await page.viewport(1280, 800);
		const onRetry = vi.fn();
		const errHost = inRoot(840, 600, 'dark');
		await render(CodeBrowser, {
			target: errHost,
			props: {
				tree: [],
				path: 'src/broken.ts',
				lines: [],
				error: '500 · internal_server_error: failed to read blob',
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
				onRetry,
			},
		});
		expect(errHost.textContent).not.toMatch(/\b500\b|internal_server_error/);
		await userEvent.click(page.getByRole('button', { name: 'Try again' }));
		expect(onRetry).toHaveBeenCalledTimes(1);
		errHost.remove();

		const loadHost = inRoot(840, 600, 'light');
		await render(CodeBrowser, {
			target: loadHost,
			props: {
				tree,
				path: 'src/App.svelte',
				lines: [],
				content: null,
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
			},
		});
		expect(loadHost.querySelectorAll('.nv-skel').length).toBeGreaterThanOrEqual(3);
		loadHost.remove();

		const onImportUrl = vi.fn().mockResolvedValue({ ok: true, imported: 1 });
		const onCreate = vi.fn().mockResolvedValue(true);
		const onDelete = vi.fn().mockResolvedValue(true);
		const actHost = inRoot(920, 640, 'dark');
		await render(CodeBrowser, {
			target: actHost,
			props: {
				tree,
				path: 'src/App.svelte',
				lines,
				content,
				editable: true,
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
				onCreate,
				onDelete,
				onImportUrl,
			},
		});

		await userEvent.click(page.getByRole('button', { name: 'Import' }));
		await expect.element(page.getByRole('dialog', { name: 'Import code' })).toBeVisible();
		await userEvent.click(page.getByRole('radio', { name: 'From link' }));
		await userEvent.fill(page.getByRole('textbox', { name: 'File or archive URL' }), 'https://github.com/nomi/demo/blob/main/app.ts');
		await userEvent.click(page.getByRole('button', { name: 'Import code' }));
		expect(onImportUrl).toHaveBeenCalledWith('https://github.com/nomi/demo/blob/main/app.ts', '');
		actHost.remove();
	});
});

describe('TurnQueueTray', () => {
	it('collapses when idle and enforces asks.e2e.ts queue + ApprovalCard publish request contracts', async () => {
		await page.viewport(1280, 800);
		const emptyHost = inRoot(460, 400, 'dark');
		await render(TurnQueueTray, {
			target: emptyHost,
			props: {
				asks: [{ id: 'a1', text: 'One running ask', who: { name: 'Mario Prasetyo', initials: 'MP' }, state: 'running', meta: 'Mario Prasetyo · running' }],
				requests: [],
			},
		});
		expect(emptyHost.querySelector('[role="region"]')).toBeNull();
		emptyHost.remove();

		const onFirst = vi.fn();
		const onRemove = vi.fn();
		const onApprove = vi.fn();
		const onDecline = vi.fn();
		const onReview = vi.fn();

		const host = inRoot(480, 760, 'dark');
		await render(TurnQueueTray, {
			target: host,
			props: {
				asks: [
					{ id: 'a1', text: 'Rename the shop', who: { name: 'Mario Prasetyo', initials: 'MP' }, state: 'running', meta: 'Mario Prasetyo · running', elapsed: '00:21' },
					{ id: 'a2', text: 'Make Pre-order green', who: { name: 'Mario Prasetyo', initials: 'MP' }, state: 'next', meta: 'Mario Prasetyo · next' },
					{ id: 'a3', text: 'Add Makanan section', who: { name: 'Sari Wulandari', initials: 'SW', tone: 'teal' }, state: 'queued', meta: 'Sari Wulandari · waiting' },
				],
				movableIndex: 2,
				requests: [
					{
						id: 'r1',
						requestedByName: 'Sari Wulandari',
						meta: '2 files · asked 14:04',
						filesCount: 2,
						askSummary: 'Add Makanan section with nasi uduk',
						status: 'pending',
					},
				],
				askBuilt: {
					authorName: 'Sari',
					filesCount: 2,
					testsPassed: true,
				},
				onFirst,
				onRemove,
				onApprove,
				onDecline,
				onReview,
			},
		});

		const queueRegion = page.getByRole('region', { name: '3 asks in line' });
		await expect.element(queueRegion).toBeVisible();
		await expect.element(queueRegion.getByText('Koda is building')).toBeVisible();
		await expect.element(queueRegion.getByText('00:21')).toBeVisible();
		await expect.element(queueRegion.getByText('Mario Prasetyo · next')).toBeVisible();
		await expect.element(queueRegion.getByText('Sari Wulandari · waiting')).toBeVisible();

		await userEvent.click(queueRegion.getByRole('button', { name: /Do Sari.?s first/ }));
		expect(onFirst).toHaveBeenCalledWith(2);

		const removeButtons = host.querySelectorAll('button[aria-label="Remove from queue"]');
		expect(removeButtons).toHaveLength(2);
		await userEvent.click(page.elementLocator(removeButtons[0] as HTMLElement));
		expect(onRemove).toHaveBeenCalledWith(1);

		const reqCard = host.querySelector('section.ap-card') as HTMLElement;
		expect(reqCard).not.toBeNull();
		expect(reqCard.textContent).toMatch(/Sari.s change is ready to publish/);
		expect(reqCard.textContent).toMatch(/asked 14:04/);
		await userEvent.click(page.getByRole('button', { name: 'Publish' }));
		expect(onApprove).toHaveBeenCalledWith('r1');
		await userEvent.click(page.getByRole('button', { name: 'Review in preview', exact: true }));
		expect(onReview).toHaveBeenCalledTimes(1);
		await userEvent.click(page.getByRole('button', { name: 'Decline Sari Wulandari’s request' }));
		expect(onDecline).toHaveBeenCalledWith('r1');

		expect(host.textContent).toContain('2 files');
		expect(host.textContent).toContain('tests pass');
	});

	it('supports member Ask to publish / Take it back flow and <=440px mobile touch geometry at 390px and 320px', async () => {
		await page.viewport(390, 844);
		const onAskPublish = vi.fn();
		const onCancelRequest = vi.fn();

		for (const width of [360, 320]) {
			const host = inRoot(width, 760, 'light');
			await render(TurnQueueTray, {
				target: host,
				props: {
					role: 'member',
					canAskPublish: true,
					asks: [
						{ id: 'a1', text: 'Update header', who: { name: 'Mario', initials: 'MP' }, state: 'running', meta: 'Mario · running', elapsed: '00:14' },
						{ id: 'a2', text: 'Add Es Teh', who: { name: 'Sari', initials: 'SW', tone: 'teal' }, state: 'next', meta: 'Sari · next' },
					],
					myRequest: {
						id: 'r-mine',
						requestedByName: 'Sari Wulandari',
						meta: '1 file · asked 14:10',
						status: 'pending',
					},
					askBuilt: {
						authorName: 'Sari Wulandari',
						filesCount: 4,
						testsPassed: true,
						summary: 'Built in preview and ready for review',
					},
					onAskPublish,
					onCancelRequest,
				},
			});

			const builtLead = host.querySelector('.tqt-built-lead') as HTMLElement;
			expect(builtLead).not.toBeNull();
			expect(builtLead.getBoundingClientRect().width).toBeGreaterThanOrEqual(220);

			const copyBox = host.querySelector('.tqt-q-copy') as HTMLElement;
			expect(copyBox).not.toBeNull();
			expect(copyBox.getBoundingClientRect().width).toBeGreaterThanOrEqual(200);

			const askedBtn = page.getByRole('button', { name: 'Asked to publish' });
			expect(askedBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);

			await userEvent.click(askedBtn);
			await expect.element(page.getByRole('dialog', { name: 'You asked to publish' })).toBeVisible();
			const cancelBtn = page.getByRole('button', { name: 'Take it back' });
			expect(cancelBtn.element().getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			await userEvent.click(cancelBtn);
			expect(onCancelRequest).toHaveBeenCalledWith('r-mine');
			host.remove();
		}
	});
});

describe('Audit #44 regressions (CodeBrowser mobile edit & header, ChatView pane theme & quote dismiss)', () => {
	it('places Delete on the title row at 390px, keeps 1:1 gutter line height without wrapping at 320px Edit, and hides PeerCursor while editing', async () => {
		await page.viewport(390, 844);
		const onSave = vi.fn(async () => true);
		const onDelete = vi.fn(async () => true);
		const host = inRoot(390, 780, 'dark');
		await render(CodeBrowser, {
			target: host,
			props: {
				tree: [{ name: 'App.svelte', depth: 0, kind: 'file', path: 'src/App.svelte', active: true }],
				path: 'src/App.svelte',
				meta: '4 lines',
				lines: [
					[{ text: 'const header = "Warung Kopi Kita Specialty Roasters & Bakery";', kind: 'string' }],
					[{ text: 'const price = 18000;', kind: 'number' }],
				],
				editable: true,
				content: 'const header = "Warung Kopi Kita Specialty Roasters & Bakery";\nconst price = 18000;\nconst open = true;\nconst tax = 0.1;',
				cursors: [{ id: 'c1', name: 'Sari', x: 50, y: 40, unit: 'percent', tone: 'orange', active: true }],
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
				onSave,
				onDelete,
			},
		});

		const headId = host.querySelector('.cb-head-id') as HTMLElement;
		const headActions = host.querySelector('.cb-head-actions') as HTMLElement;
		const delBtn = headId.querySelector('button[aria-label="Delete file"]') as HTMLElement | null;
		expect(delBtn).not.toBeNull();
		expect(delBtn!.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
		expect(delBtn!.getBoundingClientRect().width).toBeGreaterThanOrEqual(44);
		expect(headActions.querySelector('button[aria-label="Delete file"]')).toBeNull();
		expect(headActions.children.length).toBe(2);

		host.remove();

		await page.viewport(320, 568);
		const editHost = inRoot(320, 568, 'dark');
		await render(CodeBrowser, {
			target: editHost,
			props: {
				tree: [{ name: 'App.svelte', depth: 0, kind: 'file', path: 'src/App.svelte', active: true }],
				path: 'src/App.svelte',
				meta: '4 lines',
				lines: [
					[{ text: 'const header = "Warung Kopi Kita Specialty Roasters & Bakery";', kind: 'string' }],
					[{ text: 'const price = 18000;', kind: 'number' }],
				],
				editable: true,
				content: 'const header = "Warung Kopi Kita Specialty Roasters & Bakery";\nconst price = 18000;\nconst open = true;\nconst tax = 0.1;',
				cursors: [{ id: 'c1', name: 'Sari', x: 50, y: 40, unit: 'percent', tone: 'orange', active: true }],
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
				onSave,
				onDelete,
			},
		});

		expect(editHost.querySelector('[data-peer-cursor-host]')).not.toBeNull();
		await userEvent.click(page.getByRole('button', { name: 'Edit' }));
		await tick();

		expect(editHost.querySelector('[data-peer-cursor-host]')).toBeNull();
		const textarea = editHost.querySelector('.cb-editor-input') as HTMLTextAreaElement;
		const firstLn = editHost.querySelector('.cb-editor-ln') as HTMLElement;
		expect(textarea).not.toBeNull();
		expect(firstLn).not.toBeNull();
		const taStyle = getComputedStyle(textarea);
		expect(taStyle.whiteSpace).toBe('pre');
		expect(parseFloat(taStyle.fontSize)).toBeGreaterThanOrEqual(16);
		expect(Math.abs(parseFloat(taStyle.lineHeight) - firstLn.getBoundingClientRect().height)).toBeLessThanOrEqual(1);
		editHost.remove();
	});

	it('respects data.theme = "dark" in ChatView pane={true} mode and sizes mobile quote dismiss >=44px', async () => {
		await page.viewport(390, 844);
		const host = inRoot(390, 760, 'dark');
		const mockData = {
			title: 'Kopi Kita',
			meta: 'Kopi Kita',
			theme: 'dark',
			chat: {
				id: 'chat-pane-1',
				title: 'Kopi Kita',
				meta: 'Kopi Kita',
				pinned: false,
				inProjectId: 'proj-1',
				chatType: null,
				parentSessionId: null,
				parentTitle: null,
				externalRefId: null,
				subSessionCount: 0,
			},
			subSessions: [],
			messages: [
				{
					id: 'm1',
					role: 'user',
					content: 'Add WhatsApp button',
					content_html: '<p>Add WhatsApp button</p>',
					created_at: '2026-12-18T10:00:00Z',
					author_name: 'Sari Wulandari',
				},
				{
					id: 'm2',
					role: 'assistant',
					content: 'Added the WhatsApp button.',
					content_html: '<p>Added the WhatsApp button.</p>',
					created_at: '2026-12-18T10:00:10Z',
					agent_display_name: 'Koda',
				},
			],
			hasOlder: false,
			projects: [],
			thinking: 'medium',
			models: { groups: [], selected: null },
			model: null,
			agentStatus: null,
			genUiEnabled: false,
			fromSupport: false,
			crew: { rows: [] },
			usage: null,
		} as unknown as ChatPageData & Pick<Shell, 'crew' | 'usage'>;

		await render(ChatView, {
			target: host,
			props: {
				data: mockData,
				pane: true,
				quote: {
					file: 'src/App.svelte',
					range: 'L2–3',
					snippet: 'const price = 18000;',
					text: 'src/App.svelte:2-3',
				},
				onunquote: vi.fn(),
			},
		});

		const chatRoot = host.querySelector('[data-nv-root]') as HTMLElement;
		expect(chatRoot).not.toBeNull();
		expect(chatRoot.getAttribute('data-theme')).toBe('dark');

		const closeBtn = host.querySelector('button[aria-label="Remove quote"]') as HTMLElement;
		expect(closeBtn).not.toBeNull();
		const rect = closeBtn.getBoundingClientRect();
		expect(rect.width).toBeGreaterThanOrEqual(44);
		expect(rect.height).toBeGreaterThanOrEqual(44);
	});
});

describe('Code Chat & Queue polish regressions', () => {
	const toSrgb = (color: string): [number, number, number] => {
		const ctx = document.createElement('canvas').getContext('2d')!;
		ctx.fillStyle = color;
		ctx.fillRect(0, 0, 1, 1);
		const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
		return [r / 255, g / 255, b / 255];
	};

	const relLum = ([r, g, b]: [number, number, number]) => {
		const lin = (c: number) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
		return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
	};

	const contrastRatio = (fg: string, bg: string) => {
		const l1 = relLum(toSrgb(fg));
		const l2 = relLum(toSrgb(bg));
		return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
	};

	it('keeps CodeBrowser line numbers sticky, resets editor scrollLeft, removes raw green outline, fixes dark Save contrast, supports soft wrap, removes duplicate filename, and hides ⌘S hint on touch', async () => {
		await page.viewport(320, 640);
		const longLine = 'export const warungMenu = "https://warungkopinusantara.co.id/assets/menu-item-very-long-unbreakable-identifier-2026.webp";';
		const host = inRoot(320, 640, 'dark');
		await render(CodeBrowser, {
			target: host,
			props: {
				tree: [{ name: 'App.svelte', depth: 0, kind: 'file', path: 'src/App.svelte', active: true }],
				path: 'src/App.svelte',
				lines: [[{ text: longLine, kind: 'string' }], [{ text: 'const price = 18000;', kind: 'number' }]],
				content: `${longLine}\nconst price = 18000;`,
				editable: true,
				onSave: vi.fn(async () => true),
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
			},
		});

		expect(host.querySelector('.cb-mobile-picker-path')).toBeNull();
		const lnBtn = host.querySelector('.cb-ln-btn') as HTMLElement;
		expect(getComputedStyle(lnBtn).position).toBe('sticky');

		const wrapBtn = page.getByRole('button', { name: /Wrap/i });
		await userEvent.click(wrapBtn);
		expect(getComputedStyle(host.querySelector('.cb-code-text') as HTMLElement).whiteSpace).toBe('pre-wrap');
		await userEvent.click(wrapBtn);
		expect(getComputedStyle(host.querySelector('.cb-code-text') as HTMLElement).whiteSpace).toBe('pre');

		const touchHint = host.querySelector('.cb-hint-touch') as HTMLElement;
		expect(touchHint).not.toBeNull();
		expect(touchHint.textContent).not.toMatch(/⌘S|Ctrl\+S/);

		await userEvent.click(page.getByRole('button', { name: 'Edit' }));
		await tick();
		const textarea = host.querySelector('.cb-editor-input') as HTMLTextAreaElement;
		expect(textarea.scrollLeft).toBe(0);
		textarea.focus();
		expect(textarea.classList.contains('outline-none')).toBe(true);
		expect(getComputedStyle(textarea).outlineStyle).toBe('none');

		const saveBtn = page.getByRole('button', { name: 'Save' }).element() as HTMLButtonElement;
		const saveStyles = getComputedStyle(saveBtn);
		expect(parseFloat(saveStyles.opacity)).toBeGreaterThanOrEqual(0.95);
		expect(contrastRatio(saveStyles.color, saveStyles.backgroundColor)).toBeGreaterThanOrEqual(4.5);
		host.remove();
	});

	it('keeps collapsible file tree toggle available at tablet container width 640px', async () => {
		await page.viewport(820, 1180);
		const host = inRoot(640, 680, 'light');
		await render(CodeBrowser, {
			target: host,
			props: {
				tree: [
					{ name: 'src', depth: 0, kind: 'folder', path: 'src' },
					{ name: 'App.svelte', depth: 1, kind: 'file', path: 'src/App.svelte', active: true },
				],
				path: 'src/App.svelte',
				lines: [[{ text: 'const ok = true;', kind: 'keyword' }]],
				content: 'const ok = true;',
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
			},
		});

		const toggle = page.getByRole('button', { name: 'Hide file tree' });
		await expect.element(toggle).toBeVisible();
		await userEvent.click(toggle);
		await expect.element(page.getByRole('button', { name: 'Show file tree' })).toBeVisible();
		host.remove();
	});

	it('prevents narrow desktop toolbar overlap between path/meta cluster and action buttons at 580px, 620px, and 740px', async () => {
		await page.viewport(1280, 800);
		for (const [width, collapseTree, theme] of [
			[580, true, 'dark'],
			[620, true, 'light'],
			[740, false, 'dark'],
		] as const) {
			const host = inRoot(width, 640, theme);
			await render(CodeBrowser, {
				target: host,
				props: {
					tree: [
						{ name: 'src', depth: 0, kind: 'folder', path: 'src' },
						{ name: 'SpecialtyRoasteryCard.svelte', depth: 1, kind: 'file', path: 'src/routes/menu/SpecialtyRoasteryCard.svelte', active: true },
					],
					path: 'src/routes/menu/SpecialtyRoasteryCard.svelte',
					meta: 'read-only · 142 lines',
					lines: [[{ text: 'export const shop = "Warung Kopi";', kind: 'keyword' }]],
					content: 'export const shop = "Warung Kopi";',
					editable: true,
					onSave: vi.fn(async () => true),
					onDelete: vi.fn(async () => true),
					onAskFile: vi.fn(),
					onAskLines: vi.fn(),
				},
			});

			if (collapseTree) {
				const collapseBtn = page.getByRole('button', { name: 'Hide file tree' });
				await userEvent.click(collapseBtn);
				await tick();
			}

			const headId = host.querySelector('.cb-head-id') as HTMLElement;
			const headActions = host.querySelector('.cb-head-actions') as HTMLElement;
			expect(headId).not.toBeNull();
			expect(headActions).not.toBeNull();

			const idStyle = getComputedStyle(headId);
			expect(idStyle.overflow).toBe('hidden');

			const idRect = headId.getBoundingClientRect();
			const actsRect = headActions.getBoundingClientRect();
			const separatedHoriz = idRect.right <= actsRect.left + 1 || actsRect.right <= idRect.left + 1;
			const separatedVert = idRect.bottom <= actsRect.top + 1 || actsRect.bottom <= idRect.top + 1;
			expect(separatedHoriz || separatedVert).toBe(true);

			for (const child of Array.from(headId.children) as HTMLElement[]) {
				const cr = child.getBoundingClientRect();
				expect(cr.right).toBeLessThanOrEqual(idRect.right + 1);
			}

			const actionBtns = Array.from(headActions.querySelectorAll('button')) as HTMLElement[];
			expect(actionBtns.length).toBeGreaterThanOrEqual(2);
			for (let i = 0; i < actionBtns.length; i++) {
				for (let j = i + 1; j < actionBtns.length; j++) {
					const a = actionBtns[i].getBoundingClientRect();
					const b = actionBtns[j].getBoundingClientRect();
					const horizSep = a.right <= b.left + 1 || b.right <= a.left + 1;
					const vertSep = a.bottom <= b.top + 1 || b.bottom <= a.top + 1;
					expect(horizSep || vertSep).toBe(true);
				}
			}

			expect(host.scrollWidth).toBeLessThanOrEqual(host.clientWidth);
			host.remove();
		}
	});

	it('removes orphaned middot, uses sans-serif names with monospace timers, and stretches member Ask button at 320px in TurnQueueTray', async () => {
		await page.viewport(320, 740);
		const host = inRoot(320, 740, 'dark');
		await render(TurnQueueTray, {
			target: host,
			props: {
				role: 'member',
				canAskPublish: true,
				asks: [
					{ id: 'a1', text: 'Build menu', who: { name: 'Mario Prasetyo', initials: 'MP' }, state: 'running', meta: 'Mario Prasetyo · running', elapsed: '00:42' },
					{ id: 'a2', text: 'Add footer', who: { name: 'Sari Wulandari', initials: 'SW', tone: 'teal' }, state: 'next', meta: 'Sari Wulandari · next' },
				],
				requests: [
					{
						id: 'r-blank',
						requestedByName: 'Sari Wulandari',
						meta: '   ',
						status: 'pending',
					},
				],
				onAskPublish: vi.fn(),
				onReview: vi.fn(),
			},
		});

		const sep = host.querySelector('.ap-sep') as HTMLElement | null;
		expect(sep === null || getComputedStyle(sep).display === 'none').toBe(true);
		const previewBtn = page.getByRole('button', { name: 'Review in preview', exact: true });
		await expect.element(previewBtn).toBeVisible();

		const sub = host.querySelector('.tqt-q-sub') as HTMLElement;
		expect(getComputedStyle(sub).fontFamily).not.toContain('monospace');
		const elapsed = host.querySelector('.tqt-elapsed') as HTMLElement;
		expect(getComputedStyle(elapsed).fontFamily).toContain('monospace');
		expect(getComputedStyle(elapsed).fontVariantNumeric).toContain('tabular-nums');

		const askBtn = page.getByRole('button', { name: 'Ask to publish' }).element() as HTMLElement;
		expect(askBtn.getBoundingClientRect().width).toBeGreaterThanOrEqual(280);
		host.remove();
	});

	it('renders assistant bodies reliably (HTML and plain content fallback) and ensures high-contrast dark Send button in ChatView pane mode', async () => {
		await page.viewport(390, 844);
		const host = inRoot(390, 760, 'dark');
		const mockData = {
			title: 'Kopi Kita',
			meta: 'Kopi Kita',
			theme: 'dark',
			chat: {
				id: 'chat-pane-2',
				title: 'Kopi Kita',
				meta: 'Kopi Kita',
				pinned: false,
				inProjectId: 'proj-1',
				chatType: null,
				parentSessionId: null,
				parentTitle: null,
				externalRefId: null,
				subSessionCount: 0,
			},
			subSessions: [],
			messages: [
				{
					id: 'u1',
					sender: 'user',
					content: 'Add QRIS badge',
					content_html: '<p>Add QRIS badge</p>',
					content_blocks: [],
					created_at: '2026-12-18T10:00:00Z',
					my_feedback: null,
					agent_display_name: null,
					memory_count: 0,
				},
				{
					id: 'a1',
					sender: 'assistant',
					content: 'Added the QRIS badge in HTML.',
					content_html: '<p>Added the QRIS badge in HTML.</p>',
					content_blocks: [],
					created_at: '2026-12-18T10:00:05Z',
					my_feedback: null,
					agent_display_name: 'Koda',
					memory_count: 0,
				},
				{
					id: 'a2',
					sender: 'assistant',
					content: 'Fallback body without HTML.',
					content_html: '',
					content_blocks: [],
					created_at: '2026-12-18T10:00:10Z',
					my_feedback: null,
					agent_display_name: 'Koda',
					memory_count: 0,
				},
			],
			hasOlder: false,
			projects: [],
			thinking: 'medium',
			models: { groups: [], selected: null },
			model: null,
			agentStatus: null,
			genUiEnabled: false,
			fromSupport: false,
			crew: { rows: [] },
			usage: null,
		} as unknown as ChatPageData & Pick<Shell, 'crew' | 'usage'>;

		await render(ChatView, {
			target: host,
			props: {
				data: mockData,
				pane: true,
			},
		});

		const bodies = host.querySelectorAll('.cv-v4-rbody');
		expect(bodies.length).toBe(2);
		expect(bodies[0].textContent).toContain('Added the QRIS badge in HTML.');
		expect(bodies[1].textContent).toContain('Fallback body without HTML.');

		const sendBtn = host.querySelector('.ac-send-btn') as HTMLButtonElement;
		expect(sendBtn).not.toBeNull();
		const sendStyle = getComputedStyle(sendBtn);
		expect(contrastRatio(sendStyle.color, sendStyle.backgroundColor)).toBeGreaterThanOrEqual(4.5);

		const input = host.querySelector('.ac-input') as HTMLTextAreaElement;
		expect(parseFloat(getComputedStyle(input).fontSize)).toBeGreaterThanOrEqual(16);
		host.remove();
	});

	it('renders ChatView pane={true} composer with /redesign 2-row stacked layout, quiet idle border, and rounded-square send button', async () => {
		const baseData = {
			title: 'Kopi Kita',
			meta: 'Kopi Kita',
			theme: 'dark',
			chat: {
				id: 'chat-pane-stacked',
				title: 'Kopi Kita',
				meta: 'Kopi Kita',
				pinned: false,
				inProjectId: 'proj-1',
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
			models: { groups: [], selected: null },
			model: null,
			agentStatus: null,
			genUiEnabled: false,
			fromSupport: false,
			crew: { rows: [] },
			usage: null,
		} as unknown as ChatPageData & Pick<Shell, 'crew' | 'usage'>;

		for (const [vw, hostW, theme] of [
			[1280, 420, 'dark'],
			[1280, 350, 'light'],
			[390, 390, 'dark'],
		] as const) {
			await page.viewport(vw, 800);
			const host = inRoot(hostW, 760, theme);
			await render(ChatView, {
				target: host,
				props: {
					data: { ...baseData, theme } as unknown as ChatPageData & Pick<Shell, 'crew' | 'usage'>,
					pane: true,
				},
			});

			const shell = host.querySelector('[data-nv-composer][data-composer-layout="stacked"]') as HTMLElement | null;
			expect(shell).not.toBeNull();
			const inner = shell!.querySelector('[data-nv-composer-inner]') as HTMLElement;
			const textarea = shell!.querySelector('.ac-input') as HTMLTextAreaElement;
			const bar = shell!.querySelector('.ac-stacked-bar') as HTMLElement | null;
			const sendBtn = shell!.querySelector('.ac-send-btn') as HTMLButtonElement;
			expect(inner).not.toBeNull();
			expect(textarea).not.toBeNull();
			expect(bar).not.toBeNull();
			expect(sendBtn).not.toBeNull();

			const innerRect = inner.getBoundingClientRect();
			const textareaRect = textarea.getBoundingClientRect();
			const barRect = bar!.getBoundingClientRect();
			expect(textareaRect.width).toBeGreaterThanOrEqual(innerRect.width - 32);
			expect(barRect.top).toBeGreaterThanOrEqual(textareaRect.bottom - 2);

			const shellStyle = getComputedStyle(shell!);
			expect(parseFloat(shellStyle.borderRadius)).toBeLessThanOrEqual(18);
			expect(getComputedStyle(sendBtn).borderRadius).toBe('8px');

			textarea.blur();
			await new Promise((r) => setTimeout(r, 220));
			expect(document.activeElement).not.toBe(textarea);
			expect(getComputedStyle(shell!).boxShadow).toBe('none');

			textarea.focus();
			await new Promise((r) => setTimeout(r, 220));
			expect(getComputedStyle(shell!).boxShadow).not.toBe('none');
			host.remove();
		}
	});

	it('shows model selector in stacked Build Composer on 350px desktop and 390px mobile, and omits duplicate Working status in live reply header', async () => {
		const modelGroups = [
			{
				id: 'nomi-credits',
				source: 'nomi',
				provider_id: 'nomi',
				has_logo: false,
				label: 'Nomi Credits',
				connection_id: null,
				error: null,
				models: [
					{ key: 'admin:deepseek-v4', label: 'DeepSeek V4 Flash', model_id: 'deepseek-v4-flash', free: true, enabled: true },
					{ key: 'admin:claude-sonnet', label: 'Claude Sonnet 4.5', model_id: 'claude-sonnet-4-5', free: false, enabled: true },
				],
			},
		];
		const chosenModel = {
			key: 'admin:deepseek-v4',
			label: 'DeepSeek V4 Flash',
			model_id: 'deepseek-v4-flash',
			provider_id: 'nomi',
			provider_label: 'Nomi Credits',
			has_logo: false,
			chat_only: false,
		};
		const liveData = {
			theme: 'light',
			chat: {
				id: 'chat-build-live',
				title: 'Warung Kopi',
				meta: 'Warung Kopi',
				pinned: false,
				inProjectId: 'proj-1',
				chatType: 'project',
				parentSessionId: null,
				parentTitle: null,
				externalRefId: null,
				subSessionCount: 0,
			},
			subSessions: [],
			messages: [],
			hasOlder: false,
			projects: [],
			thinking: 'high',
			models: { groups: modelGroups, current: chosenModel },
			model: chosenModel,
			agentStatus: {
				agent_session_id: 'as-1',
				agent_type: 'nomi',
				current_phase: 'working',
				current_phase_detail: null,
			},
			genUiEnabled: false,
			fromSupport: false,
			crew: { rows: [] },
			usage: null,
		} as unknown as ChatPageData & Pick<Shell, 'crew' | 'usage'>;

		await page.viewport(1280, 800);
		const deskHost = inRoot(350, 760, 'light');
		await render(ChatView, {
			target: deskHost,
			props: { data: liveData, pane: true },
		});

		const modelName = deskHost.querySelector('.ac-stacked .mp-trigger-name') as HTMLElement | null;
		expect(modelName).not.toBeNull();
		expect(getComputedStyle(modelName!).display).not.toBe('none');
		expect(modelName!.textContent?.trim()).toBe('DeepSeek V4 Flash');

		await userEvent.click(deskHost.querySelector('.ac-stacked .mp-trigger') as HTMLButtonElement);
		await tick();
		const mpPanel = deskHost.querySelector('.mp-pop') as HTMLElement | null;
		expect(mpPanel).not.toBeNull();
		expect(mpPanel!.getBoundingClientRect().right).toBeLessThanOrEqual(deskHost.getBoundingClientRect().right + 1);
		expect(mpPanel!.getBoundingClientRect().left).toBeGreaterThanOrEqual(deskHost.getBoundingClientRect().left - 1);

		const liveReply = deskHost.querySelector('article.cv-v4-reply') as HTMLElement | null;
		expect(liveReply).not.toBeNull();
		expect(liveReply!.querySelector('.cv-v4-live-step')).not.toBeNull();
		const rmeta = liveReply!.querySelector('.cv-v4-rmeta') as HTMLElement | null;
		expect(rmeta?.textContent?.trim() ?? '').not.toMatch(/Working|Bekerja/i);
		deskHost.remove();

		await page.viewport(390, 844);
		const mobHost = inRoot(390, 760, 'light');
		await render(ChatView, {
			target: mobHost,
			props: { data: liveData, pane: true },
		});

		const mobModelBtn = mobHost.querySelector('.ac-stacked-bar .ac-model-pill') as HTMLButtonElement | null;
		expect(mobModelBtn).not.toBeNull();
		expect(mobModelBtn!.textContent).toContain('DeepSeek V4 Flash');
		expect(parseFloat(getComputedStyle(mobHost.querySelector('.ac-input')!).fontSize)).toBeGreaterThanOrEqual(16);
		mobHost.remove();
	});

	it('renders /redesign flush CodeBrowser with single-row desktop header, elevated active row, hidden read-mode footer, and sans-serif PreviewStage URL bar', async () => {
		await page.viewport(1280, 800);
		const codeHost = inRoot(740, 640, 'light');
		await render(CodeBrowser, {
			target: codeHost,
			props: {
				tree: [
					{ name: 'src', depth: 0, kind: 'folder', path: 'src' },
					{ name: 'App.svelte', depth: 1, kind: 'file', path: 'src/App.svelte', active: true },
				],
				path: 'src/App.svelte',
				meta: 'read-only · 18 lines',
				lines: [[{ text: 'const ok = true;', kind: 'keyword' }]],
				content: 'const ok = true;',
				editable: true,
				onSave: vi.fn(async () => true),
				onDelete: vi.fn(async () => true),
				onAskFile: vi.fn(),
				onAskLines: vi.fn(),
			},
		});

		const shell = codeHost.querySelector('.cb-shell') as HTMLElement;
		expect(getComputedStyle(shell).borderTopWidth).toBe('0px');
		expect(getComputedStyle(shell).borderRadius).toBe('0px');

		const head = codeHost.querySelector('.cb-head') as HTMLElement;
		expect(head.getBoundingClientRect().height).toBeLessThanOrEqual(52);

		const foot = codeHost.querySelector('.cb-foot') as HTMLElement;
		expect(getComputedStyle(foot).display).toBe('none');

		expect(codeHost.querySelector('.cb-ask-btn')).toBeNull();
		const lineAskBtn = codeHost.querySelector('.cb-line-ask') as HTMLElement | null;
		expect(lineAskBtn).not.toBeNull();
		expect(getComputedStyle(lineAskBtn!).borderTopColor).not.toBe(
			getComputedStyle(codeHost.querySelector('.cb-copy-btn')!).borderTopColor,
		);
		codeHost.remove();

		const pvHost = inRoot(740, 640, 'light');
		await render(PreviewStage, {
			target: pvHost,
			props: {
				title: 'Warung Kopi',
				frameUrl: 'about:blank',
				shownUrl: 'warung-kopi.apps.nomi.build',
				openUrl: 'https://warung-kopi.apps.nomi.build',
				liveLabel: 'Live',
				showAddressBar: true,
			},
		});
		const urlPill = pvHost.querySelector('.pvs-url-pill') as HTMLElement;
		expect(getComputedStyle(urlPill).fontFamily).not.toMatch(/monospace|Menlo|SFMono/i);
		pvHost.remove();
	});

	it.each([320, 390, 430])('keeps the phone preview toolbar to one row with the view buttons beside the address and no status word at %ipx', async (width) => {
		await page.viewport(width, 844);
		const pvHost = inRoot(width, 568, 'dark');
		await render(PreviewStage, {
			target: pvHost,
			props: {
				title: 'Warung Kopi',
				frameUrl: 'about:blank',
				shownUrl: 'warung-kopi-menu.apps.nomi.build',
				openUrl: 'https://warung-kopi-menu.apps.nomi.build',
				liveLabel: 'Live',
				showAddressBar: true,
				showDeviceSwitch: true,
				mobileLayout: true,
			},
		});
		const box = (selector: string) => pvHost.querySelector(selector)!.getBoundingClientRect();
		const [bar, reload, url, devices, status] = ['.pvs-bar', '.pvs-reload-btn', '.pvs-url-pill', '.pvs-device-group', '[data-sandbox-status]'].map(box);

		for (const part of [reload, devices]) expect(Math.abs(part.top + part.height / 2 - (url.top + url.height / 2))).toBeLessThanOrEqual(1);
		expect(devices.left).toBeGreaterThanOrEqual(url.right);
		expect(devices.right).toBeLessThanOrEqual(bar.right);
		expect(url.width).toBeGreaterThanOrEqual(150);
		expect(bar.height).toBeLessThanOrEqual(64);
		expect(Math.max(status.width, status.height), 'the status word is only for screen readers').toBeLessThanOrEqual(1);
		expect(pvHost.scrollWidth).toBeLessThanOrEqual(pvHost.clientWidth);
		pvHost.remove();
	});

});
