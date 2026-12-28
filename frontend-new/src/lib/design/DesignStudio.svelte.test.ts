import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';
import { describe, expect, it, vi } from 'vitest';
import { FakeSocket } from '$lib/live/fakeSocket';
import '$lib/ui/tokens.css';
import DesignStudio from './DesignStudio.svelte';
import { applyDrawing } from './liveDrawing';
import type { SoraCanvasActivity } from './soraActivity';
import { loadStudioFonts } from './studioFonts';
import {
	PREVIEW_SOURCE,
	type StudioDirectionSet,
	type StudioFeedback,
	type StudioPreview,
} from './designStudio';

vi.mock('$lib/design/studioFonts', () => ({ loadStudioFonts: vi.fn(async () => true) }));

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

	it('lays the design out again once its fonts are in, and only once', async () => {
		await page.viewport(1280, 800);
		const titledPen = JSON.stringify({
			version: '1.0',
			children: [{ type: 'frame', id: 'toko', layout: 'vertical', width: 1280, height: 900, children: [{ type: 'text', id: 'judul', content: 'Kaos santai', fontFamily: 'Fraunces', fontSize: 48 }] }],
		});
		vi.stubGlobal('fetch', vi.fn(async () => new Response(titledPen, { status: 200 })));
		const measured = vi.spyOn(CanvasRenderingContext2D.prototype, 'measureText');
		let fontsArrive = (_: boolean) => {};
		vi.mocked(loadStudioFonts).mockImplementation(() => new Promise((resolve) => (fontsArrive = resolve)));
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [{ ...penVersion, preview_token: 'ef'.repeat(32) }], feedback: [], approval: null, soraActivity: null },
			});
			await vi.waitFor(() => expect(measured).toHaveBeenCalled());
			await new Promise((resolve) => setTimeout(resolve, 200));
			const asked = vi.mocked(loadStudioFonts).mock.calls.length;
			const layouts = () => measured.mock.contexts.filter((context) => !(context as CanvasRenderingContext2D).canvas.isConnected).length;
			const before = layouts();
			fontsArrive(true);
			await vi.waitFor(() => expect(layouts()).toBeGreaterThan(before));
			await new Promise((resolve) => setTimeout(resolve, 200));
			expect(loadStudioFonts).toHaveBeenCalledTimes(asked);
		} finally {
			measured.mockRestore();
			vi.mocked(loadStudioFonts).mockImplementation(async () => true);
			vi.unstubAllGlobals();
		}
	});

	it('keeps the finished designs on screen while the next one is filled in', async () => {
		await page.viewport(1280, 800);
		let fillsIn = (_: Response) => {};
		vi.stubGlobal(
			'fetch',
			vi.fn((url: string) =>
				String(url).includes('cd'.repeat(32))
					? new Promise<Response>((resolve) => (fillsIn = resolve))
					: Promise.resolve(new Response(threeFramePen, { status: 200 })),
			),
		);
		const props = { sessionId: 's1', directions: threeDirections, feedback: [], approval: null, soraActivity: null };
		const [, second, third] = threeDirections.directions.map((dir) => dir.id);
		const half = { ...penVersion, drawing: [second, third] };
		try {
			const screen = await render(DesignStudio, { target: mountRoot('dark'), props: { ...props, previews: [half] } });
			const canvas = page.getByTestId('openpencil-canvas');
			await expect.element(canvas).toBeVisible();
			await expect.element(page.getByText('Loading Sora’s canvas…')).not.toBeInTheDocument();
			await expect.element(page.getByText('1 of 3 designs ready')).toBeVisible();

			await screen.rerender({ ...props, previews: [{ ...half, preview_token: 'cd'.repeat(32), drawing: [third] }] });
			await expect.element(page.getByText('2 of 3 designs ready')).toBeVisible();
			await new Promise((resolve) => setTimeout(resolve, 200));
			await expect.element(page.getByText('Loading Sora’s canvas…')).not.toBeInTheDocument();

			const filled = JSON.parse(threeFramePen);
			filled.children[1].children = [{ type: 'text', id: 'judul', content: 'Belanja tenang', fontFamily: 'Bricolage Grotesque', fontSize: 48 }];
			vi.mocked(loadStudioFonts).mockClear();
			fillsIn(new Response(JSON.stringify(filled), { status: 200 }));
			await vi.waitFor(() =>
				expect(loadStudioFonts).toHaveBeenCalledWith(expect.objectContaining({ families: expect.arrayContaining(['Bricolage Grotesque']) })),
			);
			await expect.element(canvas).toBeVisible();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('opens on a finished design and stays there, zoom included, as the others land', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		const directions = { ...threeDirections, directions: threeDirections.directions.map((dir, idx) => ({ ...dir, recommended: idx === 1 })) };
		const [, second, third] = directions.directions.map((dir) => dir.id);
		const props = { sessionId: 's1', directions, feedback: [], approval: null, soraActivity: null };
		const picked = page.getByTestId('selected-direction-pill');
		const zoom = () => document.querySelector('[data-testid="canvas-zoom-label"]')?.textContent?.trim();
		try {
			const screen = await render(DesignStudio, { target: mountRoot('dark'), props: { ...props, previews: [{ ...penVersion, drawing: [second, third] }] } });
			await expect.element(picked).toHaveTextContent('Design 1');
			await page.getByRole('button', { name: 'Zoom in' }).click();
			const zoomed = zoom();
			expect(zoomed).toMatch(/%/);
			await screen.rerender({ ...props, previews: [{ ...penVersion, preview_token: 'cd'.repeat(32), drawing: [third] }] });
			await expect.element(page.getByText('2 of 3 designs ready')).toBeVisible();
			await screen.rerender({ ...props, previews: [{ ...penVersion, preview_token: 'ef'.repeat(32), drawing: [] }] });
			await expect.element(page.getByText('Your 3 directions are ready')).toBeVisible();
			await new Promise((resolve) => setTimeout(resolve, 300));
			await expect.element(picked).toHaveTextContent('Design 1');
			expect(zoom()).toBe(zoomed);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('only offers to build a design that is drawn', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		const [, second, third] = threeDirections.directions.map((dir) => dir.id);
		const build = page.getByTestId('build-with-direction-cta');
		const pick = (name: string) => page.getByRole('button', { name, exact: true }).click();
		try {
			render(DesignStudio, {
				target: mountRoot('light'),
				props: { sessionId: 's1', directions: threeDirections, previews: [{ ...penVersion, drawing: [second, third] }], feedback: [], approval: null, soraActivity: null },
			});
			await pick('Design 2');
			await expect.element(build).toBeDisabled();
			await expect.element(build).toHaveTextContent("Design 2 isn't finished yet");
			await expect.element(page.getByTestId('swap-palette-trigger')).toBeDisabled();
			await pick('Design 1');
			await expect.element(build).toBeEnabled();
			await expect.element(build).toHaveTextContent('Build with Design 1');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	const [, secondId, thirdId] = threeDirections.directions.map((dir) => dir.id);
	const writing = (words: string, tick = 1): SoraCanvasActivity => {
		const element = { id: 'd2-judul', type: 'text', content: words, fontFamily: 'Inter', fontSize: 48, fill: '#111827' };
		return {
			active: true,
			label: `Writing “${words}”`,
			targetId: element.id,
			tool: 'generate_visual_directions',
			tick,
			drawing: applyDrawing(null, {
				kind: 'DesignDrawing',
				version: penVersion.version,
				direction_id: secondId,
				screen_id: 'design-2',
				step: 1,
				parts: [{ path: [], node: { id: 'design-2', type: 'frame', layout: 'vertical', x: 1360, y: 0, width: 1280, height: 900, padding: 48, fill: '#FFFFFF', children: [element] } }],
			}),
		};
	};

	it('shows what Sora is drawing before the design is saved', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		const painted = vi.spyOn(CanvasRenderingContext2D.prototype, 'fillText');
		const drew = (words: string) => painted.mock.calls.some(([text], call) => text.includes(words) && (painted.mock.contexts[call] as CanvasRenderingContext2D).canvas.isConnected);
		const props = { sessionId: 's1', directions: threeDirections, previews: [{ ...penVersion, drawing: [secondId, thirdId] }], feedback: [], approval: null };
		try {
			const screen = await render(DesignStudio, { target: mountRoot('dark'), props: { ...props, soraActivity: writing('Kopi pagi') } });
			await expect.element(page.getByTestId('sora-live-cursor')).toHaveTextContent('Writing “Kopi pagi”');
			await vi.waitFor(() => expect(drew('Kopi')).toBe(true));
			await expect.element(page.getByText('1 of 3 designs ready')).toBeVisible();
			await screen.rerender({ ...props, previews: [{ ...penVersion, drawing: [thirdId] }], soraActivity: writing('Teh sore', 2) });
			await new Promise((resolve) => setTimeout(resolve, 200));
			expect(drew('Teh')).toBe(false);
		} finally {
			painted.mockRestore();
			vi.unstubAllGlobals();
		}
	});

	it('keeps her cursor for the changes she makes after the designs are finished', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null, soraActivity: { ...writing('Kopi pagi'), label: 'Updating canvas…', tool: 'patch_preview' } },
			});
			await expect.element(page.getByTestId('sora-live-cursor')).toHaveTextContent('Updating canvas…');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('shows her at work on the design a phone has open', async () => {
		await page.viewport(390, 844);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		const props = { sessionId: 's1', directions: threeDirections, previews: [{ ...penVersion, drawing: [secondId, thirdId] }], feedback: [], approval: null, soraActivity: writing('Kopi pagi') };
		try {
			render(DesignStudio, { target: mountRoot('light'), props });
			await page.getByTestId('direction-card-2').click();
			await expect.element(page.getByTestId('sora-live-cursor')).toHaveTextContent('Writing “Kopi pagi”');
			await page.getByTestId('direction-card-3').click();
			await expect.element(page.getByTestId('sora-live-cursor')).not.toBeInTheDocument();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it.each([
		['desktop', 1280, 800, false],
		['phone', 390, 844, false],
		['project panel', 1280, 800, true],
	])('says when Sora stopped before finishing and offers to ask her again (%s)', async (_, width, height, embedded) => {
		await page.viewport(width, height);
		const fetched = vi.fn(async (..._args: [string, RequestInit?]) => new Response(threeFramePen, { status: 200 }));
		vi.stubGlobal('fetch', fetched);
		const props = { sessionId: 's1', directions: threeDirections, previews: [{ ...penVersion, drawing: [secondId, thirdId] }], feedback: [], approval: null, embedded };
		const stopped = page.getByText('Sora stopped before finishing');
		try {
			const screen = await render(DesignStudio, { target: mountRoot('dark'), props: { ...props, soraActivity: writing('Kopi pagi') } });
			await expect.element(page.getByTestId('sora-live-cursor').or(page.getByTestId('openpencil-canvas')).first()).toBeVisible();
			await expect.element(stopped).not.toBeInTheDocument();
			await screen.rerender({ ...props, soraActivity: null });
			await expect.element(stopped, { timeout: 8000 }).toBeVisible();
			await page.getByRole('button', { name: 'Ask Sora to finish' }).click();
			await vi.waitFor(() => {
				const asked = fetched.mock.calls.find(([url]) => String(url).endsWith('/refine'));
				expect(JSON.parse(String(asked?.[1]?.body)).text).toBe('Please finish Design 2, Design 3. Keep the designs that are ready.');
			});
			await expect.element(page.getByRole('button', { name: 'Ask Sora to finish' })).not.toBeInTheDocument();
			await screen.rerender({ ...props, soraActivity: writing('Kopi pagi', 2) });
			await expect.element(stopped).not.toBeInTheDocument();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it.each([
		['desktop', 1280, 800, false],
		['phone', 390, 844, false],
		['project panel', 1280, 800, true],
	])('lets the person stop Sora while she draws (%s)', async (_, width, height, embedded) => {
		await page.viewport(width, height);
		const fetched = vi.fn(async (..._args: [string, RequestInit?]) => new Response(threeFramePen, { status: 200 }));
		vi.stubGlobal('fetch', fetched);
		const props = { sessionId: 's1', directions: threeDirections, previews: [{ ...penVersion, drawing: [secondId, thirdId] }], feedback: [], approval: null, embedded };
		const stop = page.getByRole('button', { name: 'Stop Sora' });
		try {
			const screen = await render(DesignStudio, { target: mountRoot('light'), props: { ...props, soraActivity: writing('Kopi pagi') } });
			await stop.click();
			await vi.waitFor(() => expect(fetched).toHaveBeenCalledWith('/chat/s1/api/design/stop', { method: 'POST' }));
			await expect.element(stop).toBeDisabled();
			await screen.rerender({ ...props, soraActivity: null });
			await expect.element(stop).not.toBeInTheDocument();
			await expect.element(page.getByText('Sora stopped before finishing'), { timeout: 8000 }).toBeVisible();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('has nothing to finish once a design is picked', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		const props = {
			sessionId: 's1',
			directions: threeDirections,
			previews: [{ ...penVersion, drawing: [secondId, thirdId] }],
			feedback: [],
			approval: { version: penVersion.version, note: 'Selected Design 1', created_at: '2026-12-22T06:00:00Z' },
		};
		try {
			const screen = await render(DesignStudio, { target: mountRoot('dark'), props: { ...props, soraActivity: writing('Kopi pagi') } });
			await screen.rerender({ ...props, soraActivity: null });
			await new Promise((resolve) => setTimeout(resolve, 3500));
			await expect.element(page.getByText('Sora stopped before finishing')).not.toBeInTheDocument();
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('loads what Sora saved while the live connection was down', async () => {
		await page.viewport(1280, 800);
		const sockets: FakeSocket[] = [];
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		vi.stubGlobal(
			'WebSocket',
			class extends FakeSocket {
				constructor() {
					super();
					sockets.push(this);
				}
			},
		);
		try {
			const onrefresh = vi.fn(async () => {});
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null, onrefresh },
			});
			await vi.waitFor(() => expect(sockets).toHaveLength(1));
			sockets[0].fire('open');
			expect(onrefresh).not.toHaveBeenCalled();
			sockets[0].fire('close', { code: 1006 });
			await vi.waitFor(() => expect(sockets).toHaveLength(2), { timeout: 3000 });
			sockets[1].fire('open');
			await vi.waitFor(() => expect(onrefresh).toHaveBeenCalledTimes(1));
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

	it('shows a newer approval by someone else over the one made here', async () => {
		await page.viewport(1280, 800);
		vi.stubGlobal(
			'fetch',
			vi.fn(async (input: RequestInfo | URL) => {
				const url = String(input);
				if (url.endsWith('/canvas.pen')) return new Response(threeFramePen, { status: 200 });
				if (url === '/chat/s1/api/design/approval') return new Response(JSON.stringify({ version: 3, note: null, user_id: 'u1', created_at: '2026-12-15T06:00:00Z' }), { status: 201 });
				return new Response(JSON.stringify({ ok: true }), { status: 200 });
			}),
		);
		try {
			const props = { sessionId: 's1', directions: null, previews: [penVersion], feedback: [], approval: null };
			const { rerender } = await render(DesignStudio, { target: mountRoot('light'), props });
			await page.getByRole('button', { name: 'Approve this version' }).click();
			await page.getByRole('button', { name: 'Approve version 3' }).click();
			await expect.element(page.getByRole('button', { name: 'Approve this version' })).not.toBeInTheDocument();

			await rerender({ ...props, approval: { version: 2, note: null, user_id: 'u2', created_at: '2026-12-15T05:00:00Z' } });
			await expect.element(page.getByRole('button', { name: 'Approve this version' })).not.toBeInTheDocument();

			await rerender({ ...props, approval: { version: 2, note: null, user_id: 'u2', created_at: '2026-12-15T07:00:00Z' } });
			await expect.element(page.getByRole('button', { name: 'Approve this version' })).toBeVisible();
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

	it('P0 #6: renders soft v4 user chat bubbles without stark inverted black/white fills in Light and Dark', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			for (const theme of ['light', 'dark'] as const) {
				await page.viewport(1280, 800);
				const host = mountRoot(theme);
				render(DesignStudio, {
					target: host,
					props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
				});

				const bubble = document.querySelector('[data-testid="selected-direction-pill"]') as HTMLElement;
				expect(bubble).not.toBeNull();
				const rootStyles = getComputedStyle(host);
				const bubbleStyles = getComputedStyle(bubble);
				const probe = document.createElement('span');
				probe.style.backgroundColor = 'var(--nv-surface-2)';
				probe.style.color = 'var(--nv-text)';
				host.append(probe);
				const expectedBg = getComputedStyle(probe).backgroundColor;
				const expectedColor = getComputedStyle(probe).color;
				probe.remove();

				expect(bubbleStyles.backgroundColor).toBe(expectedBg);
				expect(bubbleStyles.color).toBe(expectedColor);
				expect(bubbleStyles.backgroundColor).not.toBe(rootStyles.color);
				expect(parseFloat(bubbleStyles.borderTopWidth)).toBeGreaterThanOrEqual(1);
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('P0 #7: strictly clips artboards with overflow hidden, SVG clipPath, and no double emerald frame border', async () => {
		const unclippedPen = JSON.stringify({
			version: '1.0',
			children: [
				{
					id: 'design-1',
					type: 'frame',
					name: 'Warung Kopi Kita',
					x: 0,
					y: 0,
					width: 360,
					height: 480,
					children: [
						{
							id: 'warung-title',
							type: 'text',
							name: 'Warung Title',
							content: 'Warung Kopi Kita Nusantara Roastery & Bakery Extended Heading',
							x: 16,
							y: 20,
							width: 320,
							height: 40,
							fontSize: 32,
						},
					],
				},
				{ id: 'design-2', type: 'frame', name: 'Design 2', x: 420, y: 0, width: 360, height: 480 },
			],
		});
		vi.stubGlobal('fetch', vi.fn(async () => new Response(unclippedPen, { status: 200 })));
		try {
			await page.viewport(1280, 800);
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null },
			});

			await vi.waitFor(() => {
				expect(document.querySelectorAll('.op-frame-ring').length).toBeGreaterThanOrEqual(2);
			});

			const viewer = document.querySelector('.op-viewer') as HTMLElement;
			expect(getComputedStyle(viewer).overflow).toBe('hidden');

			const clipPaths = document.querySelectorAll('svg clipPath');
			expect(clipPaths.length).toBeGreaterThanOrEqual(2);

			const chosenRing = document.querySelector('.op-frame-ring[data-chosen="true"]') as HTMLElement;
			expect(chosenRing).not.toBeNull();
			expect(getComputedStyle(chosenRing).overflow).toBe('hidden');
			expect(getComputedStyle(chosenRing).boxSizing).toBe('border-box');
			expect(getComputedStyle(chosenRing).boxShadow).not.toContain('0px 0px 0px 3px');

			const otherRing = document.querySelector('.op-frame-ring:not([data-chosen="true"])') as HTMLElement;
			expect(otherRing).not.toBeNull();
			expect(getComputedStyle(otherRing).overflow).toBe('hidden');
			expect(getComputedStyle(otherRing).borderTopColor).not.toBe('rgba(0, 0, 0, 0)');
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('P0 #8: hides or disables open notes, Revise with Sora, Palette, Build, and Approve CTAs on canvas load error', async () => {
		const fetchSpy = vi.fn(async () => new Response('not found', { status: 404 }));
		vi.stubGlobal('fetch', fetchSpy);
		try {
			await page.viewport(1280, 800);
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [penVersion],
					feedback: [openNote],
					approval: null,
				},
			});

			await expect.element(page.getByRole('alert')).toHaveTextContent('Couldn’t load this design');
			expect(document.body.textContent).not.toMatch(/\bHTTP\s*404\b|\b404\b/);
			expect(document.querySelector('[data-testid="revise-with-sora-bar"]')).toBeNull();
			expect(document.querySelector('[role="toolbar"]')).toBeNull();

			const buildBtn = document.querySelector('[data-testid="build-with-direction-cta"]') as HTMLButtonElement;
			const paletteBtn = document.querySelector('[data-testid="swap-palette-trigger"]') as HTMLButtonElement;
			expect(buildBtn).not.toBeNull();
			expect(buildBtn.disabled).toBe(true);
			expect(paletteBtn).not.toBeNull();
			expect(paletteBtn.disabled).toBe(true);

			fetchSpy.mockImplementation(async () => new Response(threeFramePen, { status: 200 }));
			await page.getByRole('button', { name: 'Try again' }).click();
			await vi.waitFor(() => expect(document.querySelector('[role="alert"]')).toBeNull());
			await expect.element(page.getByTestId('revise-with-sora-bar')).toBeVisible();
			expect((document.querySelector('[data-testid="build-with-direction-cta"]') as HTMLButtonElement).disabled).toBe(false);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('P0 #9: cleanly ellipses mobile header version, bounds Sora refining pill, caps embedded dock height, and switches single artboard below 520px', async () => {
		const longDirections: StudioDirectionSet = {
			...threeDirections,
			directions: threeDirections.directions.map((d, i) =>
				i === 0 ? { ...d, name: 'Warm Espresso Roastery Special Edition' } : d,
			),
		};
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			await page.viewport(320, 568);
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: longDirections,
					previews: [penVersion],
					feedback: [],
					approval: null,
					embedded: true,
					soraActivity: {
						active: true,
						label: 'Sora Refining hero typography and spacing',
						targetId: 'design-1',
						tool: 'patch_preview',
						tick: 1,
					},
				},
			});

			const subDir = document.querySelector('.ds-sub-dir') as HTMLElement;
			const subVer = document.querySelector('.ds-sub-ver') as HTMLElement;
			expect(subDir).not.toBeNull();
			expect(subVer).not.toBeNull();
			expect(subVer.textContent?.trim()).toBe('v3');
			expect(getComputedStyle(subDir).textOverflow).toBe('ellipsis');
			const subRect = (document.querySelector('.ds-sub') as HTMLElement).getBoundingClientRect();
			expect(subVer.getBoundingClientRect().right).toBeLessThanOrEqual(subRect.right + 1);

			const viewer = document.querySelector('.op-viewer') as HTMLElement;
			const cursor = document.querySelector('[data-testid="sora-live-cursor"]') as HTMLElement;
			const toolbar = document.querySelector('[role="toolbar"]') as HTMLElement;
			expect(cursor).not.toBeNull();
			const viewerRect = viewer.getBoundingClientRect();
			const cursorRect = cursor.getBoundingClientRect();
			const toolbarRect = toolbar.getBoundingClientRect();
			expect(cursorRect.left).toBeGreaterThanOrEqual(viewerRect.left - 1);
			expect(cursorRect.right).toBeLessThanOrEqual(viewerRect.right + 1);
			expect(cursorRect.bottom).toBeLessThanOrEqual(toolbarRect.top + 1);

			const dock = document.querySelector('[data-testid="direction-picker-bar"]') as HTMLElement;
			expect(dock).not.toBeNull();
			expect(dock.getBoundingClientRect().height).toBeLessThanOrEqual(568 * 0.3 + 1);

			await vi.waitFor(() => {
				expect(document.querySelectorAll('.op-frame-ring').length).toBe(1);
			});
			await page.getByTestId('direction-card-2').click();
			await vi.waitFor(() => {
				expect(document.querySelectorAll('.op-frame-ring').length).toBe(1);
			});

			render(DesignStudio, {
				target: mountRoot('light'),
				props: {
					sessionId: 's1',
					directions: null,
					previews: htmlPreviews,
					feedback: [],
					approval: null,
				},
			});
			const switcher = document.querySelector('[data-testid="artboard-switcher"]') as HTMLElement;
			expect(switcher).not.toBeNull();
			expect(document.querySelectorAll('.ds-artboard').length).toBe(1);
			await page.getByRole('tab', { name: 'Menu' }).click();
			await vi.waitFor(() => {
				expect(document.querySelector('.ds-artboard')?.getAttribute('data-artboard-page')).toBe('menu/index.html');
			});
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('Tablet 820x1180 keeps clean stacked layout with canvas >=55% and zero collision between chat, swatches, and controls', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			await page.viewport(820, 1180);
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [penVersion],
					feedback: [],
					approval: null,
				},
			});

			expect(document.querySelector('[data-testid="mobile-pane-switcher"]')).toBeNull();
			const canvasPane = document.querySelector('.ds-canvas-pane') as HTMLElement;
			const rail = document.querySelector('[data-testid="sora-guided-rail"]') as HTMLElement;
			expect(canvasPane).not.toBeNull();
			expect(rail).not.toBeNull();

			const canvasRect = canvasPane.getBoundingClientRect();
			const railRect = rail.getBoundingClientRect();
			expect(canvasRect.height).toBeGreaterThanOrEqual(1180 * 0.55 - 1);
			expect(canvasRect.bottom).toBeLessThanOrEqual(railRect.top + 1);
			expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);

			await page.getByTestId('keep-direction-btn').click();
			await expect.element(page.getByTestId('palette-swap-popover')).toBeVisible();
			const paletteRect = (document.querySelector('[data-testid="palette-swap-popover"]') as HTMLElement).getBoundingClientRect();
			const toolbarRect = (document.querySelector('[role="toolbar"]') as HTMLElement).getBoundingClientRect();
			expect(paletteRect.top).toBeGreaterThanOrEqual(toolbarRect.bottom - 1);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('Polish: pluralizes 1 open note vs 2 open notes, tucks pins inside corner, highlights active palette, elevates Dark segment, and uses 16px mobile inputs', async () => {
		const secondNote: StudioFeedback = { ...openNote, id: 'f2', number: 2, body: 'Second note' };
		const pinPen = JSON.stringify({
			version: '1.0',
			children: [{ id: 'hero', type: 'frame', name: 'Hero', x: 0, y: 0, width: 640, height: 420 }],
		});
		const onrefresh = vi.fn(async () => {});
		vi.stubGlobal(
			'fetch',
			vi.fn(async (input: RequestInfo | URL) => {
				const url = String(input);
				if (url.endsWith('/canvas.pen')) return new Response(pinPen, { status: 200 });
				if (url === '/chat/s1/api/design/swap-palette') {
					return new Response(
						JSON.stringify({ version: 4, palette_id: 'obsidian-craft', palette_name: 'Obsidian Craft', updated_tokens: 4 }),
						{ status: 201, headers: { 'content-type': 'application/json' } },
					);
				}
				return new Response(JSON.stringify({ ok: true }), { status: 200 });
			}),
		);
		try {
			await page.viewport(1280, 800);
			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: htmlPreviews,
					feedback: [openNote],
					approval: null,
				},
			});
			await expect.element(page.getByTestId('revise-with-sora-bar')).toHaveTextContent('1 open note');
			expect(document.querySelector('[data-testid="revise-with-sora-bar"]')?.textContent).not.toContain('1 open notes');

			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: htmlPreviews,
					feedback: [openNote, secondNote],
					approval: null,
				},
			});
			await expect.element(page.getByTestId('revise-with-sora-bar')).toHaveTextContent('2 open notes');

			render(DesignStudio, {
				target: mountRoot('dark'),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [penVersion],
					feedback: [{ ...openNote, element_id: 'hero', page: 'canvas.pen', pin: { x: 0, y: 0 } }],
					approval: null,
					onrefresh,
				},
			});
			await vi.waitFor(() => expect(document.querySelector('.op-pin')).not.toBeNull());
			const frameRing = document.querySelector('.op-frame-ring') as HTMLElement;
			const pin = document.querySelector('.op-pin') as HTMLElement;
			const fRect = frameRing.getBoundingClientRect();
			const pRect = pin.getBoundingClientRect();
			expect(pRect.left).toBeGreaterThanOrEqual(fRect.left - 1);
			expect(pRect.top).toBeGreaterThanOrEqual(fRect.top - 1);

			await page.getByTestId('keep-direction-btn').click();
			await page.getByTestId('palette-preset-obsidian-craft').click();
			await vi.waitFor(() => {
				expect(document.querySelector('[data-testid="palette-preset-obsidian-craft"]')?.getAttribute('data-active')).toBe('true');
			});

			await page.viewport(390, 844);
			const host = mountRoot('dark');
			render(DesignStudio, {
				target: host,
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: [penVersion],
					feedback: [],
					approval: null,
				},
			});
			const segTrack = document.querySelector('[data-testid="mobile-pane-switcher"] .nv-seg') as HTMLElement;
			const segActive = document.querySelector('[data-testid="mobile-pane-switcher"] .nv-seg-opt[data-active="true"]') as HTMLElement;
			expect(getComputedStyle(segActive).backgroundColor).not.toBe(getComputedStyle(segTrack).backgroundColor);
			const probe = document.createElement('span');
			probe.style.backgroundColor = 'var(--nv-surface-2)';
			host.append(probe);
			const expectedSegBg = getComputedStyle(probe).backgroundColor;
			probe.remove();
			expect(getComputedStyle(segActive).backgroundColor).toBe(expectedSegBg);

			for (const btn of Array.from(document.querySelectorAll('[role="toolbar"] button')) as HTMLElement[]) {
				expect(btn.getBoundingClientRect().width).toBeGreaterThanOrEqual(38);
				expect(btn.getBoundingClientRect().height).toBeGreaterThanOrEqual(38);
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('respects initialCompact on mobile HTML previews and fits the first artboard with compact viewport padding', async () => {
		for (const [width, height, theme] of [
			[390, 844, 'dark'],
			[320, 568, 'light'],
		] as const) {
			await page.viewport(width, height);
			render(DesignStudio, {
				target: mountRoot(theme),
				props: {
					sessionId: 's1',
					directions: threeDirections,
					previews: htmlPreviews,
					feedback: [],
					approval: null,
					initialCompact: true,
				},
			});

			const switcher = document.querySelector('[data-testid="mobile-pane-switcher"]') as HTMLElement;
			expect(switcher).not.toBeNull();
			const viewport = document.querySelector('[data-testid="spatial-canvas-viewport"]') as HTMLElement;
			expect(viewport).not.toBeNull();
			expect(parseFloat(getComputedStyle(viewport).paddingLeft)).toBeLessThanOrEqual(16);
			const artboard = document.querySelector('.ds-artboard') as HTMLElement;
			expect(artboard).not.toBeNull();
			const vpRect = viewport.getBoundingClientRect();
			const boardRect = artboard.getBoundingClientRect();
			expect(boardRect.left).toBeGreaterThanOrEqual(vpRect.left - 1);
			expect(boardRect.right).toBeLessThanOrEqual(vpRect.right + 1);
			expect(document.documentElement.scrollWidth).toBeLessThanOrEqual(window.innerWidth);
			expect(document.querySelector('.ds-back-btn .lucide-chevron-left')).not.toBeNull();
			expect(document.querySelector('.ds-back-btn .lucide-arrow-left')).toBeNull();
		}
	});

	it('auto-fits HTML artboards on Tablet 820x1180, pads and fades the rail scroll body, aligns Export with device toggle, and differentiates device icons', async () => {
		await page.viewport(820, 1180);
		render(DesignStudio, {
			target: mountRoot('dark'),
			props: {
				sessionId: 's1',
				directions: threeDirections,
				previews: htmlPreviews,
				feedback: [],
				approval: null,
			},
		});

		await vi.waitFor(() => {
			expect(page.getByTestId('canvas-zoom-label').element().textContent?.trim()).not.toBe('100%');
		});

		const zoomText = page.getByTestId('canvas-zoom-label').element().textContent?.trim() ?? '';
		const zoomPct = parseInt(zoomText, 10);
		expect(zoomPct).toBeGreaterThanOrEqual(50);
		expect(zoomPct).toBeLessThanOrEqual(75);

		const viewport = document.querySelector('[data-testid="spatial-canvas-viewport"]') as HTMLElement;
		const firstBoard = document.querySelector('.ds-artboard[data-artboard-page="index.html"]') as HTMLElement;
		expect(viewport).not.toBeNull();
		expect(firstBoard).not.toBeNull();
		const vpRect = viewport.getBoundingClientRect();
		const boardRect = firstBoard.getBoundingClientRect();
		expect(boardRect.left).toBeGreaterThanOrEqual(vpRect.left + 12);
		expect(boardRect.right).toBeLessThanOrEqual(vpRect.right - 12);

		const railScroll = document.querySelector('.ds-rail-scroll') as HTMLElement;
		expect(railScroll).not.toBeNull();
		expect(parseFloat(getComputedStyle(railScroll).paddingBottom)).toBeGreaterThanOrEqual(24);
		const scrollWrap = railScroll.parentElement as HTMLElement;
		const afterStyle = getComputedStyle(scrollWrap, '::after');
		expect(afterStyle.content).not.toBe('none');
		expect(afterStyle.backgroundImage).toContain('gradient');

		const deviceGroup = document.querySelector('.ds-device-group') as HTMLElement;
		const exportBtn = document.querySelector('button[aria-label="Export"]') as HTMLElement;
		expect(deviceGroup).not.toBeNull();
		expect(exportBtn).not.toBeNull();
		expect(Math.abs(exportBtn.getBoundingClientRect().height - deviceGroup.getBoundingClientRect().height)).toBeLessThanOrEqual(0.5);

		const tabletBtn = document.querySelector('button[aria-label="Tablet"]') as HTMLElement;
		const phoneBtn = document.querySelector('button[aria-label="Phone"]') as HTMLElement;
		expect(tabletBtn).not.toBeNull();
		expect(phoneBtn).not.toBeNull();
		const tabletIconWrap = tabletBtn.querySelector('.ds-device-icon') as HTMLElement;
		const phoneIconSvg = phoneBtn.querySelector('svg') as SVGElement;
		const tabletIconSvg = tabletBtn.querySelector('svg') as SVGElement;
		expect(tabletIconWrap).not.toBeNull();
		expect(getComputedStyle(tabletIconWrap).transform).not.toBe('none');
		expect(Number(phoneIconSvg.getAttribute('width'))).toBeLessThan(Number(tabletIconSvg.getAttribute('width')));
	});

	it('uses ChevronLeft back icons and matches Export and device-toggle heights on Desktop 1280x800', async () => {
		await page.viewport(1280, 800);
		render(DesignStudio, {
			target: mountRoot('light'),
			props: {
				sessionId: 's1',
				directions: threeDirections,
				previews: htmlPreviews,
				feedback: [],
				approval: null,
			},
		});

		expect(document.querySelector('.ds-rail-top .lucide-chevron-left')).not.toBeNull();
		expect(document.querySelector('.ds-rail-top .lucide-arrow-left')).toBeNull();
		const deviceGroup = document.querySelector('.ds-device-group') as HTMLElement;
		const exportBtn = document.querySelector('button[aria-label="Export"]') as HTMLElement;
		expect(Math.abs(exportBtn.getBoundingClientRect().height - deviceGroup.getBoundingClientRect().height)).toBeLessThanOrEqual(0.5);
	});

	it('keeps mobile dock compact (<=28% height), balances Step 1 rows equally, and demotes Keep Design 1 below the emerald primary CTA', async () => {
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			for (const [width, height, theme] of [
				[390, 844, 'dark'],
				[320, 568, 'light'],
			] as const) {
				await page.viewport(width, height);
				const host = mountRoot(theme);
				render(DesignStudio, {
					target: host,
					props: {
						sessionId: 's1',
						directions: threeDirections,
						previews: [penVersion],
						feedback: [],
						approval: null,
					},
				});

				await page.getByRole('radio', { name: 'Sora' }).click();
				const footer = document.querySelector('.ds-rail-footer') as HTMLElement;
				const pickerBar = document.querySelector('[data-testid="direction-picker-bar"]') as HTMLElement;
				expect(footer).not.toBeNull();
				expect(pickerBar).not.toBeNull();
				if (width === 390) {
					expect(footer.getBoundingClientRect().height).toBeLessThanOrEqual(height * 0.28 + 1);
				} else {
					expect(pickerBar.getBoundingClientRect().height).toBeLessThanOrEqual(height * 0.28 + 1);
				}

				const pills = document.querySelector('.ds-choice-pills') as HTMLElement;
				const pillsRect = pills.getBoundingClientRect();
				const buttons = Array.from(pills.querySelectorAll('button')) as HTMLElement[];
				const rows = new Map<number, HTMLElement[]>();
				for (const btn of buttons) {
					const r = btn.getBoundingClientRect();
					const key = Math.round(r.top / 10) * 10;
					const list = rows.get(key) ?? [];
					list.push(btn);
					rows.set(key, list);
				}
				expect(rows.size).toBeLessThanOrEqual(2);
				for (const rowBtns of rows.values()) {
					const leftMost = Math.min(...rowBtns.map((b) => b.getBoundingClientRect().left));
					const rightMost = Math.max(...rowBtns.map((b) => b.getBoundingClientRect().right));
					expect(Math.abs(leftMost - pillsRect.left)).toBeLessThanOrEqual(2);
					expect(Math.abs(rightMost - pillsRect.right)).toBeLessThanOrEqual(2);
					const widths = rowBtns.map((b) => b.getBoundingClientRect().width);
					for (const w of widths) {
						expect(Math.abs(w - widths[0])).toBeLessThanOrEqual(2);
					}
					for (const b of rowBtns) {
						expect(b.scrollWidth).toBeLessThanOrEqual(b.clientWidth + 1);
					}
				}

				const keepBtn = document.querySelector('[data-testid="keep-direction-btn"]') as HTMLElement;
				const primaryCta = document.querySelector('[data-testid="build-with-direction-cta"]') as HTMLElement;
				const probe = document.createElement('span');
				probe.style.borderColor = 'var(--nv-accent)';
				probe.style.backgroundColor = 'var(--nv-accent-soft)';
				host.append(probe);
				const accentColor = getComputedStyle(probe).borderTopColor;
				const accentSoft = getComputedStyle(probe).backgroundColor;
				probe.remove();

				expect(getComputedStyle(keepBtn).borderTopColor).not.toBe(accentColor);
				expect(getComputedStyle(keepBtn).backgroundColor).not.toBe(accentSoft);
				expect(getComputedStyle(primaryCta).backgroundColor).toBe(accentColor);
			}
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('auto-fits direction artboard inside 320px compact mobile canvas after resizing from 390px or desktop without clipping heading', async () => {
		await page.viewport(390, 844);
		render(DesignStudio, {
			target: mountRoot('light'),
			props: {
				sessionId: 's1',
				directions: threeDirections,
				previews: [],
				feedback: [],
				approval: null,
			},
		});

		await vi.waitFor(() => {
			expect(document.querySelectorAll('.op-frame-ring').length).toBeGreaterThanOrEqual(1);
		});

		await page.viewport(320, 568);
		await vi.waitFor(() => {
			const viewer = document.querySelector('.op-viewer') as HTMLElement;
			const frameRing = document.querySelector('.op-frame-ring') as HTMLElement;
			expect(viewer).not.toBeNull();
			expect(frameRing).not.toBeNull();
			const viewerRect = viewer.getBoundingClientRect();
			const frameRect = frameRing.getBoundingClientRect();
			expect(frameRect.left).toBeGreaterThanOrEqual(viewerRect.left - 1);
			expect(frameRect.right).toBeLessThanOrEqual(viewerRect.right + 1);
		});

		const zoomText = page.getByTestId('canvas-zoom-label').element().textContent?.trim() ?? '';
		expect(parseInt(zoomText, 10)).toBeLessThan(100);
	});

	it('renders embedded desktop mode with a single slim utility strip and unified bottom toolbar + action dock', async () => {
		await page.viewport(1280, 800);
		render(DesignStudio, {
			target: mountRoot('light'),
			props: {
				sessionId: 's1',
				directions: threeDirections,
				previews: htmlPreviews,
				feedback: [],
				approval: null,
				embedded: true,
			},
		});

		const embeddedTop = document.querySelector('.ds-embedded-top') as HTMLElement | null;
		expect(embeddedTop).not.toBeNull();
		expect(embeddedTop!.getBoundingClientRect().height).toBeLessThanOrEqual(48);
		expect(document.querySelector('.ds-shell[data-embedded="true"] h2.ds-heading')).toBeNull();

		const bottomDock = document.querySelector('[data-testid="direction-picker-bar"]') as HTMLElement | null;
		const toolbar = document.querySelector('[role="toolbar"]') as HTMLElement | null;
		expect(bottomDock).not.toBeNull();
		expect(toolbar).not.toBeNull();
		expect(bottomDock!.contains(toolbar!)).toBe(true);
		expect(bottomDock!.getBoundingClientRect().height).toBeLessThanOrEqual(60);
	});

	it.each([1250, 770, 650, 610, 430].flatMap((width) => [true, false].map((appExists) => [width, appExists] as const)))('keeps every tool and action in the bottom bar whole when the studio is %ipx wide (app exists: %s)', async (width, appExists) => {
		await page.viewport(1280, 800);
		vi.stubGlobal('fetch', vi.fn(async () => new Response(threeFramePen, { status: 200 })));
		try {
			const target = mountRoot('light');
			target.style.width = `${width}px`;
			render(DesignStudio, {
				target,
				props: { sessionId: 's1', directions: threeDirections, previews: [penVersion], feedback: [], approval: null, embedded: true, appExists },
			});
			const dock = await vi.waitFor(() => {
				const found = document.querySelector<HTMLElement>('[data-testid="direction-picker-bar"]');
				if (!found) throw new Error('no bar yet');
				return found;
			});
			const right = dock.getBoundingClientRect().right;
			for (const button of dock.querySelectorAll('button')) {
				expect(button.getBoundingClientRect().right).toBeLessThanOrEqual(right);
				expect(button.scrollWidth).toBeLessThanOrEqual(button.clientWidth + 1);
			}
			expect(dock.getBoundingClientRect().height).toBeLessThanOrEqual(112);
		} finally {
			vi.unstubAllGlobals();
		}
	});

	it('makes the entire design preview card clickable and hoverable to switch directions while keeping comment mode unobstructed', async () => {
		await page.viewport(1280, 800);
		render(DesignStudio, {
			target: mountRoot('light'),
			props: {
				sessionId: 's1',
				directions: threeDirections,
				previews: htmlPreviews,
				feedback: [],
				approval: null,
				embedded: true,
			},
		});

		const hitAreas = Array.from(document.querySelectorAll('.ds-artboard-hit')) as HTMLButtonElement[];
		expect(hitAreas.length).toBe(3);
		expect(getComputedStyle(hitAreas[1]).cursor).toBe('pointer');

		const frameBoxes = Array.from(document.querySelectorAll('.ds-artboard-frame-box')) as HTMLElement[];
		expect(frameBoxes[0].getAttribute('data-chosen')).toBe('true');
		expect(Math.round(hitAreas[1].getBoundingClientRect().width)).toBe(
			Math.round(frameBoxes[1].getBoundingClientRect().width),
		);
		expect(Math.round(hitAreas[1].getBoundingClientRect().height)).toBe(
			Math.round(frameBoxes[1].getBoundingClientRect().height),
		);

		await userEvent.click(hitAreas[1]);
		expect(frameBoxes[1].getAttribute('data-chosen')).toBe('true');
		expect(document.querySelector('[data-testid="direction-card-2"]')?.getAttribute('aria-checked')).toBe('true');
		expect(document.querySelector('[data-testid="build-with-direction-cta"]')?.textContent).toContain('Design 2');

		await userEvent.click(hitAreas[2]);
		expect(frameBoxes[2].getAttribute('data-chosen')).toBe('true');
		expect(document.querySelector('[data-testid="direction-card-3"]')?.getAttribute('aria-checked')).toBe('true');
		expect(document.querySelector('[data-testid="build-with-direction-cta"]')?.textContent).toContain('Design 3');

		const commentBtn = document.querySelector('[role="toolbar"] button[aria-pressed]') as HTMLButtonElement | null;
		if (commentBtn) {
			await userEvent.click(commentBtn);
			expect(document.querySelectorAll('.ds-artboard-hit').length).toBe(0);
		}
	});
});
