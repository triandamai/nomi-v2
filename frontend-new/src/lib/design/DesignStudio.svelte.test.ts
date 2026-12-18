import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import '$lib/ui/tokens.css';
import DesignStudio from './DesignStudio.svelte';
import {
	PREVIEW_SOURCE,
	type StudioDirectionSet,
	type StudioFeedback,
	type StudioPreview,
} from './designStudio';

const TOKEN = 'ab'.repeat(32);

const threeDirections: StudioDirectionSet = {
	version: 1,
	brief_version: 1,
	directions: [
		{
			id: 'warm-roastery',
			name: 'Warm Roastery',
			summary: 'Earthy coffee tones and warm editorial serif.',
			rationale: 'Inviting neighbourhood coffee shop feel.',
			trade_offs: ['Needs rich food photography'],
			palette: [
				{ name: 'Cream', hex: '#FAF7F2' },
				{ name: 'Espresso', hex: '#1C1917' },
				{ name: 'Amber', hex: '#B45309' },
			],
			typography: { heading: 'Fraunces', body: 'Inter' },
			layout: 'Hero story, menu board, quick WhatsApp order',
			recommended: true,
		},
		{
			id: 'sharp-swiss',
			name: 'Clean Counter',
			summary: 'High-contrast grid with clear menu pricing.',
			rationale: 'Fast mobile scanning during morning rush.',
			trade_offs: ['Less atmospheric'],
			palette: [
				{ name: 'Paper', hex: '#FFFFFF' },
				{ name: 'Ink', hex: '#09090B' },
				{ name: 'Emerald', hex: '#059669' },
			],
			typography: { heading: 'Space Grotesk', body: 'IBM Plex Sans' },
			layout: 'Two-column menu table and cart bar',
		},
		{
			id: 'night-brew',
			name: 'Evening Brew',
			summary: 'Moody dark slate with glowing warm highlights.',
			rationale: 'Stands out for late-night specialty coffee.',
			trade_offs: ['Lower contrast in bright sunlight'],
			palette: [
				{ name: 'Slate', hex: '#0F1115' },
				{ name: 'Milk', hex: '#F4F4F5' },
				{ name: 'Gold', hex: '#F59E0B' },
			],
			typography: { heading: 'Plus Jakarta Sans', body: 'Inter' },
			layout: 'Full-bleed visual showcase with floating order bar',
		},
	],
};

const htmlPreviews: StudioPreview[] = [
	{
		version: 1,
		direction_id: 'warm-roastery',
		title: 'Warung Kopi Kita',
		pages: [{ path: 'index.html', title: 'Home' }],
		elements: [{ id: 'hero', kind: 'section', label: 'Hero', pages: ['index.html'] }],
		preview_token: 'cd'.repeat(32),
		published_url: null,
		created_at: '2026-11-14T10:00:00Z',
	},
	{
		version: 2,
		direction_id: 'sharp-swiss',
		title: 'Warung Kopi Kita v2',
		pages: [
			{ path: 'index.html', title: 'Home' },
			{ path: 'menu/index.html', title: 'Menu' },
		],
		elements: [
			{ id: 'site-header', kind: 'component', label: 'Site header', pages: ['index.html', 'menu/index.html'] },
			{ id: 'hero', kind: 'section', label: 'Hero', pages: ['index.html'] },
			{ id: 'menu-grid', kind: 'section', label: 'Menu grid', pages: ['menu/index.html'] },
		],
		preview_token: TOKEN,
		published_url: null,
		created_at: '2026-11-15T10:00:00Z',
	},
];

const penVersion: StudioPreview = {
	version: 3,
	direction_id: 'warm-roastery',
	title: 'Warung Kopi Kita',
	pages: [{ path: 'canvas.pen', title: 'Directions' }],
	elements: [{ id: 'hero', kind: 'section', label: 'Hero', pages: ['canvas.pen'] }],
	preview_token: TOKEN,
	published_url: null,
	pen_files: ['canvas.pen'],
	created_at: '2026-12-15T06:00:00Z',
};

const threeFramePen = JSON.stringify({
	version: '1.0',
	children: [
		{ id: 'design-1', type: 'frame', name: 'Design 1', x: 0, y: 0, width: 1280, height: 800 },
		{ id: 'design-2', type: 'frame', name: 'Design 2', x: 1360, y: 0, width: 1280, height: 800 },
		{ id: 'design-3', type: 'frame', name: 'Design 3', x: 2720, y: 0, width: 1280, height: 800 },
	],
});

const openNote: StudioFeedback = {
	id: 'f1',
	number: 1,
	version: 2,
	level: 'section',
	page: 'index.html',
	element_id: 'hero',
	body: 'Make the headline shorter',
	pin: { x: 0.4, y: 0.3 },
	status: 'open',
	resolved_in_version: null,
	resolution: null,
	created_at: '2026-11-15T10:05:00Z',
	resolved_at: null,
};

function mountRoot(theme: 'dark' | 'light' = 'dark'): HTMLElement {
	const host = document.createElement('div');
	host.setAttribute('data-nv-root', '');
	host.setAttribute('data-theme', theme);
	host.style.width = '100vw';
	host.style.height = '100vh';
	document.body.innerHTML = '';
	document.body.style.margin = '0';
	document.body.append(host);
	return host;
}

describe('DesignStudio (v4)', () => {
	it('renders the calm Empty state with Sora mascot and back link when no design exists yet', async () => {
		await page.viewport(1280, 800);
		render(DesignStudio, {
			target: mountRoot('light'),
			props: { sessionId: 's1', directions: null, previews: [], feedback: [], approval: null },
		});

		await expect.element(page.getByTestId('studio-empty')).toBeVisible();
		await expect.element(page.getByText('No previews yet')).toBeVisible();
		const backLinks = document.querySelectorAll('a[href="/chat/s1"]');
		expect(backLinks.length).toBeGreaterThanOrEqual(1);
		expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
	});

	it('renders 3 skeleton direction cards in the Loading state while Sora crafts visual directions', async () => {
		await page.viewport(1280, 800);
		render(DesignStudio, {
			target: mountRoot('dark'),
			props: {
				sessionId: 's1',
				directions: null,
				previews: [],
				feedback: [],
				approval: null,
				soraActivity: {
					active: true,
					label: 'Generating 3 visual directions',
					targetId: null,
					tool: 'generate_visual_directions',
					tick: 1,
				},
			},
		});

		const skeleton = page.getByTestId('directions-skeleton');
		await expect.element(skeleton).toBeVisible();
		await expect.element(skeleton).toHaveAttribute('aria-busy', 'true');
		await expect.element(skeleton).toHaveTextContent('Design 1');
		await expect.element(skeleton).toHaveTextContent('Design 2');
		await expect.element(skeleton).toHaveTextContent('Design 3');
	});

	it('shows plain human Error recovery with zero raw HTTP codes when .pen fails, and retries cleanly', async () => {
		await page.viewport(1280, 800);
		const fetchSpy = vi.fn(async () => new Response('not found', { status: 404 }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			const alert = page.getByRole('alert');
			await expect.element(alert).toHaveTextContent('Couldn’t load this design');
			expect(document.body.textContent).not.toMatch(/\bHTTP\s*404\b|\b404\b/);

			fetchSpy.mockImplementation(async () => new Response(threeFramePen, { status: 200 }));
			await page.getByRole('button', { name: 'Try again' }).click();
			await vi.waitFor(() => expect(fetchSpy).toHaveBeenCalledTimes(2));
			await vi.waitFor(() => expect(document.querySelector('[role="alert"]')).toBeNull());
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('renders unreadable .pen error without raw codes when canvas file has no frames', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response('{}', { status: 200 })));
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			await expect.element(page.getByRole('alert')).toHaveTextContent('This version’s canvas file couldn’t be read');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('compares 3 directions, switches radio cards, and hands off via 1-click Build with Design X', async () => {
		await page.viewport(1280, 800);
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			if (url === '/chat/s1/api/design/select-and-build') {
				return new Response(
					JSON.stringify({
						approval: { version: 3, note: 'Selected Design 2', created_at: '2026-12-15T06:00:00Z' },
						handoff_version: 1,
						direction_id: 'sharp-swiss',
						delegated_to: 'coding',
						project_id: 'p1',
					}),
					{ status: 201, headers: { 'content-type': 'application/json' } },
				);
			}
			return new Response(JSON.stringify({ ok: true }), { status: 200 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			await expect.element(page.getByTestId('direction-picker-bar')).toBeVisible();
			await expect.element(page.getByTestId('direction-card-1')).toBeVisible();
			await expect.element(page.getByTestId('direction-card-2')).toBeVisible();
			await expect.element(page.getByTestId('direction-card-3')).toBeVisible();

			await page.getByTestId('direction-card-2').click();
			await expect.element(page.getByTestId('direction-card-2')).toHaveAttribute('aria-checked', 'true');
			await expect.element(page.getByTestId('build-with-direction-cta')).toHaveTextContent('Build with Design 2');
			await page.getByTestId('build-with-direction-cta').click();

			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith(
					'/chat/s1/api/design/select-and-build',
					expect.objectContaining({
						method: 'POST',
						body: JSON.stringify({ version: 3, direction_id: 'sharp-swiss', screen_id: 'design-2' }),
					}),
				),
			);
			await expect.element(page.getByTestId('sent-to-koda-banner')).toHaveTextContent('Sent Design 2 to Koda');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('never leaks raw backend status codes when select-and-build fails', async () => {
		await page.viewport(1280, 800);
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			if (url === '/chat/s1/api/design/select-and-build') {
				return new Response(JSON.stringify({ message: '502 · upstream_timeout' }), {
					status: 502,
					headers: { 'content-type': 'application/json' },
				});
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			await page.getByTestId('build-with-direction-cta').click();
			const alert = page.getByRole('alert');
			await expect.element(alert).toBeVisible();
			expect(document.body.textContent).not.toContain('502');
			expect(document.body.textContent).not.toContain('upstream_timeout');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('swaps palette presets via Popover, triggers Generate 3 more, and exports PNG/PDF with v4 Toast', async () => {
		await page.viewport(1280, 800);
		const onrefresh = vi.fn(async () => {});
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			if (url === '/chat/s1/api/design/swap-palette') {
				return new Response(
					JSON.stringify({ version: 4, palette_id: 'obsidian-craft', palette_name: 'Obsidian Craft', updated_tokens: 4 }),
					{ status: 201, headers: { 'content-type': 'application/json' } },
				);
			}
			if (url === '/chat/s1/api/design/refine') {
				return new Response(JSON.stringify({ ok: true }), { status: 200 });
			}
			if (url.includes('/export?format=png')) {
				return new Response(new Uint8Array([137, 80, 78, 71]), {
					status: 200,
					headers: { 'content-type': 'image/png', 'content-disposition': 'attachment; filename="kopi-v3.png"' },
				});
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [htmlPreviews[0], penVersion],
					feedback: [],
					approval: null,
					onrefresh,
				},
			});

			await page.getByTestId('direction-card-2').click();
			await page.getByTestId('swap-palette-trigger').click();
			await expect.element(page.getByTestId('palette-swap-popover')).toBeVisible();
			await page.getByTestId('palette-preset-obsidian-craft').click();

			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith(
					'/chat/s1/api/design/swap-palette',
					expect.objectContaining({
						method: 'POST',
						body: JSON.stringify({ version: 3, palette_id: 'obsidian-craft', screen_id: 'design-2' }),
					}),
				),
			);
			await vi.waitFor(() => expect(onrefresh).toHaveBeenCalled());
			await expect.element(page.getByTestId('palette-applied-status')).toHaveTextContent('Applied Obsidian Craft palette');

			await page.getByTestId('generate-more-directions').click();
			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith(
					'/chat/s1/api/design/refine',
					expect.objectContaining({ method: 'POST' }),
				),
			);

			await page.getByRole('button', { name: 'Export' }).click();
			await expect.element(page.getByRole('menuitem', { name: 'PNG' })).toBeVisible();
			await expect.element(page.getByRole('menuitem', { name: 'PDF' })).toBeVisible();
			await page.getByRole('menuitem', { name: 'PNG' }).click();
			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith('/chat/s1/api/design/versions/3/export?format=png'),
			);
			await expect.element(page.getByText('Your PNG is ready')).toBeVisible();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('supports version switching, canvas shortcuts, pinned feedback, and Revise with Sora on HTML artboards', async () => {
		await page.viewport(1280, 800);
		const fetchSpy = vi.fn(async () => new Response(JSON.stringify(openNote), { status: 201, headers: { 'content-type': 'application/json' } }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: threeDirections, previews: htmlPreviews, feedback: [], approval: null },
			});

			const viewport = page.getByTestId('spatial-canvas-viewport');
			await expect.element(viewport).toBeVisible();
			expect(document.querySelector('[data-testid="spatial-canvas-viewport"]')?.getAttribute('data-panning')).toBeNull();
			window.dispatchEvent(new KeyboardEvent('keydown', { key: 'h' }));
			await expect.element(viewport).toHaveAttribute('data-panning', 'true');
			window.dispatchEvent(new KeyboardEvent('keydown', { key: 'v' }));
			await vi.waitFor(() =>
				expect(document.querySelector('[data-testid="spatial-canvas-viewport"]')?.getAttribute('data-panning')).toBeNull(),
			);
			window.dispatchEvent(new KeyboardEvent('keydown', { key: '-' }));
			await expect.element(page.getByTestId('canvas-zoom-label')).toHaveTextContent('75%');
			window.dispatchEvent(new KeyboardEvent('keydown', { key: '+' }));
			await expect.element(page.getByTestId('canvas-zoom-label')).toHaveTextContent('100%');

			await page.getByRole('button', { name: 'Comment (C)' }).click();
			const frame = document.querySelector('iframe[title="Preview of Home"]') as HTMLIFrameElement;
			window.dispatchEvent(
				new MessageEvent('message', {
					source: frame.contentWindow,
					data: {
						source: PREVIEW_SOURCE,
						type: 'select',
						page: 'index.html',
						id: 'hero',
						tag: 'section',
						text: 'Warung Kopi Kita',
						point: { x: 0.4, y: 0.3 },
					},
				}),
			);

			await expect.element(page.getByTestId('direct-pin-popover')).toBeVisible();
			await page.getByTestId('direct-pin-popover').getByPlaceholder('What should change?').fill('Make the headline shorter');
			await page.getByRole('button', { name: 'Save note' }).click();

			expect(fetchSpy).toHaveBeenCalledWith('/chat/s1/api/design/feedback', expect.objectContaining({ method: 'POST' }));
			await expect.element(page.getByTestId('revise-with-sora-bar')).toBeVisible();
			await expect.element(page.getByRole('button', { name: 'Revise with Sora' })).toBeVisible();

			await page.getByTestId('version-picker-trigger').click();
			await expect.element(page.getByRole('menuitem', { name: /Version 1/i })).toBeVisible();
			await page.getByRole('menuitem', { name: /Version 1/i }).click();
			await expect.element(page.getByTestId('version-picker-trigger')).toHaveTextContent('v1');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('maintains >=44px touch targets and zero horizontal overflow on Mobile 390px and 320px across Canvas and Sora panes', async () => {
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			if (String(input).endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			for (const [width, height, theme] of [
				[390, 844, 'dark'],
				[320, 568, 'light'],
			] as const) {
				await page.viewport(width, height);
				render(DesignStudio, {
					target: mountRoot(theme),
					props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
				});

				await expect.element(page.getByTestId('mobile-pane-switcher')).toBeVisible();
				expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

				const canvasTab = document.querySelector('[data-testid="mobile-pane-switcher"] button[role="radio"]:first-child') as HTMLElement;
				const soraTab = document.querySelector('[data-testid="mobile-pane-switcher"] button[role="radio"]:last-child') as HTMLElement;
				expect(canvasTab.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
				expect(soraTab.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

				const dir1 = document.querySelector('[data-testid="direction-card-1"]') as HTMLElement;
				expect(dir1).not.toBeNull();
				expect(dir1.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

				const zoomInBtn = document.querySelector('button[aria-label="Zoom in"]') as HTMLElement;
				expect(zoomInBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

				await page.getByRole('radio', { name: 'Sora' }).click();
				await expect.element(page.getByTestId('sora-guided-rail')).toBeVisible();
				await expect.element(page.getByTestId('direction-picker-bar')).toBeVisible();
				expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

				for (const testId of ['keep-direction-btn', 'swap-palette-trigger', 'generate-more-directions', 'build-with-direction-cta']) {
					const el = document.querySelector(`[data-testid="${testId}"]`) as HTMLElement;
					expect(el).not.toBeNull();
					expect(el.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
				}

				const composerInput = document.querySelector('[data-testid="sora-rail-composer"] textarea') as HTMLTextAreaElement;
				const composerSend = document.querySelector('[data-testid="sora-rail-composer"] button[type="submit"]') as HTMLElement;
				expect(parseFloat(getComputedStyle(composerInput).fontSize)).toBeGreaterThanOrEqual(16);
				expect(composerSend.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);

				await page.getByTestId('swap-palette-trigger').click();
				const paletteGrid = document.querySelector('[data-testid="palette-swap-popover"]') as HTMLElement;
				expect(paletteGrid).not.toBeNull();
				const gridRect = paletteGrid.getBoundingClientRect();
				expect(gridRect.left).toBeGreaterThanOrEqual(0);
				expect(gridRect.right).toBeLessThanOrEqual(window.innerWidth + 1);
				const firstChip = paletteGrid.querySelector('button') as HTMLElement;
				expect(firstChip.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('approves a single-direction preview via v4 confirmation Dialog and renders the Approved badge', async () => {
		await page.viewport(1280, 800);
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			if (url === '/chat/s1/api/design/approval') {
				return new Response(
					JSON.stringify({ version: 3, note: null, created_at: '2026-12-15T06:00:00Z' }),
					{ status: 201, headers: { 'content-type': 'application/json' } },
				);
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: null, previews: [penVersion], feedback: [], approval: null },
			});

			await page.getByRole('button', { name: 'Approve this version' }).click();
			const dialog = page.getByRole('dialog');
			await expect.element(dialog).toBeVisible();
			await page.getByRole('button', { name: 'Approve version 3' }).click();

			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith(
					'/chat/s1/api/design/approval',
					expect.objectContaining({
						method: 'POST',
						body: JSON.stringify({ version: 3 }),
					}),
				),
			);
			await expect.element(page.getByText('Approved').first()).toBeVisible();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('displays Sora live cursor and toggles the Layers, Tokens, and Checks inspector cleanly', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [penVersion],
					feedback: [],
					approval: null,
					soraActivity: {
						active: true,
						label: 'Drawing hero-section',
						targetId: 'design-1',
						tool: 'save_preview',
						tick: 2,
					},
				},
			});

			const cursor = page.getByTestId('sora-live-cursor');
			await expect.element(cursor).toBeVisible();
			await expect.element(cursor).toHaveTextContent('Sora');
			await expect.element(cursor).toHaveTextContent('Drawing hero-section');

			await page.getByRole('button', { name: 'Layers and tokens' }).click();
			const inspector = page.getByTestId('openpencil-inspector');
			await expect.element(inspector).toBeVisible();
			await expect.element(inspector).toHaveTextContent('Design 1');
			await page.getByRole('tab', { name: /Tokens/i }).click();
			await expect.element(inspector).toHaveTextContent('font-heading');
			await expect.element(inspector).toHaveTextContent('Fraunces');
			await page.getByRole('tab', { name: /Checks/i }).click();
			await expect.element(page.getByRole('tab', { name: /Checks/i })).toHaveAttribute('aria-selected', 'true');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('keeps the mobile Loading header reachable inside scroll bounds at 390px and 320px', async () => {
		for (const [width, height, theme] of [
			[390, 844, 'light'],
			[320, 568, 'dark'],
		] as const) {
			await page.viewport(width, height);
			render(DesignStudio, {
				target: mountRoot(theme),
				props: {
					sessionId: 's1',
					directions: null,
					previews: [],
					feedback: [],
					approval: null,
					soraActivity: {
						active: true,
						label: 'Sora is crafting 3 visual directions…',
						targetId: null,
						tool: 'propose_directions',
						tick: 1,
					},
				},
			});

			const stage = document.querySelector('[data-testid="directions-skeleton"]') as HTMLElement;
			const head = stage.querySelector('.ds-loading-head') as HTMLElement;
			expect(stage).not.toBeNull();
			expect(head).not.toBeNull();
			expect(head.getBoundingClientRect().top).toBeGreaterThanOrEqual(stage.getBoundingClientRect().top - 1);
		}
	});

	it('fits all mobile toolbar buttons including Inspector without horizontal clipping on multi-theme .pen canvases', async () => {
		const multiThemePen = JSON.stringify({
			version: '1.0',
			themes: { mode: ['light', 'dark'] },
			children: [
				{ id: 'design-1', type: 'frame', name: 'Design 1', x: 0, y: 0, width: 1280, height: 800 },
				{ id: 'design-2', type: 'frame', name: 'Design 2', x: 1360, y: 0, width: 1280, height: 800 },
			],
		});
		const fetchSpy = vi.fn(async () => new Response(multiThemePen, { status: 200 }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			for (const [width, height, theme] of [
				[390, 844, 'light'],
				[320, 568, 'dark'],
			] as const) {
				fetchSpy.mockClear();
				await page.viewport(width, height);
				render(DesignStudio, {
					target: mountRoot(theme),
					props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
				});

				await vi.waitFor(() => expect(fetchSpy).toHaveBeenCalled());
				await new Promise((r) => setTimeout(r, 80));
				const toolbar = document.querySelector('[role="toolbar"]') as HTMLElement;
				const inspectorBtn = toolbar.querySelector('button[aria-label="Layers and tokens"]') as HTMLElement;
				expect(toolbar).not.toBeNull();
				expect(inspectorBtn).not.toBeNull();
				expect(toolbar.scrollWidth).toBeLessThanOrEqual(toolbar.clientWidth + 1);
				expect(inspectorBtn.getBoundingClientRect().right).toBeLessThanOrEqual(toolbar.getBoundingClientRect().right + 1);
				expect(inspectorBtn.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('moves keyboard focus onto the newly selected direction card on ArrowRight/ArrowLeft', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			const card1 = document.querySelector('[data-testid="direction-card-1"]') as HTMLButtonElement;
			const card2 = document.querySelector('[data-testid="direction-card-2"]') as HTMLButtonElement;
			card1.focus();
			card1.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));

			await expect.element(page.getByTestId('direction-card-2')).toHaveAttribute('aria-checked', 'true');
			expect(document.activeElement).toBe(card2);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('keeps TopBar title readable (>=72px) when Approved and keeps Sora cursor pill inside 320px bounds', async () => {
		await page.viewport(320, 568);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [htmlPreviews[0], penVersion],
					feedback: [],
					approval: { version: 3, note: null, created_at: '2026-12-15T06:00:00Z' },
					soraActivity: {
						active: true,
						label: 'Refining hero typography layout',
						targetId: 'design-1',
						tool: 'patch_preview',
						tick: 2,
					},
				},
			});

			await expect.element(page.getByText(/Approved/).first()).toBeVisible();
			const heading = document.querySelector('.ds-heading') as HTMLElement;
			expect(heading).not.toBeNull();
			expect(heading.getBoundingClientRect().width).toBeGreaterThanOrEqual(72);

			const viewer = document.querySelector('.op-viewer') as HTMLElement;
			const cursor = document.querySelector('[data-testid="sora-live-cursor"]') as HTMLElement;
			expect(viewer).not.toBeNull();
			expect(cursor).not.toBeNull();
			const viewerRect = viewer.getBoundingClientRect();
			const cursorRect = cursor.getBoundingClientRect();
			expect(cursorRect.left).toBeGreaterThanOrEqual(viewerRect.left - 1);
			expect(cursorRect.right).toBeLessThanOrEqual(viewerRect.right + 1);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('guides through the 3-step Sora rail and submits notes via the rail composer without losing drafts on error', async () => {
		await page.viewport(1280, 800);
		let failRefine = true;
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			if (url === '/chat/s1/api/design/refine') {
				if (failRefine) return new Response(JSON.stringify({ message: '503 · overloaded' }), { status: 503 });
				return new Response(JSON.stringify({ ok: true }), { status: 200 });
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			await expect.element(page.getByTestId('sora-guided-rail')).toBeVisible();
			await expect.element(page.getByTestId('guided-step-card')).toHaveTextContent('Step 1 of 3');
			await expect.element(page.getByTestId('selected-direction-pill')).toHaveTextContent('Design 1');

			await page.getByTestId('keep-direction-btn').click();
			await expect.element(page.getByTestId('guided-step-card')).toHaveTextContent('Step 2 of 3');
			await expect.element(page.getByTestId('palette-swap-popover')).toBeVisible();

			await page.getByTestId('keep-colors-btn').click();
			await expect.element(page.getByTestId('guided-step-card')).toHaveTextContent('Step 3 of 3');

			const input = page.getByTestId('sora-rail-composer').getByPlaceholder('Tell Sora what you’d like…');
			await input.fill('Make the coffee menu easier to scan');
			await page.getByTestId('sora-rail-composer').getByRole('button', { name: 'Message Sora' }).click();

			await expect.element(page.getByRole('alert')).toBeVisible();
			expect(document.body.textContent).not.toContain('503');
			await expect.element(input).toHaveValue('Make the coffee menu easier to scan');

			failRefine = false;
			await page.getByTestId('sora-rail-composer').getByRole('button', { name: 'Message Sora' }).click();
			await expect.element(page.getByText('Make the coffee menu easier to scan')).toBeVisible();
			await expect.element(input).toHaveValue('');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('renders embedded mode without duplicating the Sora rail and adapts its bottom bar on narrow containers', async () => {
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			if (String(input).endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			await page.viewport(390, 844);
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [penVersion],
					feedback: [],
					approval: null,
					embedded: true,
				},
			});

			expect(document.querySelector('[data-testid="sora-guided-rail"]')).toBeNull();
			await expect.element(page.getByTestId('direction-picker-bar')).toBeVisible();
			expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

			for (const testId of ['swap-palette-trigger', 'generate-more-directions', 'build-with-direction-cta']) {
				const el = document.querySelector(`[data-testid="${testId}"]`) as HTMLElement;
				expect(el).not.toBeNull();
				expect(el.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			}

			await page.getByTestId('swap-palette-trigger').click();
			await expect.element(page.getByTestId('palette-swap-popover')).toBeVisible();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('wraps mobile Sora quick-action pills with zero horizontal clipping at 390px and 320px across Step 1 and Step 2', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			for (const [width, height, theme] of [
				[390, 844, 'dark'],
				[320, 568, 'light'],
			] as const) {
				await page.viewport(width, height);
				render(DesignStudio, {
					target: mountRoot(theme),
					props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
				});

				await page.getByRole('radio', { name: 'Sora' }).click();
				for (const step of [1, 2] as const) {
					if (step === 2) await page.getByTestId('keep-direction-btn').click();
					const pills = document.querySelector('.ds-choice-pills') as HTMLElement;
					expect(pills).not.toBeNull();
					expect(pills.scrollWidth).toBeLessThanOrEqual(pills.clientWidth + 1);
					const pillsRect = pills.getBoundingClientRect();
					for (const btn of Array.from(pills.querySelectorAll('button'))) {
						const rect = btn.getBoundingClientRect();
						expect(rect.left).toBeGreaterThanOrEqual(pillsRect.left - 1);
						expect(rect.right).toBeLessThanOrEqual(pillsRect.right + 1);
						expect(rect.height).toBeGreaterThanOrEqual(44);
					}
				}
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('fits all 3 Canvas direction radio pills with zero horizontal overflow at 390px, 320px, and embedded 440px', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			for (const [width, height, embedded] of [
				[390, 844, false],
				[320, 568, false],
				[440, 800, true],
			] as const) {
				await page.viewport(width, height);
				render(DesignStudio, {
					target: mountRoot('light'),
					props: {
						sessionId: 's1',
						directions: threeDirections,
						previews: [penVersion],
						feedback: [],
						approval: null,
						embedded,
					},
				});

				const strip = document.querySelector('.ds-radio-strip') as HTMLElement;
				expect(strip).not.toBeNull();
				expect(strip.scrollWidth).toBeLessThanOrEqual(strip.clientWidth + 1);
				const stripRect = strip.getBoundingClientRect();
				for (const slot of [1, 2, 3]) {
					const btn = document.querySelector(`[data-testid="direction-card-${slot}"]`) as HTMLElement;
					expect(btn).not.toBeNull();
					const rect = btn.getBoundingClientRect();
					expect(rect.left).toBeGreaterThanOrEqual(stripRect.left - 1);
					expect(rect.right).toBeLessThanOrEqual(stripRect.right + 1);
					expect(rect.height).toBeGreaterThanOrEqual(44);
				}
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('displays full Step 2 palette chip names without truncation on 320px mobile', async () => {
		await page.viewport(320, 568);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			await page.getByRole('radio', { name: 'Sora' }).click();
			await page.getByTestId('keep-direction-btn').click();
			await expect.element(page.getByTestId('palette-swap-popover')).toBeVisible();

			const names = Array.from(document.querySelectorAll('.ds-palette-chip-name')) as HTMLElement[];
			expect(names.length).toBeGreaterThanOrEqual(6);
			for (const nameEl of names) {
				expect(nameEl.scrollWidth).toBeLessThanOrEqual(nameEl.clientWidth + 1);
			}
			for (const chip of Array.from(document.querySelectorAll('.ds-palette-chip')) as HTMLElement[]) {
				expect(chip.getBoundingClientRect().height).toBeGreaterThanOrEqual(44);
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});
});
