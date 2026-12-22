import { describe, expect, it } from 'vitest';
import exportedLayout from './fixtures/exportLayout.json';
import {
	buildStudioPenDocument,
	buildStudioSceneModel,
	exportStudioSceneToSVG,
	getStudioTargetBounds,
	googleFontsHref,
	hitTestStudioScene,
	paintOpenPencilSceneCanvas,
	resolveDesignImageUrl
} from './openPencilCanvas';
import { lucideIconPath } from './lucideIcons';
import type { StudioDirection, StudioPreview } from './designStudio';

const directions: StudioDirection[] = [
	{
		id: 'editorial',
		name: 'Editorial Paper',
		summary: 'Warm paper tones, serif display headings, generous whitespace',
		rationale: 'Feels like an artisanal morning bakery menu',
		trade_offs: ['Less dense than a utility grid'],
		palette: [
			{ name: 'background', hex: '#FAF8F5' },
			{ name: 'surface', hex: '#F1ECE4' },
			{ name: 'text', hex: '#1A1917' },
			{ name: 'accent', hex: '#C85A32' }
		],
		typography: {
			heading: 'Instrument Serif',
			body: 'Inter'
		},
		layout: 'Single-column hero followed by two-column menu cards',
		recommended: true
	},
	{
		id: 'swiss',
		name: 'Swiss Grid',
		summary: 'High-contrast rules, bold grotesk type',
		rationale: 'Crisp and scannable on mobile',
		trade_offs: ['Cooler tone'],
		palette: [
			{ name: 'background', hex: '#FFFFFF' },
			{ name: 'text', hex: '#111111' },
			{ name: 'accent', hex: '#E11D48' }
		],
		typography: {
			heading: 'Inter',
			body: 'Inter'
		},
		layout: '12-column exposed border grid',
		recommended: false
	}
];

const preview: StudioPreview = {
	version: 1,
	direction_id: 'editorial',
	title: 'Roti Pagi — Editorial v1',
	pages: [
		{ path: 'index.html', title: 'Roti Pagi' },
		{ path: 'menu/index.html', title: 'Menu' }
	],
	elements: [
		{
			id: 'site-header',
			kind: 'component',
			label: 'Site header',
			pages: ['index.html', 'menu/index.html']
		},
		{
			id: 'hero',
			kind: 'section',
			label: 'Hero section',
			pages: ['index.html']
		},
		{
			id: 'menu-list',
			kind: 'section',
			label: 'Menu list',
			pages: ['menu/index.html']
		}
	],
	preview_token: 'tok-123',
	published_url: null,
	publish_error: null,
	created_at: '2026-11-18T00:00:00Z'
};

describe('OpenPencil Scene-Graph Canvas Engine', () => {
	it('Stage 1: builds an OpenPencil SceneGraph with style-tile artboards and hit-testable CTAs', () => {
		const model = buildStudioSceneModel({
			directions,
			preview: null,
			activeDirection: directions[0],
			device: 'desktop'
		});

		expect(model.frames).toHaveLength(2);
		expect(model.frames[0].kind).toBe('direction');
		expect(model.frames[0].directionId).toBe('editorial');
		expect(model.frames[1].directionId).toBe('swiss');
		expect(model.variables.some((v) => v.name === 'color-accent')).toBe(true);

		const firstFrame = model.frames[0];
		const hit = hitTestStudioScene(
			model,
			firstFrame.x + firstFrame.width / 2,
			firstFrame.y + firstFrame.height / 2
		);
		expect(hit).not.toBeNull();
		expect(hit?.target.directionId).toBe('editorial');
	});

	it('Stage 2 & 3: builds Design System + Multi-Page App Flow frames on the OpenPencil SceneGraph', () => {
		const model = buildStudioSceneModel({
			directions,
			preview,
			activeDirection: directions[0],
			device: 'desktop'
		});

		// 1 design-system frame + 2 page frames
		expect(model.frames).toHaveLength(3);
		expect(model.frames[0].kind).toBe('design-system');
		expect(model.frames[1].kind).toBe('page');
		expect(model.frames[1].pagePath).toBe('index.html');
		expect(model.frames[2].kind).toBe('page');
		expect(model.frames[2].pagePath).toBe('menu/index.html');

		const heroBounds = getStudioTargetBounds(model, 'index.html', 'hero');
		expect(heroBounds).not.toBeNull();

		const hitHero = hitTestStudioScene(
			model,
			heroBounds!.x + heroBounds!.width * 0.25,
			heroBounds!.y + heroBounds!.height * 0.5
		);
		expect(hitHero?.target.elementId).toBe('hero');
		expect(hitHero?.target.pagePath).toBe('index.html');
		expect(hitHero?.target.kind).toBe('section');
		expect(hitHero?.pin.x).toBeCloseTo(0.25, 1);

		const svg = exportStudioSceneToSVG(model, [model.frames[1].nodeId]);
		expect(svg).toContain('<svg');
	});

	it('parses raw .pen JSON documents directly when provided by Sora', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			variables: {
				'brand-accent': { type: 'color', value: '#C85A32' }
			},
			children: [
				{
					type: 'frame',
					id: 'home-frame',
					name: 'Roti Pagi',
					x: 0,
					y: 0,
					width: 1280,
					height: 800,
					fill: '#FAF8F5',
					layout: 'vertical',
					padding: 24,
					gap: 16,
					children: [
						{
							type: 'frame',
							id: 'hero',
							name: 'Hero section',
							width: 1200,
							height: 240,
							fill: '#F1ECE4'
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({
			directions,
			preview: {
				...preview,
				pages: [{ path: 'index.html', title: 'Roti Pagi' }]
			},
			activeDirection: directions[0],
			device: 'desktop',
			rawPenJson: rawPen
		});

		expect(model.frames).toHaveLength(1);
		const heroBounds = getStudioTargetBounds(model, 'index.html', 'hero');
		expect(heroBounds).not.toBeNull();
		expect(heroBounds?.width).toBe(1200);
	});

	it('merges direction tokens into rawPenJson and spaces stacked frames horizontally', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			children: [
				{
					type: 'frame',
					id: 'screen-home',
					name: 'Home Screen',
					width: 1280,
					height: 800,
					fill: '$color-bg',
					children: [
						{
							type: 'frame',
							id: 'header',
							name: 'Site Header',
							width: 1200,
							height: 60,
							fill: '$color-surface',
							children: [
								{ type: 'text', id: 'title', content: 'Fresh Bakery', fill: '$color-text' }
							]
						}
					]
				},
				{
					type: 'frame',
					id: 'screen-menu',
					name: 'Menu Screen',
					width: 1280,
					height: 800,
					fill: '$color-bg',
					children: [
						{ type: 'text', id: 'menu-title', content: 'Menu Items', fill: '$color-text' }
					]
				}
			]
		});

		const model = buildStudioSceneModel({
			directions,
			preview,
			activeDirection: directions[0],
			device: 'desktop',
			rawPenJson: rawPen
		});

		expect(model.frames).toHaveLength(2);
		// Frames should not be stacked at x = 0
		expect(model.frames[0].x).toBe(0);
		expect(model.frames[1].x).toBeGreaterThan(1280);

		// Variables should have been merged
		const bgVar = model.variables.find((v) => v.name === 'color-bg');
		expect(bgVar).toBeDefined();
		expect(bgVar?.cssValue).toBe('rgb(250, 248, 245)');

		// Target bounds should reflect the spaced position
		const menuBounds = getStudioTargetBounds(model, 'menu/index.html', 'screen-menu');
		expect(menuBounds?.x).toBe(model.frames[1].x);
	});

	it('paints scene canvas with fills, strokes and text', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			children: [
				{
					type: 'frame',
					id: 'screen-home',
					name: 'Cash Flow Dashboard',
					width: 1280,
					height: 800,
					children: [
						{
							type: 'frame',
							id: 'header',
							name: 'Header',
							width: 1200,
							height: 60,
							fill: '#F1ECE4',
							stroke: { fill: '#DCD5CA', thickness: 1 },
							children: [
								{ type: 'text', id: 'title', content: 'Cash Flow', fill: '#1A1917' }
							]
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({
			directions,
			preview,
			activeDirection: directions[0],
			device: 'desktop',
			rawPenJson: rawPen
		});

		const calls: any[] = [];
		const dummyCtx: any = {
			measureText: (text: string) => ({ width: text.length * 8 }),
			save: () => calls.push({ method: 'save' }),
			restore: () => calls.push({ method: 'restore' }),
			scale: (...args: any[]) => calls.push({ method: 'scale', args }),
			translate: (...args: any[]) => calls.push({ method: 'translate', args }),
			clearRect: (...args: any[]) => calls.push({ method: 'clearRect', args }),
			beginPath: () => calls.push({ method: 'beginPath' }),
			rect: (...args: any[]) => calls.push({ method: 'rect', args }),
			roundRect: (...args: any[]) => calls.push({ method: 'roundRect', args }),
			fill: () => calls.push({ method: 'fill', fillStyle: dummyCtx.fillStyle }),
			stroke: () => calls.push({ method: 'stroke', strokeStyle: dummyCtx.strokeStyle, lineWidth: dummyCtx.lineWidth }),
			fillText: (...args: any[]) => calls.push({ method: 'fillText', args, fillStyle: dummyCtx.fillStyle }),
			fillRect: (...args: any[]) => calls.push({ method: 'fillRect', args }),
			strokeRect: (...args: any[]) => calls.push({ method: 'strokeRect', args }),
			clip: () => calls.push({ method: 'clip' })
		};

		const canvas: any = {
			clientWidth: 1200,
			clientHeight: 800,
			getContext: () => dummyCtx
		};

		paintOpenPencilSceneCanvas(canvas, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: 'title'
		});

		// Verify fill operations
		const fills = calls.filter((c) => c.method === 'fill');
		expect(fills.length).toBeGreaterThan(0);
		// Verify text drawing
		const textCalls = calls.filter((c) => c.method === 'fillText');
		expect(textCalls.length).toBeGreaterThan(0);
		expect(textCalls[0].args[0]).toBe('Cash Flow');
	});

	it('normalizes author text properties (text, label, value) and card types into visible elements', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			variables: {
				'color-custom': '#123456'
			},
			children: [
				{
					type: 'frame',
					id: 'screen-dashboard',
					name: 'Cash Flow Dashboard',
					width: 1280,
					height: 800,
					children: [
						{
							type: 'card',
							id: 'summary-card',
							name: 'Summary Card',
							width: 400,
							height: 120,
							cornerRadius: 12,
							children: [
								{ type: 'label', id: 'lbl', text: 'Net Cash Flow', fill: '#FFFFFF' },
								{ type: 'text', id: 'val', value: 'Rp 45.000.000' }
							]
						},
						{
							type: 'component',
							id: 'action-btn',
							name: 'Action Button',
							width: 120,
							height: 40,
							children: [
								{ type: 'text', id: 'btn-txt', label: 'Submit' }
							]
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({
			directions,
			preview,
			activeDirection: directions[0],
			device: 'desktop',
			rawPenJson: rawPen
		});

		// Check that text nodes received content
		const lblNode = model.graph.getNode('lbl');
		expect(lblNode).toBeDefined();
		expect(lblNode?.text).toBe('Net Cash Flow');

		const valNode = model.graph.getNode('val');
		expect(valNode).toBeDefined();
		expect(valNode?.text).toBe('Rp 45.000.000');

		const btnNode = model.graph.getNode('action-btn');
		expect(btnNode?.type).toBe('COMPONENT');

		const calls: any[] = [];
		const dummyCtx: any = {
			measureText: (text: string) => ({ width: text.length * 8 }),
			save: () => calls.push({ method: 'save' }),
			restore: () => calls.push({ method: 'restore' }),
			scale: (...args: any[]) => calls.push({ method: 'scale', args }),
			translate: (...args: any[]) => calls.push({ method: 'translate', args }),
			clearRect: (...args: any[]) => calls.push({ method: 'clearRect', args }),
			beginPath: () => calls.push({ method: 'beginPath' }),
			rect: (...args: any[]) => calls.push({ method: 'rect', args }),
			roundRect: (...args: any[]) => calls.push({ method: 'roundRect', args }),
			fill: () => calls.push({ method: 'fill', fillStyle: dummyCtx.fillStyle }),
			stroke: () => calls.push({ method: 'stroke', strokeStyle: dummyCtx.strokeStyle, lineWidth: dummyCtx.lineWidth }),
			fillText: (...args: any[]) => calls.push({ method: 'fillText', args, fillStyle: dummyCtx.fillStyle }),
			fillRect: (...args: any[]) => calls.push({ method: 'fillRect', args }),
			strokeRect: (...args: any[]) => calls.push({ method: 'strokeRect', args }),
			clip: () => calls.push({ method: 'clip' })
		};

		const canvas: any = {
			clientWidth: 1280,
			clientHeight: 800,
			getContext: () => dummyCtx
		};

		paintOpenPencilSceneCanvas(canvas, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: 'lbl'
		});

		const textCalls = calls.filter((c) => c.method === 'fillText');
		const drawnTexts = textCalls.map((c) => c.args[0]);
		expect(drawnTexts).toContain('Net Cash Flow');
		expect(drawnTexts).toContain('Rp 45.000.000');
		const colorOf = (text: string) => textCalls.find((c) => c.args[0] === text)?.fillStyle;
		expect(colorOf('Net Cash Flow')).toBe('rgb(255, 255, 255)');
		expect(colorOf('Rp 45.000.000')).toBe('rgb(17, 17, 17)');
	});

	describe("draws Sora's frames as designed", () => {
		function soraScreen(children: Array<Record<string, unknown>>, screen: Record<string, unknown> = {}) {
			return JSON.stringify({
				version: '1.0',
				children: [
					{
						type: 'frame',
						id: 'screen-checkout',
						name: 'Checkout',
						width: 1280,
						height: 800,
						layout: 'vertical',
						...screen,
						children
					}
				]
			});
		}

		function modelFor(rawPenJson: string) {
			return buildStudioSceneModel({
				directions,
				preview,
				activeDirection: directions[0],
				device: 'desktop',
				rawPenJson
			});
		}

		function normalisedNode(model: ReturnType<typeof modelFor>, id: string): Record<string, unknown> | undefined {
			const walk = (nodes: unknown): Record<string, unknown> | undefined => {
				if (!Array.isArray(nodes)) return undefined;
				for (const node of nodes as Array<Record<string, unknown>>) {
					if (node.id === id) return node;
					const found = walk(node.children);
					if (found) return found;
				}
				return undefined;
			};
			return walk((model.penDocument as unknown as { children: unknown }).children);
		}

		it('leaves a rounded nested frame named like a card or summary without a fill or a stroke', () => {
			const model = modelFor(
				soraScreen([
					{
						type: 'frame',
						id: 'order-summary',
						name: 'Order summary',
						width: 400,
						height: 200,
						cornerRadius: 12,
						layout: 'vertical',
						children: [{ type: 'text', id: 'total', content: 'Total Rp 120.000' }]
					},
					{ type: 'frame', id: 'plain-card', name: 'card', width: 300, height: 120, cornerRadius: 8 },
					{ type: 'frame', id: 'rounded-wrapper', name: 'Content', width: 300, height: 120, cornerRadius: 16 }
				])
			);

			for (const id of ['order-summary', 'plain-card', 'rounded-wrapper']) {
				const raw = normalisedNode(model, id);
				expect(raw?.fill, `${id} fill`).toBeUndefined();
				expect(raw?.stroke, `${id} stroke`).toBeUndefined();
				const node = model.graph.getNode(id);
				expect(node, id).toBeDefined();
				expect(node?.fills, `${id} fills`).toEqual([]);
				expect(node?.strokes, `${id} strokes`).toEqual([]);
			}
		});

		it('gives a nested frame named like a button no invented accent fill', () => {
			const model = modelFor(
				soraScreen([
					{
						type: 'frame',
						id: 'pay-button',
						name: 'Pay button',
						width: 160,
						height: 44,
						cornerRadius: 8,
						children: [{ type: 'text', id: 'pay-label', content: 'Pay now' }]
					},
					{ type: 'frame', id: 'actions-row', name: 'Actions', width: 400, height: 44, layout: 'horizontal' }
				])
			);

			for (const id of ['pay-button', 'actions-row']) {
				const raw = normalisedNode(model, id);
				expect(raw?.fill, `${id} fill`).toBeUndefined();
				expect(raw?.stroke, `${id} stroke`).toBeUndefined();
				expect(model.graph.getNode(id)?.fills, `${id} fills`).toEqual([]);
			}
		});

		it('keeps the fills and strokes Sora did set, including background aliases', () => {
			const model = modelFor(
				soraScreen([
					{
						type: 'frame',
						id: 'pay-cta',
						name: 'Pay button',
						width: 160,
						height: 44,
						background: '#C85A32'
					},
					{
						type: 'frame',
						id: 'outlined-panel',
						name: 'Panel',
						width: 300,
						height: 120,
						cornerRadius: 8,
						stroke: { align: 'inside', thickness: 1, fill: '#DCD5CA' }
					}
				])
			);

			expect(normalisedNode(model, 'pay-cta')?.fill).toBe('#C85A32');
			expect(model.graph.getNode('pay-cta')?.fills).toHaveLength(1);
			expect(normalisedNode(model, 'outlined-panel')?.fill).toBeUndefined();
			expect(model.graph.getNode('outlined-panel')?.fills).toEqual([]);
			expect(model.graph.getNode('outlined-panel')?.strokes).toHaveLength(1);
		});

		it('still gives a top-level artboard without a fill the page background', () => {
			const model = modelFor(soraScreen([]));
			expect(normalisedNode(model, 'screen-checkout')?.fill).toBe('$color-bg');
		});
	});
});

describe('a .pen version the canvas could not read', () => {
	const penVersion: StudioPreview = {
		...preview,
		pages: [{ path: 'ds-foundations', title: 'Design System' }],
		elements: [{ id: 'ds-header', kind: 'section', label: 'ds-header', pages: ['ds-foundations'] }],
		pen_files: ['canvas.pen']
	};

	it('draws nothing in its place while the file has not arrived', () => {
		const model = buildStudioSceneModel({ directions, preview: penVersion, activeDirection: directions[0], rawPenJson: null });
		expect(model.frames).toEqual([]);
		expect(model.penJson).not.toContain('click anywhere');
		expect(model.penUnreadable).toBe(false);
	});

	it('says the file is unreadable instead of drawing placeholder boxes', () => {
		const model = buildStudioSceneModel({ directions, preview: penVersion, activeDirection: directions[0], rawPenJson: '{"children": [' });
		expect(model.frames).toEqual([]);
		expect(model.penJson).not.toContain('click anywhere');
		expect(model.penUnreadable).toBe(true);
	});

	it('sanitizes nullable and shorthand .pen properties instead of marking the canvas unreadable', () => {
		const rawPenJson = JSON.stringify({
			version: '1.0',
			themes: { theme: ['light', 'dark'] },
			variables: {
				'color-bg': { type: 'color', value: [{ theme: {}, value: '#FFFFFF' }, { theme: { theme: 'dark' }, value: '#111111' }] },
				'unused-null': null
			},
			children: [
				{
					id: 'btn-comp',
					type: 'frame',
					reusable: true,
					width: 120,
					height: 44,
					fill: '#111111',
					children: [{ id: 'btn-label', type: 'text', content: 'Save', fill: '#FFFFFF' }]
				},
				{
					id: 'home-phone',
					type: 'frame',
					name: 'Home',
					width: 390,
					height: null,
					fill: null,
					stroke: { fill: '#DDDDDD' },
					cornerRadius: { topLeft: 12, topRight: 12, bottomRight: 0, bottomLeft: 0 },
					padding: { top: 16, right: 16, bottom: 16, left: 16 },
					effect: [null, { type: 'shadow', color: '#0000001A', blur: 12 }],
					children: [
						null,
						{
							id: 'card-1',
							type: 'frame',
							width: null,
							height: 120,
							fill: [null, { type: 'gradient', colors: [{ color: '#F5F2EB', position: 0 }] }],
							stroke: [{ fill: { color: '#CCCCCC' }, width: 2 }],
							cornerRadius: null
						},
						{
							id: 'save-btn',
							type: 'ref',
							ref: 'btn-comp',
							descendants: { 'btn-label': { content: 'Continue' }, broken: null }
						}
					]
				}
			]
		});
		const model = buildStudioSceneModel({ directions, preview: penVersion, activeDirection: directions[0], rawPenJson });
		expect(model.penUnreadable).toBe(false);
		expect(model.frames.length).toBeGreaterThanOrEqual(2);
	});

	it('preserves white text on dark buttons, draws ellipses, vector icons, shadows, and centered text', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			children: [
				{
					type: 'frame',
					id: 'home',
					name: 'Home',
					width: 390,
					height: 600,
					fill: '#FAF8F5',
					layout: 'vertical',
					gap: 16,
					padding: 20,
					children: [
						{
							type: 'frame',
							id: 'cta-btn',
							width: 200,
							height: 48,
							fill: '#1F6F5C',
							cornerRadius: 10,
							effect: { type: 'shadow', color: '#00000033', offset: { x: 0, y: 6 }, blur: 16 },
							layout: 'horizontal',
							justifyContent: 'center',
							alignItems: 'center',
							children: [
								{
									type: 'text',
									id: 'cta-label',
									content: 'Pesan sekarang',
									fontSize: 16,
									fontWeight: 600,
									textAlign: 'center',
									fill: '#FFFFFF'
								}
							]
						},
						{
							type: 'ellipse',
							id: 'avatar-dot',
							width: 40,
							height: 40,
							fill: '#C85A32'
						},
						{
							type: 'path',
							id: 'icon-check',
							width: 20,
							height: 20,
							geometry: 'M4 12 L10 18 L20 6',
							stroke: { align: 'center', thickness: 2, fill: '#1A1917' }
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({
			directions,
			preview: { ...preview, pen_files: ['canvas.pen'] },
			activeDirection: directions[0],
			rawPenJson: rawPen
		});

		const calls: Array<{ method: string; args: unknown[]; fillStyle?: string; textAlign?: string; shadowBlur?: number }> = [];
		const dummyCtx: any = {
			measureText: (text: string) => ({ width: text.length * 8 }),
			save: () => calls.push({ method: 'save', args: [] }),
			restore: () => calls.push({ method: 'restore', args: [] }),
			scale: (...args: unknown[]) => calls.push({ method: 'scale', args }),
			translate: (...args: unknown[]) => calls.push({ method: 'translate', args }),
			clearRect: (...args: unknown[]) => calls.push({ method: 'clearRect', args }),
			beginPath: () => calls.push({ method: 'beginPath', args: [] }),
			rect: (...args: unknown[]) => calls.push({ method: 'rect', args }),
			roundRect: (...args: unknown[]) => calls.push({ method: 'roundRect', args }),
			ellipse: (...args: unknown[]) => calls.push({ method: 'ellipse', args }),
			moveTo: (...args: unknown[]) => calls.push({ method: 'moveTo', args }),
			lineTo: (...args: unknown[]) => calls.push({ method: 'lineTo', args }),
			bezierCurveTo: (...args: unknown[]) => calls.push({ method: 'bezierCurveTo', args }),
			fill: (...args: unknown[]) => calls.push({ method: 'fill', args, fillStyle: dummyCtx.fillStyle, shadowBlur: dummyCtx.shadowBlur }),
			stroke: (...args: unknown[]) => calls.push({ method: 'stroke', args }),
			fillText: (...args: unknown[]) => calls.push({ method: 'fillText', args, fillStyle: dummyCtx.fillStyle, textAlign: dummyCtx.textAlign }),
			fillRect: (...args: unknown[]) => calls.push({ method: 'fillRect', args }),
			strokeRect: (...args: unknown[]) => calls.push({ method: 'strokeRect', args }),
			clip: () => calls.push({ method: 'clip', args: [] })
		};

		const canvas: any = { clientWidth: 800, clientHeight: 800, getContext: () => dummyCtx };
		paintOpenPencilSceneCanvas(canvas, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: null
		});

		// 1. White text on dark primary button stays white and centered
		const ctaText = calls.find((c) => c.method === 'fillText' && c.args[0] === 'Pesan sekarang');
		expect(ctaText).toBeDefined();
		expect(ctaText?.fillStyle?.toLowerCase()).toMatch(/#ffffff|rgb\(255,\s*255,\s*255\)/);
		expect(ctaText?.textAlign).toBe('center');

		// 2. Drop shadow was applied to the button fill
		const shadowedFill = calls.find((c) => c.method === 'fill' && c.shadowBlur === 16);
		expect(shadowedFill).toBeDefined();

		// 3. Ellipse drew a real ellipse
		expect(calls.some((c) => c.method === 'ellipse')).toBe(true);

		// 4. SVG path icon traced vector segments
		expect(calls.some((c) => c.method === 'moveTo')).toBe(true);
		expect(calls.some((c) => c.method === 'lineTo')).toBe(true);
	});

	it('extracts and paints linear gradients, image fills, and collects Google Fonts', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			variables: {
				'bg-top': { type: 'color', value: '#0E1015' },
				'bg-bottom': { type: 'color', value: '#1B2030' }
			},
			children: [
				{
					type: 'frame',
					id: 'screen-hero',
					name: 'Hero',
					width: 900,
					height: 600,
					layout: 'vertical',
					fill: {
						type: 'linear',
						angle: 165,
						stops: [
							{ offset: 0, color: '$bg-top' },
							{ offset: 1, color: '$bg-bottom' }
						]
					},
					children: [
						{
							type: 'rectangle',
							id: 'hero-photo',
							width: 480,
							height: 320,
							cornerRadius: 16,
							fill: { type: 'image', src: '_images/hero.png' }
						},
						{
							type: 'text',
							id: 'hero-title',
							content: 'Quiet craft',
							fontFamily: 'Fraunces',
							fontSize: 48,
							fill: '#F5F3EF'
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({
			directions,
			preview,
			activeDirection: directions[0],
			device: 'desktop',
			rawPenJson: rawPen
		});

		expect(model.customFills.get('screen-hero')).toEqual([
			{
				type: 'linear',
				angle: 165,
				stops: [
					{ offset: 0, color: '#0E1015' },
					{ offset: 1, color: '#1B2030' }
				]
			}
		]);
		expect(model.customFills.get('hero-photo')).toEqual([{ type: 'image', src: '_images/hero.png' }]);
		expect(model.fontFamilies).toContain('Fraunces');
		expect(googleFontsHref(model.fontFamilies)).toContain('family=Fraunces:');
		expect(resolveDesignImageUrl('_images/hero.png', 'sess-1')).toBe('/design-images/sess-1/hero.png');

		const gradientsCreated: Array<Array<[number, string]>> = [];
		let drawnImages = 0;
		const dummyCtx: any = {
			measureText: (text: string) => ({ width: text.length * 8 }),
			save: () => {},
			restore: () => {},
			scale: () => {},
			translate: () => {},
			clearRect: () => {},
			beginPath: () => {},
			rect: () => {},
			roundRect: () => {},
			fill: () => {},
			stroke: () => {},
			fillText: () => {},
			fillRect: () => {},
			strokeRect: () => {},
			clip: () => {},
			createLinearGradient: () => {
				const stops: Array<[number, string]> = [];
				gradientsCreated.push(stops);
				return { addColorStop: (o: number, c: string) => stops.push([o, c]) };
			},
			drawImage: () => {
				drawnImages += 1;
			}
		};

		const fakeImg = { complete: true, naturalWidth: 800, naturalHeight: 600 } as unknown as HTMLImageElement;
		const imageCache = new Map<string, HTMLImageElement>([['/design-images/sess-1/hero.png', fakeImg]]);

		paintOpenPencilSceneCanvas({ clientWidth: 900, clientHeight: 600, getContext: () => dummyCtx } as any, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: null,
			sessionId: 'sess-1',
			imageCache
		});

		expect(gradientsCreated.length).toBeGreaterThanOrEqual(1);
		expect(gradientsCreated[0]).toEqual([
			[0, '#0E1015'],
			[1, '#1B2030']
		]);
		expect(drawnImages).toBe(1);
	});

	it('isolates light and dark frames on the same canvas and honors themeOverride', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			themes: { theme: ['light', 'dark'] },
			variables: {
				'color-bg': {
					type: 'color',
					value: [{ value: '#FFFFFF' }, { value: '#09090B', theme: { theme: 'dark' } }]
				},
				'color-fg': {
					type: 'color',
					value: [{ value: '#111111' }, { value: '#F4F4F5', theme: { theme: 'dark' } }]
				}
			},
			children: [
				{
					type: 'frame',
					id: 'light-screen',
					name: 'Light Screen',
					x: 0,
					y: 0,
					width: 400,
					height: 300,
					layout: 'vertical',
					fill: '$color-bg',
					theme: { theme: 'light' },
					children: [
						{ type: 'text', id: 'light-title', content: 'Light Title', fontSize: 20, fill: '$color-fg' }
					]
				},
				{
					type: 'frame',
					id: 'dark-screen',
					name: 'Dark Screen',
					x: 480,
					y: 0,
					width: 400,
					height: 300,
					layout: 'vertical',
					fill: '$color-bg',
					theme: { theme: 'dark' },
					children: [
						{ type: 'text', id: 'dark-title', content: 'Dark Title', fontSize: 20, fill: '$color-fg' }
					]
				}
			]
		});

		const paintAndCapture = (themeOverride: string | null) => {
			const model = buildStudioSceneModel({
				directions,
				preview,
				activeDirection: directions[0],
				rawPenJson: rawPen,
				themeOverride
			});
			const fills: string[] = [];
			const texts: Array<{ text: string; fillStyle: string }> = [];
			const dummyCtx: any = {
				measureText: (text: string) => ({ width: text.length * 8 }),
				save: () => {},
				restore: () => {},
				scale: () => {},
				translate: () => {},
				clearRect: () => {},
				beginPath: () => {},
				rect: () => {},
				roundRect: () => {},
				fill: () => fills.push(String(dummyCtx.fillStyle).toLowerCase()),
				stroke: () => {},
				fillText: (text: string) => texts.push({ text, fillStyle: String(dummyCtx.fillStyle).toLowerCase() }),
				fillRect: () => {},
				strokeRect: () => {},
				clip: () => {}
			};
			paintOpenPencilSceneCanvas({ clientWidth: 1000, clientHeight: 400, getContext: () => dummyCtx } as any, model, {
				panX: 0,
				panY: 0,
				zoom: 1,
				hoveredNodeId: null,
				selectedNodeId: null
			});
			return { model, fills, texts };
		};

		const defaultRes = paintAndCapture(null);
		expect(defaultRes.model.themes).toEqual(['light', 'dark']);
		expect(defaultRes.fills.some((f) => /#ffffff|rgb\(255,\s*255,\s*255\)/.test(f))).toBe(true);
		expect(defaultRes.fills.some((f) => /#09090b|rgb\(9,\s*9,\s*11\)/.test(f))).toBe(true);
		expect(defaultRes.texts.find((t) => t.text === 'Light Title')?.fillStyle).toMatch(/#111111|rgb\(17,\s*17,\s*17\)/);
		expect(defaultRes.texts.find((t) => t.text === 'Dark Title')?.fillStyle).toMatch(/#f4f4f5|rgb\(244,\s*244,\s*245\)/);

		const forcedLight = paintAndCapture('light');
		expect(forcedLight.fills.some((f) => /#09090b|rgb\(9,\s*9,\s*11\)/.test(f))).toBe(false);
		expect(forcedLight.texts.every((t) => /#111111|rgb\(17,\s*17,\s*17\)/.test(t.fillStyle))).toBe(true);

		const forcedDark = paintAndCapture('dark');
		expect(forcedDark.fills.some((f) => /#ffffff|rgb\(255,\s*255,\s*255\)/.test(f))).toBe(false);
		expect(forcedDark.texts.every((t) => /#f4f4f5|rgb\(244,\s*244,\s*245\)/.test(t.fillStyle))).toBe(true);
	});

	it('draws independent per-side strokes as lines without squaring stroke alpha', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			children: [
				{
					type: 'frame',
					id: 'screen',
					width: 400,
					height: 200,
					layout: 'vertical',
					fill: '#FFFFFF',
					children: [
						{
							type: 'frame',
							id: 'row-divider',
							width: 360,
							height: 48,
							stroke: { align: 'inside', thickness: { bottom: 1 }, fill: '#12241B20' }
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({ directions, preview, activeDirection: directions[0], rawPenJson: rawPen });
		const strokes: Array<{ strokeStyle: string; lineWidth: number; isLine: boolean; roundRectCalled: boolean }> = [];
		let roundRectCalledSinceBegin = false;
		let lineSinceBegin = false;
		const dummyCtx: any = {
			measureText: (t: string) => ({ width: t.length * 8 }),
			save: () => {},
			restore: () => {},
			scale: () => {},
			translate: () => {},
			clearRect: () => {},
			beginPath: () => {
				roundRectCalledSinceBegin = false;
				lineSinceBegin = false;
			},
			rect: () => {},
			roundRect: () => {
				roundRectCalledSinceBegin = true;
			},
			moveTo: () => {},
			lineTo: () => {
				lineSinceBegin = true;
			},
			fill: () => {},
			stroke: () => {
				strokes.push({
					strokeStyle: String(dummyCtx.strokeStyle),
					lineWidth: Number(dummyCtx.lineWidth),
					isLine: lineSinceBegin,
					roundRectCalled: roundRectCalledSinceBegin
				});
			},
			fillText: () => {},
			fillRect: () => {},
			strokeRect: () => {},
			clip: () => {}
		};

		paintOpenPencilSceneCanvas({ clientWidth: 500, clientHeight: 300, getContext: () => dummyCtx } as any, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: null
		});

		const lineStrokes = strokes.filter((s) => s.isLine && !s.roundRectCalled);
		expect(lineStrokes).toHaveLength(1);
		expect(lineStrokes[0].lineWidth).toBe(1);
		const alphaMatch = lineStrokes[0].strokeStyle.match(/rgba\([^,]+,[^,]+,[^,]+,\s*([\d.]+)\)/i);
		expect(alphaMatch).not.toBeNull();
		expect(Number(alphaMatch![1])).toBeCloseTo(0x20 / 255, 2);
	});

	it('centers text vertically, quotes multi-word font tokens, and collects bound fonts', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			variables: {
				'font-heading': { type: 'string', value: 'Plus Jakarta Sans' }
			},
			children: [
				{
					type: 'frame',
					id: 'btn-wrap',
					width: 240,
					height: 80,
					layout: 'none',
					fill: '#FFFFFF',
					children: [
						{
							type: 'text',
							id: 'btn-label',
							x: 0,
							y: 0,
							width: 200,
							height: 48,
							content: 'Checkout',
							fontFamily: '$font-heading',
							fontSize: 16,
							textAlignVertical: 'middle',
							fill: '#18181B'
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({ directions, preview, activeDirection: directions[0], rawPenJson: rawPen });
		expect(model.fontFamilies).toContain('Plus Jakarta Sans');

		const textCalls: Array<{ text: string; y: number; font: string }> = [];
		const dummyCtx: any = {
			measureText: (t: string) => ({ width: t.length * 8 }),
			save: () => {},
			restore: () => {},
			scale: () => {},
			translate: () => {},
			clearRect: () => {},
			beginPath: () => {},
			rect: () => {},
			roundRect: () => {},
			fill: () => {},
			stroke: () => {},
			fillText: (text: string, _x: number, y: number) => {
				textCalls.push({ text, y, font: String(dummyCtx.font) });
			},
			fillRect: () => {},
			strokeRect: () => {},
			clip: () => {}
		};

		paintOpenPencilSceneCanvas({ clientWidth: 300, clientHeight: 200, getContext: () => dummyCtx } as any, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: null
		});

		const labelCall = textCalls.find((c) => c.text === 'Checkout');
		expect(labelCall).toBeDefined();
		expect(labelCall!.y).toBeGreaterThan(4);
		expect(labelCall!.font).toContain('"Plus Jakarta Sans"');
	});

	it('extracts and paints radial fills, Lucide icons, multi/inner shadows, and textOverflow/tabularNums', () => {
		const rawPen = JSON.stringify({
			version: '1.0',
			variables: {
				'color-foreground': { type: 'color', value: '#111827' }
			},
			children: [
				{
					type: 'frame',
					id: 'prim-screen',
					x: 0,
					y: 0,
					width: 480,
					height: 360,
					layout: 'vertical',
					fill: {
						type: 'radial',
						cx: 0.5,
						cy: 0.25,
						r: 0.8,
						stops: [
							{ offset: 0, color: '#FFFFFF' },
							{ offset: 1, color: '#E8E3DA' }
						]
					},
					children: [
						{
							type: 'frame',
							id: 'shadow-card',
							width: 240,
							height: 120,
							fill: '#FAF8F5',
							effect: [
								{ type: 'shadow', color: '#0000001A', offset: { x: 0, y: 4 }, blur: 12 },
								{ type: 'shadow', color: '#0000000D', offset: { x: 0, y: 12 }, blur: 24 },
								{ type: 'shadow', shadowType: 'inner', color: '#FFFFFF99', offset: { x: 0, y: 1 }, blur: 2 }
							],
							children: [
								{ type: 'icon', id: 'ico-arrow', icon: 'ArrowRight', width: 20, height: 20, fill: '$color-foreground' },
								{
									type: 'text',
									id: 'clip-txt',
									width: 110,
									height: 24,
									textOverflow: 'ellipsis',
									maxLines: 1,
									tabularNums: true,
									content: 'Very long revenue headline value 123456',
									fontSize: 16,
									fill: '#111827'
								}
							]
						}
					]
				}
			]
		});

		const model = buildStudioSceneModel({ directions, preview, activeDirection: directions[0], rawPenJson: rawPen });
		expect(model.customFills.get('prim-screen')?.[0]).toMatchObject({ type: 'radial', cx: 0.5, cy: 0.25, r: 0.8 });
		expect(model.customIcons?.get('ico-arrow')).toMatchObject({ color: '#111827', strokeWidth: 1.75 });
		expect(model.customIcons?.get('ico-arrow')?.d).toContain('M5 12h14');
		expect(model.customShadows?.get('shadow-card')).toHaveLength(3);
		expect(model.customTextMeta?.get('clip-txt')).toEqual({ textOverflow: 'ellipsis', maxLines: 1, tabularNums: true });

		const paintedTexts: string[] = [];
		const shadowBlurs: number[] = [];
		let radialCalled = 0;
		const dummyCtx: any = {
			measureText: (t: string) => ({ width: t.length * 8 }),
			createRadialGradient: () => {
				radialCalled++;
				return { addColorStop: () => {} };
			},
			save: () => {},
			restore: () => {},
			scale: () => {},
			translate: () => {},
			clearRect: () => {},
			beginPath: () => {},
			rect: () => {},
			roundRect: () => {},
			fill: () => shadowBlurs.push(dummyCtx.shadowBlur ?? 0),
			stroke: () => {},
			fillText: (text: string) => paintedTexts.push(text),
			fillRect: () => {},
			strokeRect: () => {},
			clip: () => {}
		};

		paintOpenPencilSceneCanvas({ clientWidth: 600, clientHeight: 400, getContext: () => dummyCtx } as any, model, {
			panX: 0,
			panY: 0,
			zoom: 1,
			hoveredNodeId: null,
			selectedNodeId: null
		});

		expect(radialCalled).toBe(1);
		expect(shadowBlurs).toContain(12);
		expect(shadowBlurs).toContain(24);
		expect(shadowBlurs).toContain(2);
		expect(paintedTexts.some((t) => t.endsWith('…'))).toBe(true);
	});

	it('Stage 1 direction cards wrap text with fixed-width, clip cards, and use contrast ink on dark swatches and CTAs', () => {
		const indonesianDir: StudioDirection = {
			id: 'quiet-ledger',
			name: 'Quiet Ledger',
			summary: 'Layar hampir seluruhnya netral: kartu saldo navy sebagai satu-satunya bidang gelap dengan aksen cobalt.',
			rationale: 'Paling dekat dengan rasa aplikasi perbankan modern yang tenang tanpa kotak berwarna bersaing.',
			trade_offs: ['Terasa paling tenang, tapi bisa dianggap kurang ramai untuk pengguna yang terbiasa banyak banner.'],
			palette: [
				{ name: 'Cobalt', hex: '#1D4ED8' },
				{ name: 'Navy', hex: '#0B1225' },
				{ name: 'Latar', hex: '#F7F8FA' },
				{ name: 'Permukaan', hex: '#FFFFFF' },
				{ name: 'Garis', hex: '#E5E7EB' },
				{ name: 'Teks', hex: '#0B1225' }
			],
			typography: { heading: 'Inter', body: 'Inter' },
			layout: 'Satu kolom, margin 16, jarak antar-section 24.',
			recommended: true
		};

		const { doc } = buildStudioPenDocument({
			directions: [indonesianDir],
			preview: null,
			activeDirection: indonesianDir
		});

		const tile = doc.children[0] as any;
		expect(tile.clip).toBe(true);
		const header = tile.children.find((c: any) => c.id.endsWith('-header'));
		const summary = header.children.find((c: any) => c.id.endsWith('-summary'));
		expect(summary.textGrowth).toBe('fixed-width');
		expect(summary.width).toBeLessThan(tile.width);

		const paletteRow = tile.children.find((c: any) => c.id.endsWith('-palette'));
		const navySwatch = paletteRow.children[1];
		expect(navySwatch.children[0].fill).toBe('#FFFFFF');

		const cta = tile.children.find((c: any) => c.id === 'pick-direction-quiet-ledger');
		expect(cta.fill).toBe('#1D4ED8');
		expect(cta.children[0].fill).toBe('#FFFFFF');
	});

	it('resolves common fintech, Indonesian utility, and mobile navigation Lucide icons and aliases', () => {
		for (const name of [
			'qr-code',
			'scan-line',
			'smartphone',
			'wifi',
			'gamepad-2',
			'shield-check',
			'heart-pulse',
			'layout-grid',
			'percent',
			'house',
			'history',
			'plus-circle',
			'arrow-down-left',
			'more-horizontal'
		]) {
			expect(lucideIconPath(name), `expected icon path for ${name}`).toBeTruthy();
		}
	});
});

describe('text takes the room its own words need', () => {
	const PER_LETTER = 0.5;

	function drawingContext() {
		const drawn: { text: string; x: number; y: number }[] = [];
		const context: any = {
			font: '10px Inter',
			letterSpacing: '0px',
			measureText: (text: string) => {
				const size = Number(/(\d+(?:\.\d+)?)px/.exec(context.font)?.[1] ?? 10);
				return { width: text.length * (size * PER_LETTER + Number.parseFloat(context.letterSpacing)) };
			},
			fillText: (text: string, x: number, y: number) => drawn.push({ text, x, y })
		};
		for (const method of ['save', 'restore', 'scale', 'translate', 'clearRect', 'beginPath', 'rect', 'roundRect', 'fill', 'stroke', 'fillRect', 'strokeRect', 'clip']) {
			context[method] = () => {};
		}
		return { context, drawn };
	}

	function screen(children: object[]) {
		return JSON.stringify({
			version: '1.0',
			children: [{ type: 'frame', id: 'toko', layout: 'vertical', width: 640, height: 900, padding: 40, gap: 16, fill: '#FFFFFF', children }]
		});
	}

	function build(children: object[], context = drawingContext().context) {
		const model = buildStudioSceneModel({ directions, preview: null, activeDirection: directions[0], device: 'desktop', rawPenJson: screen(children), textContext: context });
		const box = (id: string) => model.graph.getAbsoluteBounds(id);
		return { model, box };
	}

	const text = (id: string, content: string, extra: object = {}) => ({ type: 'text', id, content, fontFamily: 'Inter', fontSize: 16, lineHeight: 1.5, fill: '#111827', ...extra });
	const button = (label: object) => ({ type: 'frame', id: 'cta', layout: 'horizontal', padding: [14, 24], fill: '#111827', children: [label] });

	it('puts what follows a wrapped headline below its last line', () => {
		const { box } = build([
			text('headline', 'Kaos santai, dibuat dengan jujur di Bandung', { fontSize: 64, lineHeight: 1.1, textGrowth: 'fixed-width', width: 'fill_container' }),
			text('subhead', 'Kenali dulu, lalu belanja.', { textGrowth: 'fixed-width', width: 'fill_container' })
		]);
		expect(box('headline').width).toBe(560);
		expect(box('headline').height).toBe(Math.ceil(3 * 64 * 1.1));
		expect(box('subhead').y).toBe(box('headline').y + box('headline').height + 16);
	});

	it('gives text the height of exactly the lines it is drawn on', () => {
		const { context, drawn } = drawingContext();
		const { model, box } = build([text('body', 'Katun adem untuk dipakai harian, dari pagi sampai malam, dijahit rapi di Bandung.', { textGrowth: 'fixed-width', width: 'fill_container', letterSpacing: 1 })], context);
		paintOpenPencilSceneCanvas({ clientWidth: 700, clientHeight: 900, getContext: () => context } as any, model, { panX: 0, panY: 0, zoom: 1, hoveredNodeId: null, selectedNodeId: null });
		const lines = drawn.filter((line) => line.x === box('body').x && line.y >= box('body').y);
		expect(lines.length).toBeGreaterThan(1);
		expect(box('body').height).toBe(lines.length * 24);
	});

	const LABEL = 'Shop di Shopify';
	const LABEL_WIDTH = LABEL.length * 16 * PER_LETTER;

	it.each([
		['hugs its text', { width: 'fit_content' }],
		['wraps with no width', { textGrowth: 'fixed-width' }],
		['wraps but hugs', { textGrowth: 'fixed-width', width: 'fit_content' }],
		['wraps to fill a button that hugs', { textGrowth: 'fixed-width', width: 'fill_container' }]
	])('keeps a button label on one line when it %s', (_, sizing) => {
		const { box } = build([button(text('label', LABEL, sizing))]);
		expect(box('label').width).toBe(LABEL_WIDTH);
		expect(box('label').height).toBe(24);
		expect(box('cta').width).toBe(LABEL_WIDTH + 48);
	});

	it('keeps links in a row side by side', () => {
		const { box } = build([
			{ type: 'frame', id: 'nav', layout: 'horizontal', gap: 24, children: ['Katalog', 'Tentang', 'Kontak'].map((name) => text(`nav-${name.toLowerCase()}`, name, { textGrowth: 'fixed-width' })) }
		]);
		expect(box('nav-tentang').x).toBe(box('nav-katalog').x + 7 * 8 + 24);
		expect(box('nav-kontak').x).toBe(box('nav-tentang').x + 7 * 8 + 24);
	});

	it.each(['space-between', 'space_between'])('sends the links to the far edge with %s', (justifyContent) => {
		const { box } = build([{ type: 'frame', id: 'bar', layout: 'horizontal', width: 'fill_container', justifyContent, children: [text('brand', 'Prezip'), text('links', 'Katalog')] }]);
		expect(box('links').x + box('links').width).toBe(box('bar').x + box('bar').width);
	});

	it('wraps a paragraph with no width to its column', () => {
		const { box } = build([text('body', 'Katun adem untuk dipakai harian, dari pagi sampai malam, dijahit rapi di Bandung.', { textGrowth: 'fixed-width' })]);
		expect(box('body').width).toBe(560);
		expect(box('body').height).toBe(48);
	});

	it('keeps a title that ends in an ellipsis to its line limit', () => {
		const long = 'Kaos oversize katun tebal untuk dipakai harian di Bandung dan Jakarta';
		const { box } = build([
			text('one', long, { width: 'fill_container', textOverflow: 'ellipsis' }),
			text('two', `${long} ${long}`, { width: 'fill_container', textGrowth: 'fixed-width', textOverflow: 'ellipsis', maxLines: 2 })
		]);
		expect(box('one').height).toBe(24);
		expect(box('two').height).toBe(48);
	});

	it('leaves a width in pixels alone', () => {
		const { box } = build([{ type: 'frame', id: 'row', layout: 'horizontal', children: [text('note', 'Dikirim dari Bandung setiap hari', { textGrowth: 'fixed-width', width: 120 })] }]);
		expect(box('note').width).toBe(120);
	});

	it('draws a weight written as text at that weight', () => {
		const { model } = build([text('headline', 'Prezip', { fontWeight: '700' })]);
		expect(model.graph.getNode('headline')?.fontWeight).toBe(700);
	});

	it('names every font face the design draws with, once', () => {
		const { model } = build([
			text('headline', 'Prezip', { fontFamily: 'Fraunces', fontWeight: '700' }),
			text('again', 'Bandung', { fontFamily: 'Fraunces', fontWeight: '700' }),
			text('body', 'Kaos harian')
		]);
		expect([...model.fontFaces].sort()).toEqual(['400 16px Inter', '700 16px Fraunces']);
	});
});

describe('the canvas matches the exported image', () => {
	type Call = { method: string; args: any[]; style: Record<string, any> };

	function recorder() {
		const calls: Call[] = [];
		const context: any = { measureText: (text: string) => ({ width: text.length * 8 }) };
		const kept = ['fillStyle', 'strokeStyle', 'lineWidth', 'shadowColor', 'shadowBlur', 'shadowOffsetX', 'shadowOffsetY', 'textAlign', 'textBaseline', 'font', 'lineCap', 'lineJoin'];
		const saved: Record<string, any>[] = [];
		const now = () => Object.fromEntries(kept.map((key) => [key, context[key]]));
		context.save = () => saved.push(now());
		context.restore = () => Object.assign(context, saved.pop());
		for (const method of ['scale', 'translate', 'rotate', 'clearRect', 'beginPath', 'rect', 'roundRect', 'ellipse', 'moveTo', 'lineTo', 'bezierCurveTo', 'closePath', 'fill', 'stroke', 'fillText', 'fillRect', 'strokeRect', 'clip']) {
			context[method] = (...args: any[]) => calls.push({ method, args, style: now() });
		}
		context.createLinearGradient = (...args: any[]) => {
			const gradient = { gradient: args, addColorStop: () => {} };
			return gradient;
		};
		context.createRadialGradient = context.createLinearGradient;
		return { context, calls };
	}

	function draw(children: object[], { zoom = 1, components = [] as object[] } = {}) {
		const pen = { version: '1.0', children: [...components, { type: 'frame', id: 'layar', x: 0, y: 0, width: 400, height: 600, layout: 'none', fill: '#FFFFFF', children }] };
		const { context, calls } = recorder();
		const model = buildStudioSceneModel({ directions: [], preview: null, activeDirection: null, rawPenJson: JSON.stringify(pen), textContext: context });
		calls.length = 0;
		paintOpenPencilSceneCanvas({ clientWidth: 800, clientHeight: 800, getContext: () => context } as any, model, { panX: 0, panY: 0, zoom, hoveredNodeId: null, selectedNodeId: null });
		return { model, calls, drawn: (text: string) => calls.find((call) => call.method === 'fillText' && call.args[0] === text)! };
	}

	const card = { type: 'frame', id: 'kartu', reusable: true, x: 900, y: 0, layout: 'horizontal', padding: 8, fill: '#1B5E43', children: [{ type: 'text', id: 'jumlah', content: '1x', fontSize: 19, fontWeight: 400, fill: '#FFFFFF' }, { type: 'icon', id: 'tanda', icon: 'plus' }] };

	it('draws every change made to one use of a component', () => {
		const { model, drawn } = draw([{ type: 'ref', id: 'pesan', ref: 'kartu', descendants: { jumlah: { content: '2x', fontSize: 13, fontWeight: 600 }, tanda: { icon: 'minus', width: 16, height: 16 } } }], { components: [card] });
		expect(drawn('2x').style.font).toContain('600 13px');
		expect(model.graph.getNode('pesan')?.type).toBe('INSTANCE');
		expect(model.nodeTargets.get('pesan')?.kind).toBe('component');
		expect(model.graph.getAbsoluteBounds('pesan/tanda').width).toBe(16);
		expect(model.customIcons?.get('pesan/tanda')?.d).toBeTruthy();
	});

	it('draws an icon without a colour in white on a dark button and in ink on a light one', () => {
		const button = (id: string, fill: string) => ({ type: 'frame', id, layout: 'horizontal', fill, children: [{ type: 'icon', id: `${id}-icon`, icon: 'coffee' }] });
		const { model } = draw([button('gelap', '#123B2A'), button('terang', '#F4F1EA')]);
		expect(model.customIcons?.get('gelap-icon')?.color).toBe('#FFFFFF');
		expect(model.customIcons?.get('terang-icon')?.color).toBe('#111111');
	});

	it('draws a path where its own points say, whatever its size on paper', () => {
		const { calls } = draw([{ type: 'path', id: 'tali', geometry: 'M 40 60 L 160 60 L 160 220 Z', fill: '#8B421D' }]);
		expect(calls.find((call) => call.method === 'moveTo')?.args).toEqual([40, 60]);
		expect(calls.filter((call) => call.method === 'lineTo').map((call) => call.args).slice(0, 2)).toEqual([[160, 60], [160, 220]]);
	});

	it('scales a sized path from the 24 unit box icons are drawn in', () => {
		const { calls } = draw([{ type: 'path', id: 'cek', x: 10, y: 20, width: 48, height: 48, geometry: 'M 4 12 L 10 18', stroke: { fill: '#111111', thickness: 2 } }]);
		expect(calls.find((call) => call.method === 'moveTo')?.args).toEqual([18, 44]);
		expect(calls.filter((call) => call.method === 'stroke').at(-1)?.style.lineWidth).toBe(4);
	});

	it('stretches a gradient over the path it fills', () => {
		const { calls } = draw([{ type: 'path', id: 'badan', geometry: 'M 40 60 L 140 60 L 140 160 Z', fill: { type: 'linear', angle: 180, stops: [{ offset: 0, color: '#B86435' }, { offset: 1, color: '#622A10' }] } }]);
		const filled = calls.filter((call) => call.method === 'fill' && call.style.fillStyle?.gradient);
		expect(filled).toHaveLength(1);
		expect(filled[0].style.fillStyle.gradient).toEqual([0.5, 0, 0.5, 1].map((at) => expect.closeTo(at, 3)));
		const before = calls.slice(0, calls.indexOf(filled[0]));
		expect(before.findLast((call) => call.method === 'translate')?.args).toEqual([40, 60]);
		expect(before.findLast((call) => call.method === 'scale')?.args).toEqual([100, 100]);
	});

	it('paints a see-through gradient alone, with no solid colour under it', () => {
		const { calls } = draw([{ type: 'ellipse', id: 'bayangan', width: 200, height: 40, fill: { type: 'radial', stops: [{ offset: 0, color: '#4D433B99' }, { offset: 1, color: '#4D433B00' }] } }]);
		const start = calls.findIndex((call) => call.method === 'ellipse');
		const fills = calls.slice(start).filter((call) => call.method === 'fill');
		expect(fills).toHaveLength(1);
		expect(fills[0].style.fillStyle.gradient).toBeTruthy();
	});

	it('paints stacked fills in the order they were written', () => {
		const { calls } = draw([{ type: 'rectangle', id: 'tumpuk', width: 80, height: 80, fill: [{ type: 'linear', stops: [{ offset: 0, color: '#112233' }, { offset: 1, color: '#445566' }] }, '#FF000033'] }]);
		const fills = calls.filter((call) => call.method === 'fill').slice(-2);
		expect(fills[0].style.fillStyle.gradient).toBeTruthy();
		expect(fills[1].style.fillStyle).toMatch(/255, ?0, ?0|#ff0000/i);
	});

	it('keeps a shadow in proportion when the canvas is zoomed', () => {
		const shadowed = { type: 'rectangle', id: 'kartu-putih', width: 80, height: 80, fill: '#FFFFFF', effect: { type: 'shadow', color: '#00000033', offset: { x: 0, y: 8 }, blur: 20 } };
		const blurAt = (zoom: number) => draw([shadowed], { zoom }).calls.find((call) => call.method === 'fill' && call.style.shadowColor === '#00000033')!.style;
		expect(blurAt(1)).toMatchObject({ shadowBlur: 20, shadowOffsetY: 8 });
		expect(blurAt(0.5)).toMatchObject({ shadowBlur: 10, shadowOffsetY: 4 });
	});

	it('casts the shadow behind the box once, then paints the box without one', () => {
		const effect = [{ type: 'shadow', color: '#00000011', offset: { x: 0, y: 2 }, blur: 4 }, { type: 'shadow', color: '#00000022', offset: { x: 0, y: 8 }, blur: 24 }];
		const { calls } = draw([{ type: 'rectangle', id: 'melayang', width: 80, height: 80, fill: '#FAF8F5', effect }]);
		const fills = calls.filter((call) => call.method === 'fill').slice(-3);
		expect(fills.map((call) => call.style.shadowBlur ?? 0)).toEqual([4, 24, 0]);
		expect(fills[2].style.fillStyle).toMatch(/250, ?248, ?245|#faf8f5/i);
	});

	it('sits text on the same baseline', () => {
		const { drawn } = draw([{ type: 'text', id: 'judul', x: 20, y: 30, content: 'Kopi Teduh', fontSize: 20, lineHeight: 1.5, fill: '#111111' }]);
		expect(drawn('Kopi Teduh').style.textBaseline).toBe('alphabetic');
		expect(drawn('Kopi Teduh').args.slice(1)).toEqual([20, 51]);
	});

	it('shows white text on white as the export does, instead of hiding the mistake', () => {
		const { drawn } = draw([{ type: 'text', id: 'hilang', content: 'Tidak terbaca', fill: '#FFFFFF' }]);
		expect(drawn('Tidak terbaca').style.fillStyle).toMatch(/255, ?255, ?255|#ffffff/i);
	});

	it('keeps its own outline of a screen outside the design', () => {
		const { calls } = draw([]);
		const outline = calls.find((call) => call.method === 'stroke')!;
		const shape = calls.slice(0, calls.indexOf(outline)).findLast((call) => call.method === 'roundRect')!;
		expect(shape.args.slice(0, 4)).toEqual([-0.5, -0.5, 401, 601]);
	});

	it.each(['rectangle', 'ellipse', 'path', 'frame'])('fills nothing in a %s that has no fill', (type) => {
		const { calls } = draw([{ type, id: 'kosong', width: 40, height: 40, geometry: 'M 0 0 L 24 0 L 24 24 Z', stroke: { fill: '#111111', thickness: 1 } }]);
		const screenOnly = draw([]).calls.filter((call) => call.method === 'fill').length;
		expect(calls.filter((call) => call.method === 'fill')).toHaveLength(screenOnly);
	});

	it('turns a rotated shape around its own middle', () => {
		const { calls } = draw([{ type: 'rectangle', id: 'daun', x: 100, y: 60, width: 64, height: 28, rotation: 30, fill: '#1B5E43' }]);
		const turn = calls.findIndex((call) => call.method === 'rotate');
		expect(calls[turn - 1]).toMatchObject({ method: 'translate', args: [132, 74] });
		expect(calls.slice(turn).find((call) => call.method === 'roundRect')?.args.slice(0, 4)).toEqual([100, 60, 64, 28]);
	});

	it.each(Object.entries(exportedLayout.screens))('lays out %s like the export after tidying the file', (screen, rows) => {
		const { context } = recorder();
		const { graph } = buildStudioSceneModel({ directions: [], preview: null, activeDirection: null, rawPenJson: JSON.stringify(exportedLayout.pen), textContext: context });
		const start = graph.getAbsoluteBounds(screen);
		const boxes = [screen, ...graph.flattenTree(screen).map((entry) => entry.node.id)].map((id) => {
			const box = graph.getAbsoluteBounds(id);
			return [id.split('/').at(-1), box.x - start.x, box.y - start.y, box.width, box.height].map((value) => (typeof value === 'number' ? Math.round(value) : value));
		});
		expect(boxes).toEqual(rows);
	});

	it('draws text at the size and spacing its variables hold', () => {
		const pen = { variables: { 'text-lg': { type: 'number', value: 20 }, rapat: 2 }, children: [{ type: 'frame', id: 'layar', width: 400, children: [{ type: 'text', id: 'judul', content: 'Kopi', fontSize: '$text-lg', letterSpacing: '$rapat', fontWeight: 'Semi-Bold' }] }] };
		const { context } = recorder();
		const { graph } = buildStudioSceneModel({ directions: [], preview: null, activeDirection: null, rawPenJson: JSON.stringify(pen), textContext: context });
		expect(graph.getNode('judul')).toMatchObject({ fontSize: 20, letterSpacing: 2, fontWeight: 600, width: 38 });
	});

	it('skips a fill whose colour is not in the file', () => {
		const { calls } = draw([{ type: 'rectangle', id: 'campur', width: 80, height: 80, fill: [{ type: 'linear', stops: [{ offset: 0, color: '#112233' }, { offset: 1, color: '#445566' }] }, '$hilang'] }]);
		const fills = calls.filter((call) => call.method === 'fill');
		expect(fills.at(-1)?.style.fillStyle.gradient).toBeTruthy();
	});

	it.each([
		[undefined, 'round', 'round'],
		[{ cap: 'butt', join: 'miter' }, 'butt', 'miter'],
		[{ cap: 'square', join: 'bevel' }, 'square', 'bevel']
	])('ends path lines as written: %o', (ends, cap, join) => {
		const { calls } = draw([{ type: 'path', id: 'garis', geometry: 'M 0 0 L 24 24', stroke: { fill: '#111111', thickness: 2, ...ends } }]);
		expect(calls.filter((call) => call.method === 'stroke').at(-1)?.style).toMatchObject({ lineCap: cap, lineJoin: join });
	});

	it('draws a stroke without a side inside the box', () => {
		const { calls } = draw([{ type: 'rectangle', id: 'kolom', x: 10, y: 10, width: 100, height: 40, stroke: { fill: '#111111', thickness: 2 } }]);
		const stroke = calls.filter((call) => call.method === 'stroke').at(-1)!;
		const shape = calls.slice(0, calls.indexOf(stroke)).findLast((call) => call.method === 'roundRect')!;
		expect(shape.args.slice(0, 4)).toEqual([11, 11, 98, 38]);
	});
});
