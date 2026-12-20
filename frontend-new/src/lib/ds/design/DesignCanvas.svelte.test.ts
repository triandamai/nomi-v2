import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import DesignCanvas from './DesignCanvas.svelte';
import { PREVIEW_SOURCE, type StudioDirectionSet, type StudioFeedback, type StudioPreview } from '$lib/design/designStudio';

const TOKEN = 'ab'.repeat(32);

const directions: StudioDirectionSet = {
	version: 1,
	brief_version: 1,
	directions: [
		{
			id: 'editorial',
			name: 'Editorial',
			summary: 'Warm paper and serif display type.',
			rationale: 'Matches craft bakery positioning.',
			trade_offs: ['Needs strong photography'],
			palette: [
				{ name: 'Paper', hex: '#F6EFE4' },
				{ name: 'Accent', hex: '#B5532A' },
			],
			typography: { heading: 'Fraunces', body: 'Inter' },
			layout: 'Hero, daily bakes, pre-order',
			recommended: true,
		},
		{
			id: 'swiss',
			name: 'Swiss utility',
			summary: 'High-contrast grid with mono prices.',
			rationale: 'Fast scanning on mobile.',
			trade_offs: ['Less atmospheric'],
			palette: [{ name: 'Surface', hex: '#FFFFFF' }],
			typography: { heading: 'Space Grotesk', body: 'IBM Plex Sans' },
			layout: 'Two-column menu table',
		},
	],
};

const previews: StudioPreview[] = [
	{
		version: 1,
		direction_id: 'editorial',
		title: 'Editorial',
		pages: [{ path: 'index.html', title: 'Home' }],
		elements: [{ id: 'hero', kind: 'section', label: 'Hero', pages: ['index.html'] }],
		preview_token: 'cd'.repeat(32),
		published_url: null,
		created_at: '2026-11-14T10:00:00Z',
	},
	{
		version: 2,
		direction_id: 'swiss',
		title: 'Swiss grid',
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
		published_url: 'https://preview.example/v2/',
		created_at: '2026-11-15T10:00:00Z',
	},
];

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

describe('DesignCanvas', () => {
	it('draws the proposed directions on the vector canvas before any preview exists, with the canvas tools and no board tabs', async () => {
		render(DesignCanvas, { sessionId: 's1', directions, previews: [], feedback: [], approval: null });

		await expect.element(page.getByTestId('openpencil-canvas')).toBeInTheDocument();
		await expect.element(page.getByRole('toolbar', { name: 'Canvas tools' })).toBeInTheDocument();
		expect(document.body.textContent).not.toContain('All boards');
		expect(document.body.textContent).not.toContain('Artboards');
	});

	it("shows an HTML version's pages as artboards, with zoom and no publishing", async () => {
		await page.viewport(1280, 800);
		render(DesignCanvas, { sessionId: 's1', directions, previews, feedback: [], approval: null });

		await expect.element(page.getByTestId('spatial-canvas-viewport')).toBeInTheDocument();
		expect([...document.querySelectorAll('[data-artboard-page] iframe')].map((f) => f.getAttribute('src'))).toEqual([
			`/design-preview/${TOKEN}/index.html`,
			`/design-preview/${TOKEN}/menu/index.html`,
		]);
		await expect.element(page.getByTestId('canvas-zoom-label')).toHaveTextContent('100%');
		await page.getByRole('button', { name: 'Zoom out' }).click();
		await expect.element(page.getByTestId('canvas-zoom-label')).toHaveTextContent('75%');
		expect(document.querySelector('a[href="https://preview.example/v2/"]')).toBeNull();
		expect(document.body.textContent).not.toContain('Publish again');
	});

	it('draws a .pen version from its own file and never frames its pages as HTML', async () => {
		const pen = JSON.stringify({ version: '1.0', children: [{ id: 'design-system', type: 'frame', name: 'Design system', width: 390, height: 600 }] });
		const fetchSpy = vi.fn(async () => new Response(pen, { status: 200 }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'design-system', title: 'Design system' }], elements: [], pen_files: ['canvas.pen'] };
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null });

			await expect.element(page.getByTestId('openpencil-canvas')).toBeInTheDocument();
			await vi.waitFor(() => expect(fetchSpy).toHaveBeenCalledWith(`/design-preview/${TOKEN}/canvas.pen`));
			expect(document.querySelector('iframe')).toBeNull();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('says a .pen version could not be reached, draws nothing in its place, and tries again', async () => {
		const pen = JSON.stringify({ version: '1.0', children: [{ id: 'design-system', type: 'frame', name: 'Design system', width: 390, height: 600 }] });
		const fetchSpy = vi.fn(async () => new Response('not found', { status: 404 }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'design-system', title: 'Design system' }], elements: [{ id: 'ds-header', kind: 'section', label: 'ds-header', pages: ['design-system'] }], pen_files: ['canvas.pen'] };
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null });

			await expect.element(page.getByRole('alert')).toHaveTextContent('Couldn’t load this design');
			await expect.element(page.getByRole('alert')).toHaveTextContent('HTTP 404');
			expect(document.body.textContent).not.toContain('click anywhere');

			fetchSpy.mockImplementation(async () => new Response(pen, { status: 200 }));
			await page.getByRole('button', { name: 'Try again' }).click();
			await vi.waitFor(() => expect(fetchSpy).toHaveBeenCalledTimes(2));
			await vi.waitFor(() => expect(document.querySelector('[role="alert"]')).toBeNull());
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('says a .pen version could not be read when its file has no frames', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response('{}', { status: 200 })));
		try {
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'design-system', title: 'Design system' }], elements: [], pen_files: ['canvas.pen'] };
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null });

			await expect.element(page.getByRole('alert')).toHaveTextContent('This version’s canvas file couldn’t be read');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('picks a tool by click or key, selects without a note, and pins a note with the comment tool', async () => {
		const fetchSpy = vi.fn(async () => new Response(JSON.stringify(openNote), { status: 201, headers: { 'content-type': 'application/json' } }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			render(DesignCanvas, { sessionId: 's1', directions, previews, feedback: [], approval: null });

			await expect.element(page.getByRole('button', { name: 'Select (V)' })).toHaveAttribute('aria-pressed', 'true');
			window.dispatchEvent(new KeyboardEvent('keydown', { key: 'h' }));
			await expect.element(page.getByRole('button', { name: 'Move (H)' })).toHaveAttribute('aria-pressed', 'true');
			window.dispatchEvent(new KeyboardEvent('keydown', { key: 'v' }));

			const frame = document.querySelector('iframe[title="Preview of Home"]') as HTMLIFrameElement;
			const pick = () =>
				window.dispatchEvent(
					new MessageEvent('message', {
						source: frame.contentWindow,
						data: { source: PREVIEW_SOURCE, type: 'select', page: 'index.html', id: 'hero', tag: 'section', text: 'Fresh bread', point: { x: 0.4, y: 0.3 } },
					}),
				);
			pick();
			await new Promise((r) => setTimeout(r, 50));
			expect(document.querySelector('[data-testid="direct-pin-popover"]')).toBeNull();

			await page.getByRole('button', { name: 'Comment (C)' }).click();
			pick();
			await expect.element(page.getByTestId('direct-pin-popover')).toBeInTheDocument();
			await page.getByTestId('direct-pin-popover').getByPlaceholder('What should change?').fill('Make the headline shorter');
			await page.getByRole('button', { name: 'Save note' }).click();

			expect(fetchSpy).toHaveBeenCalledWith('/chat/s1/api/design/feedback', expect.objectContaining({ method: 'POST' }));
			await expect.element(page.getByTestId('revise-with-sora-bar')).toBeInTheDocument();
			await expect.element(page.getByRole('button', { name: 'Revise with Sora' })).toBeInTheDocument();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('keeps zoom controls usable on mobile viewports and supports +/- keyboard zoom', async () => {
		await page.viewport(390, 844);
		render(DesignCanvas, { sessionId: 's1', directions, previews, feedback: [], approval: null });

		await expect.element(page.getByRole('button', { name: 'Zoom in' })).toBeVisible();
		await expect.element(page.getByRole('button', { name: 'Zoom out' })).toBeVisible();
		await page.getByRole('button', { name: 'Zoom in' }).click();
		await expect.element(page.getByTestId('canvas-zoom-label')).toHaveTextContent('125%');

		window.dispatchEvent(new KeyboardEvent('keydown', { key: '-' }));
		await expect.element(page.getByTestId('canvas-zoom-label')).toHaveTextContent('100%');
	});

	it('shows Sora live cursor on the vector canvas while Sora is actively working', async () => {
		await page.viewport(1280, 800);
		render(DesignCanvas, {
			sessionId: 's1',
			directions,
			previews: [],
			feedback: [],
			approval: null,
			soraActivity: { active: true, label: 'Drawing hero-section', targetId: 'hero-section', tool: 'save_preview', tick: 2 },
		});

		const cursor = page.getByTestId('sora-live-cursor');
		await expect.element(cursor).toBeVisible();
		await expect.element(cursor).toHaveTextContent('Sora');
		await expect.element(cursor).toHaveTextContent('Drawing hero-section');
	});

	it('offers PNG and PDF exports for .pen versions and triggers download from the export endpoint', async () => {
		const pen = JSON.stringify({ version: '1.0', children: [{ id: 'home', type: 'frame', name: 'Home', width: 390, height: 600 }] });
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(pen, { status: 200 });
			if (url.includes('/export?format=png')) {
				return new Response(new Uint8Array([137, 80, 78, 71]), {
					status: 200,
					headers: { 'content-type': 'image/png', 'content-disposition': 'attachment; filename="home-v3.png"' },
				});
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'home', title: 'Home' }], elements: [], pen_files: ['canvas.pen'] };
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null });

			await expect.element(page.getByTestId('openpencil-canvas')).toBeInTheDocument();
			await page.getByRole('button', { name: 'Export' }).click();
			await expect.element(page.getByRole('menuitem', { name: 'PNG' })).toBeVisible();
			await expect.element(page.getByRole('menuitem', { name: 'PDF' })).toBeVisible();
			await page.getByRole('menuitem', { name: 'PNG' }).click();

			await vi.waitFor(() => expect(fetchSpy).toHaveBeenCalledWith('/chat/s1/api/design/versions/3/export?format=png'));
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('lets the user switch direction radio cards and triggers 1-click Build with Design X', async () => {
		await page.viewport(1280, 800);
		const pen = JSON.stringify({
			version: '1.0',
			children: [
				{ id: 'design-1', type: 'frame', name: 'Design 1', x: 0, y: 0, width: 1280, height: 900 },
				{ id: 'design-2', type: 'frame', name: 'Design 2', x: 1360, y: 0, width: 1280, height: 900 },
			],
		});
		const fetchSpy = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(pen, { status: 200 });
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
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'canvas.pen', title: 'Directions' }], elements: [], pen_files: ['canvas.pen'] };
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null });

			await expect.element(page.getByTestId('direction-picker-bar')).toBeVisible();
			await page.getByTestId('direction-card-2').click();
			await expect.element(page.getByTestId('build-with-direction-cta')).toHaveTextContent('Build with Design 2');
			await page.getByTestId('build-with-direction-cta').click();

			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith(
					'/chat/s1/api/design/select-and-build',
					expect.objectContaining({
						method: 'POST',
						body: JSON.stringify({ version: 3, direction_id: directions.directions[1].id, screen_id: 'design-2' }),
					}),
				),
			);
			await expect.element(page.getByTestId('sent-to-koda-banner')).toBeVisible();
			await expect.element(page.getByTestId('sent-to-koda-banner')).toHaveTextContent('Sent Design 2 to Koda');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('renders 3 skeleton direction cards while Sora is generating the initial visual set', async () => {
		await page.viewport(390, 844);
		render(DesignCanvas, {
			sessionId: 's1',
			directions: null,
			previews: [],
			feedback: [],
			approval: null,
			soraActivity: { active: true, label: 'Generating 3 visual directions', targetId: null, tool: 'generate_visual_directions', tick: 1 },
		});

		await expect.element(page.getByTestId('directions-skeleton')).toBeVisible();
		await expect.element(page.getByTestId('directions-skeleton')).toHaveTextContent('Design 1');
		await expect.element(page.getByTestId('directions-skeleton')).toHaveTextContent('Design 2');
		await expect.element(page.getByTestId('directions-skeleton')).toHaveTextContent('Design 3');
	});

	it('opens the instant Swap palette popover and mutates the selected direction slot via POST /swap-palette', async () => {
		await page.viewport(1280, 800);
		const pen = JSON.stringify({
			version: '1.0',
			children: [
				{ id: 'design-1', type: 'frame', name: 'Design 1', x: 0, y: 0, width: 1280, height: 900 },
				{ id: 'design-2', type: 'frame', name: 'Design 2', x: 1360, y: 0, width: 1280, height: 900 },
			],
		});
		const onrefresh = vi.fn(async () => {});
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(pen, { status: 200 });
			if (url === '/chat/s1/api/design/swap-palette') {
				return new Response(
					JSON.stringify({ version: 4, palette_id: 'obsidian-craft', palette_name: 'Obsidian Craft', updated_tokens: 4 }),
					{ status: 201, headers: { 'content-type': 'application/json' } },
				);
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'canvas.pen', title: 'Directions' }], elements: [], pen_files: ['canvas.pen'] };
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null, onrefresh });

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
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('lists workspace brand kits in Swap palette popover and posts brand_kit_id', async () => {
		await page.viewport(1280, 800);
		const pen = JSON.stringify({
			version: '1.0',
			children: [
				{ id: 'design-1', type: 'frame', name: 'Design 1', x: 0, y: 0, width: 1280, height: 900 },
				{ id: 'design-2', type: 'frame', name: 'Design 2', x: 1360, y: 0, width: 1280, height: 900 },
			],
		});
		const onrefresh = vi.fn(async () => {});
		const fetchSpy = vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url.endsWith('/canvas.pen')) return new Response(pen, { status: 200 });
			if (url === '/chat/s1/api/design/swap-palette') {
				return new Response(
					JSON.stringify({ version: 4, palette_id: 'brand-kit:kit-1', palette_name: 'Warung Kopi', updated_tokens: 6 }),
					{ status: 201, headers: { 'content-type': 'application/json' } },
				);
			}
			return new Response('', { status: 404 });
		});
		vi.stubGlobal('fetch', fetchSpy);
		try {
			const penVersion: StudioPreview = { ...previews[1], version: 3, pages: [{ path: 'canvas.pen', title: 'Directions' }], elements: [], pen_files: ['canvas.pen'] };
			const brandKits = [
				{
					id: 'kit-1',
					name: 'Warung Kopi',
					is_default: true,
					palette: { bg: '#FAF7F2', surface: '#FFFFFF', ink: '#1C1917', muted: '#78716C', accent: '#B45309', border: '#E7E5E4' },
				},
			];
			render(DesignCanvas, { sessionId: 's1', directions, previews: [penVersion], feedback: [], approval: null, onrefresh, brandKits });

			await page.getByTestId('direction-card-1').click();
			await page.getByTestId('swap-palette-trigger').click();
			await expect.element(page.getByTestId('palette-swap-popover')).toBeVisible();
			await expect.element(page.getByTestId('palette-brand-kit-kit-1')).toBeVisible();
			await expect.element(page.getByTestId('palette-preset-obsidian-craft')).toBeVisible();
			await page.getByTestId('palette-brand-kit-kit-1').click();

			await vi.waitFor(() =>
				expect(fetchSpy).toHaveBeenCalledWith(
					'/chat/s1/api/design/swap-palette',
					expect.objectContaining({
						method: 'POST',
						body: JSON.stringify({ version: 3, brand_kit_id: 'kit-1', screen_id: 'design-1' }),
					}),
				),
			);
			await vi.waitFor(() => expect(onrefresh).toHaveBeenCalled());
			await expect.element(page.getByTestId('palette-applied-status')).toHaveTextContent('Applied Warung Kopi palette');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('does not loop when onfocuschange writes and reads reactive state', async () => {
		let stored = $state<{ panX: number; panY: number; zoom: number } | null>(null);
		const onfocuschange = vi.fn((focus: { panX: number; panY: number; zoom: number }) => {
			stored = focus;
			void stored.panX;
			void stored.panY;
			void stored.zoom;
		});
		render(DesignCanvas, { sessionId: 's1', directions, previews: [], feedback: [], approval: null, onfocuschange });
		await vi.waitFor(() => expect(onfocuschange).toHaveBeenCalled());
		expect(onfocuschange.mock.calls.length).toBeLessThan(10);
	});
});
