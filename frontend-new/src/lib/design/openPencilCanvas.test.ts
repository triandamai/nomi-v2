import { describe, expect, it } from 'vitest';
import {
	buildStudioSceneModel,
	exportStudioSceneToSVG,
	getStudioTargetBounds,
	googleFontsHref,
	hitTestStudioScene,
	paintOpenPencilSceneCanvas,
	resolveDesignImageUrl
} from './openPencilCanvas';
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

		// Check canvas painting paints high-contrast text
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
		// White text on light artboard was normalized to high-contrast ink
		const lblCall = textCalls.find((c) => c.args[0] === 'Net Cash Flow');
		expect(lblCall?.fillStyle).toBe('#1A1917');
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
});
