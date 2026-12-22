import {
	computeAllLayouts,
	createEditor,
	createLinter,
	recommended,
	renderNodesToSVG,
	setTextMeasurer,
	type Editor,
	type TextMeasurer
} from '@open-pencil/core';
import { parsePenFile, type PenDocument, type PenNode, type PenVariable } from '@open-pencil/pen';
import { colorToCSS, parseColor } from '@open-pencil/scene-graph/color';
import type { Color, SceneGraph, SceneNode, VariableValue } from '@open-pencil/scene-graph';
import {
	CANVAS_ARTBOARD_WIDTHS,
	type Device,
	type StudioDirection,
	type StudioElement,
	type StudioElementKind,
	type StudioPin,
	type StudioPreview,
	isPenPreview
} from './designStudio';
import { lucideIconPath } from './lucideIcons';

export interface StudioCanvasFrame {
	id: string;
	nodeId: string;
	kind: 'direction' | 'design-system' | 'page';
	title: string;
	subtitle: string;
	pagePath: string | null;
	directionId: string | null;
	x: number;
	y: number;
	width: number;
	height: number;
}

export interface StudioNodeTarget {
	nodeId: string;
	elementId: string | null;
	pagePath: string | null;
	label: string;
	kind: StudioElementKind | 'page' | 'direction-cta';
	directionId?: string;
}

export interface StudioTokenVariable {
	id: string;
	name: string;
	type: 'COLOR' | 'FLOAT' | 'STRING' | 'BOOLEAN';
	cssValue: string;
}

export interface StudioLintIssue {
	ruleId: string;
	severity: 'error' | 'warning' | 'info';
	message: string;
	nodeId: string;
}

export type StudioCustomFill =
	| {
			type: 'linear';
			angle: number;
			stops: Array<{ offset: number; color: string }>;
	  }
	| {
			type: 'radial';
			cx: number;
			cy: number;
			r: number;
			stops: Array<{ offset: number; color: string }>;
	  }
	| {
			type: 'image';
			src: string;
	  };

export interface StudioCustomIcon {
	d: string;
	color: string;
	strokeWidth: number;
}

export interface StudioCustomShadow {
	inner: boolean;
	color: string;
	blur: number;
	dx: number;
	dy: number;
	spread: number;
}

export interface StudioTextMeta {
	textOverflow?: 'ellipsis' | 'clip';
	maxLines?: number;
	tabularNums?: boolean;
}

export interface StudioSceneModel {
	penDocument: PenDocument;
	penJson: string;
	graph: SceneGraph;
	editor: Editor;
	pageId: string;
	frames: StudioCanvasFrame[];
	nodeTargets: Map<string, StudioNodeTarget>;
	elementNodeIds: Map<string, string>;
	pageNodeIds: Map<string, string>;
	variables: StudioTokenVariable[];
	lintIssues: StudioLintIssue[];
	/** Linear/radial gradients and image fills preserved per node id for Canvas2D painting. */
	customFills: Map<string, StudioCustomFill[]>;
	/** Lucide 24x24 stroke icons preserved per node id. */
	customIcons?: Map<string, StudioCustomIcon>;
	/** Multi-layer drop & inner shadows preserved per node id. */
	customShadows?: Map<string, StudioCustomShadow[]>;
	/** Text overflow, maxLines, and tabularNums metadata preserved per node id. */
	customTextMeta?: Map<string, StudioTextMeta>;
	/** Unique non-system font families referenced by text nodes (for dynamic Google Fonts loading). */
	fontFamilies: string[];
	fontFaces: string[];
	/** Theme mode names declared by the `.pen` document (e.g. `['light', 'dark']`). */
	themes: string[];
	/** Resolved theme mode per node id (top-level carry-forward + explicit node overrides). */
	frameThemes: Map<string, string>;
	/** Active preview theme override, or `null` when each frame uses its declared theme. */
	themeOverride: string | null;
	/** The version's `.pen` file arrived but couldn't be read, so nothing of it is drawn. */
	penUnreadable: boolean;
}

export interface StudioHitResult {
	target: StudioNodeTarget;
	bounds: { x: number; y: number; width: number; height: number };
	pin: StudioPin;
}

function safeHex(raw: string | undefined, fallback: string): string {
	if (!raw) return fallback;
	const trimmed = raw.trim();
	if (/^#[0-9a-fA-F]{3,8}$/.test(trimmed)) return trimmed;
	return fallback;
}

function swatchLabel(swatch: { name?: string; role?: string } | undefined): string {
	if (!swatch) return 'color';
	return swatch.name ?? swatch.role ?? 'color';
}

function directionSummary(d: StudioDirection): string {
	return d.summary ?? (d as unknown as { looks_like?: string }).looks_like ?? '';
}

function directionRationale(d: StudioDirection): string {
	return d.rationale ?? (d as unknown as { why_it_fits?: string }).why_it_fits ?? '';
}

function directionTradeOffs(d: StudioDirection): string {
	if (Array.isArray(d.trade_offs)) return d.trade_offs.join('; ');
	return String(d.trade_offs ?? '');
}

function headingFont(d: StudioDirection): string {
	return (
		d.typography?.heading ??
		(d.typography as unknown as { heading_font?: string })?.heading_font ??
		'Instrument Serif'
	);
}

function bodyFont(d: StudioDirection): string {
	return (
		d.typography?.body ??
		(d.typography as unknown as { body_font?: string })?.body_font ??
		'Inter'
	);
}

function parseHexRgb(hex: string): [number, number, number] | null {
	const cleaned = hex.trim().replace(/^#/, '');
	const full =
		cleaned.length === 3
			? cleaned
					.split('')
					.map((c) => c + c)
					.join('')
			: cleaned.slice(0, 6);
	if (!/^[0-9a-fA-F]{6}$/.test(full)) return null;
	return [
		parseInt(full.slice(0, 2), 16),
		parseInt(full.slice(2, 4), 16),
		parseInt(full.slice(4, 6), 16)
	];
}

function relativeLuminance(hex: string): number {
	const rgb = parseHexRgb(hex);
	if (!rgb) return 0.5;
	const [r, g, b] = rgb.map((v) => {
		const s = v / 255;
		return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
	});
	return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastInk(bgHex: string): string {
	return relativeLuminance(bgHex) < 0.36 ? '#FFFFFF' : '#111827';
}

function colorSaturation(hex: string): number {
	const rgb = parseHexRgb(hex);
	if (!rgb) return 0;
	const [r, g, b] = rgb.map((v) => v / 255);
	const max = Math.max(r, g, b);
	const min = Math.min(r, g, b);
	return max === 0 ? 0 : (max - min) / max;
}

function paletteColor(
	direction: StudioDirection | null,
	matcher: RegExp,
	fallbackIndex: number,
	fallbackHex: string
): string {
	if (!direction || !direction.palette || direction.palette.length === 0) return fallbackHex;
	const matched = direction.palette.find((entry) => matcher.test(swatchLabel(entry)));
	if (matched) return safeHex(matched.hex, fallbackHex);
	const byIdx = direction.palette[fallbackIndex];
	return byIdx ? safeHex(byIdx.hex, fallbackHex) : fallbackHex;
}

function pickAccentColor(
	direction: StudioDirection | null,
	bgHex: string,
	fallbackHex: string
): string {
	if (!direction || !direction.palette || direction.palette.length === 0) return fallbackHex;
	const matched = direction.palette.find((entry) =>
		/accent|aksen|brand|primary|utama|cta|cobalt|signal/i.test(swatchLabel(entry))
	);
	if (matched) {
		const hex = safeHex(matched.hex, fallbackHex);
		if (Math.abs(relativeLuminance(hex) - relativeLuminance(bgHex)) > 0.08) return hex;
	}
	// Otherwise prefer the most saturated palette swatch distinct from background
	let bestHex: string | null = null;
	let bestSat = 0.18;
	for (const entry of direction.palette) {
		const hex = safeHex(entry.hex, '');
		if (!hex) continue;
		const sat = colorSaturation(hex);
		if (sat > bestSat && Math.abs(relativeLuminance(hex) - relativeLuminance(bgHex)) > 0.08) {
			bestSat = sat;
			bestHex = hex;
		}
	}
	if (bestHex) return bestHex;
	// Fallback to a high-contrast ink/accent rather than white-on-white
	const bgLum = relativeLuminance(bgHex);
	return bgLum > 0.5 ? '#111827' : fallbackHex;
}

function slugifyId(raw: string): string {
	return (
		raw
			.toLowerCase()
			.replace(/[^a-z0-9]+/g, '-')
			.replace(/^-+|-+$/g, '') || 'node'
	);
}

/**
 * Builds an OpenPencil `.pen` document representing the current Design Studio state:
 * - Stage 1 (`!preview && directions.length > 0`): Style-Tile Artboard frames on the infinite canvas
 * - Stage 2 & 3 (`preview`): Design System & Variables frame + Multi-Page App Flow frames
 */
export function buildStudioPenDocument(options: {
	directions: StudioDirection[];
	preview: StudioPreview | null;
	activeDirection: StudioDirection | null;
	device?: Device;
}): {
	doc: PenDocument;
	frameMeta: Omit<StudioCanvasFrame, 'x' | 'y' | 'width' | 'height'>[];
	nodeTargets: Map<string, StudioNodeTarget>;
	elementNodeIds: Map<string, string>;
	pageNodeIds: Map<string, string>;
} {
	const { directions, preview, activeDirection, device = 'desktop' } = options;
	const variables: Record<string, PenVariable> = {};
	const frameMeta: Omit<StudioCanvasFrame, 'x' | 'y' | 'width' | 'height'>[] = [];
	const nodeTargets = new Map<string, StudioNodeTarget>();
	const elementNodeIds = new Map<string, string>();
	const pageNodeIds = new Map<string, string>();

	const dir = activeDirection ?? directions[0] ?? null;
	const bgHex = paletteColor(dir, /bg|background|canvas|paper|latar/i, 0, '#FAF8F5');
	const surfaceHex = paletteColor(dir, /surface|card|panel|muted|permukaan/i, 1, '#F1ECE4');
	const textHex = paletteColor(dir, /text|ink|fg|foreground|primary-text|teks/i, 2, '#1A1917');
	const accentHex = pickAccentColor(dir, bgHex, '#C85A32');
	const borderHex = paletteColor(dir, /border|line|divider|stroke|garis/i, 1, '#DCD5CA');

	variables['color-bg'] = { type: 'color', value: bgHex };
	variables['color-surface'] = { type: 'color', value: surfaceHex };
	variables['color-text'] = { type: 'color', value: textHex };
	variables['color-accent'] = { type: 'color', value: accentHex };
	variables['color-border'] = { type: 'color', value: borderHex };

	if (dir) {
		for (const swatch of dir.palette ?? []) {
			const tokenName = `palette-${slugifyId(swatchLabel(swatch))}`;
			variables[tokenName] = { type: 'color', value: safeHex(swatch.hex, accentHex) };
		}
		variables['font-heading'] = {
			type: 'string',
			value: headingFont(dir)
		};
		variables['font-body'] = {
			type: 'string',
			value: bodyFont(dir)
		};
	}

	const children: PenNode[] = [];

	// Stage 1: Style Direction Exploration Artboards when no preview exists yet
	if (!preview && directions.length > 0) {
		const tileW = 460;
		const tileGap = 56;
		const cardW = tileW - 56;
		const innerTextW = cardW - 28;
		directions.forEach((d, idx) => {
			const frameId = `direction-frame-${slugifyId(d.id)}`;
			const dBg = paletteColor(d, /bg|background|canvas|paper|latar/i, 0, '#FAF8F5');
			const dSurface = paletteColor(d, /surface|card|panel|permukaan/i, 1, '#F1ECE4');
			const rawText = paletteColor(d, /text|ink|fg|foreground|teks/i, 2, '#1A1917');
			const dText =
				Math.abs(relativeLuminance(rawText) - relativeLuminance(dSurface)) < 0.25
					? contrastInk(dSurface)
					: rawText;
			const dAccent = pickAccentColor(d, dBg, '#C85A32');
			const ctaInk = contrastInk(dAccent);
			const ctaId = `pick-direction-${slugifyId(d.id)}`;
			const dHeading = headingFont(d);
			const dBody = bodyFont(d);
			const swatchCount = Math.max(1, Math.min(6, (d.palette ?? []).length));
			const swatchW = Math.floor((cardW - (swatchCount - 1) * 8) / swatchCount);

			const studioText = (node: PenNode & StudioTextMeta): PenNode => node;

			const swatches: PenNode[] = (d.palette ?? []).slice(0, 6).map((swatch, sIdx) => {
				const fillHex = safeHex(swatch.hex, dAccent);
				return {
					type: 'frame',
					id: `${frameId}-swatch-${sIdx}`,
					name: `${swatchLabel(swatch)} (${swatch.hex})`,
					width: swatchW,
					height: 54,
					cornerRadius: 8,
					clip: true,
					fill: fillHex,
					stroke: { align: 'inside', thickness: 1, fill: borderHex },
					layout: 'vertical',
					padding: 6,
					justifyContent: 'end',
					children: [
						studioText({
							type: 'text',
							id: `${frameId}-swatch-hex-${sIdx}`,
							name: swatchLabel(swatch),
							content: swatch.hex,
							width: swatchW - 12,
							textGrowth: 'fixed-width',
							textOverflow: 'ellipsis',
							maxLines: 1,
							fontSize: 9,
							fontWeight: 600,
							fill: contrastInk(fillHex)
						})
					]
				};
			});

			const tileNode: PenNode = {
				type: 'frame',
				id: frameId,
				name: d.recommended ? `${d.name} ★` : d.name,
				x: idx * (tileW + tileGap),
				y: 0,
				width: tileW,
				height: 628,
				clip: true,
				fill: dBg,
				cornerRadius: 16,
				stroke: {
					align: 'inside',
					thickness: d.recommended ? 2 : 1,
					fill: d.recommended ? dAccent : borderHex
				},
				layout: 'vertical',
				padding: 28,
				gap: 16,
				children: [
					{
						type: 'frame',
						id: `${frameId}-header`,
						name: 'Direction Header',
						width: cardW,
						height: 112,
						clip: true,
						fill: dSurface,
						cornerRadius: 10,
						layout: 'vertical',
						padding: 14,
						gap: 6,
						children: [
							studioText({
								type: 'text',
								id: `${frameId}-title`,
								name: d.name,
								content: d.recommended ? `${d.name} · Recommended` : d.name,
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 1,
								fontFamily: dHeading,
								fontSize: 19,
								lineHeight: 1.2,
								fontWeight: 700,
								fill: dText
							}),
							studioText({
								type: 'text',
								id: `${frameId}-summary`,
								name: 'Look & Feel',
								content: directionSummary(d),
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 3,
								fontFamily: dBody,
								fontSize: 12,
								lineHeight: 1.4,
								fill: dText
							})
						]
					},
					{
						type: 'frame',
						id: `${frameId}-palette`,
						name: 'Colour Palette',
						width: cardW,
						height: 56,
						clip: true,
						layout: 'horizontal',
						gap: 8,
						children: swatches
					},
					{
						type: 'frame',
						id: `${frameId}-type-card`,
						name: 'Typography Specimen',
						width: cardW,
						height: 140,
						clip: true,
						fill: dSurface,
						cornerRadius: 10,
						layout: 'vertical',
						padding: 14,
						gap: 6,
						children: [
							studioText({
								type: 'text',
								id: `${frameId}-heading-font`,
								name: 'Heading Specimen',
								content: `Aa · ${dHeading}`,
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 1,
								fontFamily: dHeading,
								fontSize: 19,
								lineHeight: 1.2,
								fontWeight: 700,
								fill: dText
							}),
							studioText({
								type: 'text',
								id: `${frameId}-body-font`,
								name: 'Body Specimen',
								content: `Body: ${dBody}`,
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 2,
								fontFamily: dBody,
								fontSize: 12,
								lineHeight: 1.35,
								fill: dText
							}),
							studioText({
								type: 'text',
								id: `${frameId}-why`,
								name: 'Why it fits',
								content: directionRationale(d),
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 3,
								fontSize: 11,
								lineHeight: 1.4,
								fill: dText
							})
						]
					},
					{
						type: 'frame',
						id: `${frameId}-layout-card`,
						name: 'Layout & Trade-offs',
						width: cardW,
						height: 148,
						clip: true,
						fill: dSurface,
						cornerRadius: 10,
						layout: 'vertical',
						padding: 14,
						gap: 8,
						children: [
							studioText({
								type: 'text',
								id: `${frameId}-layout-text`,
								name: 'Layout Structure',
								content: `Layout: ${d.layout}`,
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 3,
								fontSize: 12,
								lineHeight: 1.35,
								fontWeight: 600,
								fill: dText
							}),
							studioText({
								type: 'text',
								id: `${frameId}-tradeoffs`,
								name: 'Trade-offs',
								content: `Trade-offs: ${directionTradeOffs(d)}`,
								width: innerTextW,
								textGrowth: 'fixed-width',
								textOverflow: 'ellipsis',
								maxLines: 3,
								fontSize: 11,
								lineHeight: 1.4,
								fill: dText
							})
						]
					},
					{
						type: 'frame',
						id: ctaId,
						name: `Pick ${d.name}`,
						width: cardW,
						height: 44,
						clip: true,
						fill: dAccent,
						cornerRadius: 10,
						layout: 'horizontal',
						justifyContent: 'center',
						alignItems: 'center',
						padding: 10,
						children: [
							studioText({
								type: 'text',
								id: `${ctaId}-label`,
								name: 'CTA Label',
								content: `Pick ${d.name} → Build Design System`,
								width: innerTextW,
								textGrowth: 'fixed-width',
								textAlign: 'center',
								textOverflow: 'ellipsis',
								maxLines: 1,
								fontSize: 13,
								fontWeight: 600,
								fill: ctaInk
							})
						]
					}
				]
			};

			children.push(tileNode);
			frameMeta.push({
				id: frameId,
				nodeId: frameId,
				kind: 'direction',
				title: d.name,
				subtitle: d.recommended ? 'Recommended direction' : 'Style direction',
				pagePath: null,
				directionId: d.id
			});
			nodeTargets.set(ctaId, {
				nodeId: ctaId,
				elementId: null,
				pagePath: null,
				label: `Pick ${d.name}`,
				kind: 'direction-cta',
				directionId: d.id
			});
			nodeTargets.set(frameId, {
				nodeId: frameId,
				elementId: null,
				pagePath: null,
				label: d.name,
				kind: 'direction-cta',
				directionId: d.id
			});
		});

		return {
			doc: { version: '1.0', variables, children },
			frameMeta,
			nodeTargets,
			elementNodeIds,
			pageNodeIds
		};
	}

	if (!preview) {
		return {
			doc: { version: '1.0', variables, children: [] },
			frameMeta,
			nodeTargets,
			elementNodeIds,
			pageNodeIds
		};
	}

	let cursorX = 0;
	const frameGap = 88;

	// Stage 2: Design System & Variable Tokens Frame on the left of the canvas
	const components = preview.elements.filter((el) => el.kind === 'component');
	if (dir || components.length > 0) {
		const dsWidth = 520;
		const dsFrameId = 'design-system-artboard';
		const swatchNodes: PenNode[] = (dir?.palette ?? []).slice(0, 6).map((swatch, idx) => {
			const label = swatchLabel(swatch);
			return {
				type: 'frame',
				id: `ds-token-swatch-${idx}`,
				name: `${label} (${swatch.hex})`,
				width: 72,
				height: 56,
				cornerRadius: 8,
				fill: safeHex(swatch.hex, accentHex),
				stroke: { align: 'inside', thickness: 1, fill: borderHex },
				layout: 'vertical',
				padding: 6,
				justifyContent: 'end',
				children: [
					{
						type: 'text',
						id: `ds-token-swatch-label-${idx}`,
						name: label,
						content: label,
						fontSize: 9,
						fontWeight: 600,
						fill: textHex
					}
				]
			};
		});

		const componentRows: PenNode[] = components.slice(0, 8).map((comp) => {
			const compNodeId = `ds-comp-${slugifyId(comp.id)}`;
			const firstPage = comp.pages[0] ?? preview.pages[0]?.path ?? 'index.html';
			nodeTargets.set(compNodeId, {
				nodeId: compNodeId,
				elementId: comp.id,
				pagePath: firstPage,
				label: comp.label,
				kind: 'component'
			});
			return {
				type: 'frame',
				id: compNodeId,
				name: comp.label,
				reusable: true,
				width: dsWidth - 48,
				height: 48,
				fill: surfaceHex,
				cornerRadius: 10,
				stroke: { align: 'inside', thickness: 1, fill: accentHex },
				layout: 'horizontal',
				padding: 12,
				justifyContent: 'space-between',
				alignItems: 'center',
				children: [
					{
						type: 'text',
						id: `${compNodeId}-title`,
						name: comp.label,
						content: `❖ ${comp.label}`,
						fontSize: 13,
						fontWeight: 600,
						fill: textHex
					},
					{
						type: 'text',
						id: `${compNodeId}-slug`,
						name: comp.id,
						content: `#${comp.id} · ${comp.pages.length}p`,
						fontSize: 11,
						fill: accentHex
					}
				]
			};
		});

		const dsHeight = Math.max(420, 220 + componentRows.length * 58);
		const dsNode: PenNode = {
			type: 'frame',
			id: dsFrameId,
			name: `Design System · ${dir?.name ?? preview.direction_id}`,
			x: cursorX,
			y: 0,
			width: dsWidth,
			height: dsHeight,
			fill: bgHex,
			cornerRadius: 16,
			stroke: { align: 'inside', thickness: 1, fill: borderHex },
			layout: 'vertical',
			padding: 24,
			gap: 16,
			children: [
				{
					type: 'frame',
					id: 'ds-header',
					name: 'Design System Header',
					width: dsWidth - 48,
					height: 60,
					fill: surfaceHex,
					cornerRadius: 10,
					layout: 'vertical',
					padding: 12,
					gap: 4,
					children: [
						{
							type: 'text',
							id: 'ds-title',
							name: 'System Title',
							content: `Design System · ${dir?.name ?? preview.direction_id}`,
							fontFamily: '$font-heading',
							fontSize: 18,
							fontWeight: 700,
							fill: '$color-text'
						},
						{
							type: 'text',
							id: 'ds-subtitle',
							name: 'Typography Tokens',
							content: dir
								? `${headingFont(dir)} / ${bodyFont(dir)}`
								: `${components.length} reusable components`,
							fontSize: 12,
							fill: '$color-text'
						}
					]
				},
				...(swatchNodes.length > 0
					? [
							{
								type: 'frame',
								id: 'ds-swatches-row',
								name: 'Variable Tokens',
								width: dsWidth - 48,
								height: 64,
								layout: 'horizontal',
								gap: 8,
								children: swatchNodes
							} satisfies PenNode
						]
					: []),
				...componentRows
			]
		};

		children.push(dsNode);
		frameMeta.push({
			id: dsFrameId,
			nodeId: dsFrameId,
			kind: 'design-system',
			title: `Design System · ${dir?.name ?? preview.direction_id}`,
			subtitle: 'Tokens & Reusable Components',
			pagePath: preview.pages[0]?.path ?? null,
			directionId: preview.direction_id
		});
		cursorX += dsWidth + frameGap;
	}

	// Stage 3: Multi-Page App Flow Artboards
	const artboardWidth = CANVAS_ARTBOARD_WIDTHS[device];
	const innerWidth = artboardWidth - 48;

	preview.pages.forEach((page, pageIdx) => {
		const pageFrameId = `page-frame-${pageIdx}-${slugifyId(page.path)}`;
		const pageElements: StudioElement[] = preview.elements.filter((el) =>
			el.pages.includes(page.path)
		);

		const sectionNodes: PenNode[] = pageElements.map((el, elIdx) => {
			const nodeId = `node-p${pageIdx}-${slugifyId(el.id)}`;
			const isComponent = el.kind === 'component';
			const isSection = el.kind === 'section';
			const boxHeight = isComponent ? 72 : isSection ? 148 : 88;

			elementNodeIds.set(`${page.path}::${el.id}`, nodeId);
			if (!elementNodeIds.has(el.id)) {
				elementNodeIds.set(el.id, nodeId);
			}
			nodeTargets.set(nodeId, {
				nodeId,
				elementId: el.id,
				pagePath: page.path,
				label: el.label,
				kind: el.kind
			});

			return {
				type: 'frame',
				id: nodeId,
				name: el.label,
				reusable: isComponent,
				width: innerWidth,
				height: boxHeight,
				fill: isComponent ? surfaceHex : isSection && elIdx === 0 ? surfaceHex : bgHex,
				cornerRadius: 12,
				stroke: {
					align: 'inside',
					thickness: isComponent ? 1.5 : 1,
					fill: isComponent ? accentHex : borderHex
				},
				layout: 'vertical',
				padding: 16,
				gap: 8,
				children: [
					{
						type: 'frame',
						id: `${nodeId}-bar`,
						name: `${el.label} Header`,
						width: innerWidth - 32,
						height: 24,
						layout: 'horizontal',
						justifyContent: 'space-between',
						alignItems: 'center',
						children: [
							{
								type: 'text',
								id: `${nodeId}-title`,
								name: el.label,
								content: isComponent ? `❖ ${el.label}` : el.label,
								fontFamily: isSection ? '$font-heading' : '$font-body',
								fontSize: isSection ? 18 : 14,
								fontWeight: 700,
								fill: '$color-text'
							},
							{
								type: 'text',
								id: `${nodeId}-badge`,
								name: el.id,
								content: `${el.kind} · #${el.id}`,
								fontSize: 11,
								fontWeight: 500,
								fill: isComponent ? '$color-accent' : '$color-text'
							}
						]
					},
					{
						type: 'text',
						id: `${nodeId}-desc`,
						name: 'Layer Summary',
						content:
							el.pages.length > 1
								? `Shared ${el.kind} across ${el.pages.length} pages (${el.pages.join(', ')}) — click to pin feedback`
								: `${el.kind === 'section' ? 'Page section' : 'Interactive layer'} on ${page.title} (${page.path}) — click anywhere to inspect or pin feedback`,
						fontFamily: '$font-body',
						fontSize: 12,
						fill: '$color-text'
					}
				]
			};
		});

		const frameHeight = Math.max(
			560,
			120 +
				sectionNodes.reduce(
					(sum, n) => sum + (typeof n.height === 'number' ? n.height : 110) + 16,
					0
				)
		);

		const pageFrame: PenNode = {
			type: 'frame',
			id: pageFrameId,
			name: `${page.title} (${page.path})`,
			x: cursorX,
			y: 0,
			width: artboardWidth,
			height: frameHeight,
			fill: '$color-bg',
			cornerRadius: 16,
			stroke: { align: 'inside', thickness: 1, fill: borderHex },
			layout: 'vertical',
			padding: 24,
			gap: 16,
			children: [
				{
					type: 'frame',
					id: `${pageFrameId}-chrome`,
					name: 'Artboard Header',
					width: innerWidth,
					height: 52,
					fill: '$color-surface',
					cornerRadius: 10,
					layout: 'horizontal',
					padding: 14,
					justifyContent: 'space-between',
					alignItems: 'center',
					children: [
						{
							type: 'text',
							id: `${pageFrameId}-title`,
							name: page.title,
							content: page.title,
							fontFamily: '$font-heading',
							fontSize: 16,
							fontWeight: 700,
							fill: '$color-text'
						},
						{
							type: 'text',
							id: `${pageFrameId}-path`,
							name: page.path,
							content: `${page.path} · ${artboardWidth}px`,
							fontSize: 11,
							fill: '$color-accent'
						}
					]
				},
				...sectionNodes
			]
		};

		children.push(pageFrame);
		pageNodeIds.set(page.path, pageFrameId);
		nodeTargets.set(pageFrameId, {
			nodeId: pageFrameId,
			elementId: null,
			pagePath: page.path,
			label: page.title,
			kind: 'page'
		});
		frameMeta.push({
			id: pageFrameId,
			nodeId: pageFrameId,
			kind: 'page',
			title: page.title,
			subtitle: page.path,
			pagePath: page.path,
			directionId: preview.direction_id
		});

		cursorX += artboardWidth + frameGap;
	});

	return {
		doc: { version: '1.0', variables, children },
		frameMeta,
		nodeTargets,
		elementNodeIds,
		pageNodeIds
	};
}

/**
 * The preview page a top-level `.pen` frame is: the one named by its id or its name, else the
 * one in its place. A version's pages come from its frames (design_artifact::parse_pen_document).
 */
function pageOfFrame(
	preview: StudioPreview | null,
	frame: { id: string; name?: string },
	index: number
): StudioPreview['pages'][number] | undefined {
	const pages = preview?.pages ?? [];
	return pages.find((p) => p.path === frame.id) ?? pages.find((p) => !!frame.name && p.title === frame.name) ?? pages[index];
}

function normalizeVariableValue(value: unknown): unknown {
	if (!Array.isArray(value)) return value;
	return value
		.filter((entry): entry is Record<string, unknown> => entry !== null && typeof entry === 'object')
		.map((entry) => {
			if (entry.theme !== undefined) {
				if (!entry.theme || typeof entry.theme !== 'object' || Array.isArray(entry.theme) || Object.keys(entry.theme as Record<string, unknown>).length === 0) {
					const copy = { ...entry };
					delete copy.theme;
					return copy;
				}
			}
			return entry;
		});
}

function hugsWidth(node: Record<string, unknown>): boolean {
	return node.width === undefined || (typeof node.width === 'string' && node.width.startsWith('fit_content'));
}

function giveWrappingTextAWidth(parent: Record<string, unknown>): void {
	if (!Array.isArray(parent.children)) return;
	const parentHugs = hugsWidth(parent);
	const isColumn = parent.layout === 'vertical';
	for (const child of parent.children as Array<Record<string, unknown>>) {
		const fills = typeof child.width === 'string' && child.width.startsWith('fill_container');
		const hasNoWidth = hugsWidth(child) || (fills && parentHugs);
		if (child.type === 'text' && child.textGrowth === 'fixed-width' && hasNoWidth && parent.layout !== 'none') {
			if (isColumn && !parentHugs) {
				child.width = 'fill_container';
			} else {
				child.width = 'fit_content';
				delete child.textGrowth;
			}
		}
		giveWrappingTextAWidth(child);
	}
}

function normalizeRawPenDocument(
	doc: Record<string, unknown>,
	builtVariables: Record<string, PenVariable> | undefined,
	dir: StudioDirection | null,
	device: Device = 'desktop',
	customFills?: Map<string, StudioCustomFill[]>,
	frameThemes?: Map<string, string>,
	themeOverride: string | null = null,
	customIcons?: Map<string, StudioCustomIcon>,
	customShadows?: Map<string, StudioCustomShadow[]>,
	customTextMeta?: Map<string, StudioTextMeta>
): void {
	if (doc.themes && typeof doc.themes === 'object' && !Array.isArray(doc.themes)) {
		const cleanThemes: Record<string, string[]> = {};
		for (const [axis, values] of Object.entries(doc.themes as Record<string, unknown>)) {
			if (Array.isArray(values)) {
				const list = values.filter((v): v is string => typeof v === 'string' && v.length > 0);
				if (list.length > 0) cleanThemes[axis] = list;
			} else if (typeof values === 'string' && values.length > 0) {
				cleanThemes[axis] = [values];
			}
		}
		if (Object.keys(cleanThemes).length > 0) doc.themes = cleanThemes;
		else delete doc.themes;
	} else if (doc.themes !== undefined) {
		delete doc.themes;
	}

	const rawVarRecord: Record<string, unknown> = {};
	if (Array.isArray(doc.variables)) {
		for (const entry of doc.variables) {
			if (entry && typeof entry === 'object' && typeof (entry as { name?: unknown }).name === 'string') {
				rawVarRecord[(entry as { name: string }).name] = entry;
			}
		}
	} else if (doc.variables && typeof doc.variables === 'object') {
		Object.assign(rawVarRecord, doc.variables as Record<string, unknown>);
	}

	const normalizedVars: Record<string, PenVariable> = { ...(builtVariables ?? {}) };
	for (const [k, v] of Object.entries(rawVarRecord)) {
		if (!v) continue;
		if (typeof v === 'string') {
			const isHex = /^#[0-9a-fA-F]{3,8}$/.test(v.trim());
			normalizedVars[k] = isHex ? { type: 'color', value: v.trim() } : { type: 'string', value: v };
		} else if (typeof v === 'object' && 'value' in v) {
			const varObj = v as Record<string, unknown>;
			if (varObj.value === null || varObj.value === undefined) continue;
			normalizedVars[k] = {
				...(varObj as unknown as PenVariable),
				value: normalizeVariableValue(varObj.value) as PenVariable['value']
			};
		}
	}
	doc.variables = normalizedVars;

	const primaryThemes =
		doc.themes && typeof doc.themes === 'object' && !Array.isArray(doc.themes)
			? (Object.values(doc.themes as Record<string, string[]>)[0] ?? [])
			: [];
	const defaultTheme = primaryThemes[0] ?? 'light';

	function extractThemeName(rawTheme: unknown): string | null {
		if (typeof rawTheme === 'string' && rawTheme.trim()) return rawTheme.trim();
		if (rawTheme && typeof rawTheme === 'object' && !Array.isArray(rawTheme)) {
			for (const val of Object.values(rawTheme as Record<string, unknown>)) {
				if (typeof val === 'string' && val.trim()) return val.trim();
			}
		}
		return null;
	}

	function resolveVarColor(raw: string, activeTheme?: string): string {
		const trimmed = raw.trim();
		if (!trimmed.startsWith('$')) return trimmed;
		const key = trimmed.replace(/^\$(?:--)?/, '');
		const entry = normalizedVars[key] ?? normalizedVars[`--${key}`];
		if (!entry) return trimmed;
		const val = entry.value;
		if (typeof val === 'string') return val;
		if (Array.isArray(val) && val.length > 0) {
			const target = activeTheme?.trim().toLowerCase();
			if (target) {
				const themedMatch = val.find((item) => {
					if (!item || typeof item !== 'object') return false;
					const t = (item as { theme?: unknown }).theme;
					if (!t || typeof t !== 'object') return false;
					return Object.values(t as Record<string, unknown>).some(
						(v) => typeof v === 'string' && v.trim().toLowerCase() === target
					);
				});
				if (themedMatch && typeof (themedMatch as { value?: unknown }).value === 'string') {
					return (themedMatch as { value: string }).value;
				}
			}
			const fallback =
				val.find((item) => {
					if (!item || typeof item !== 'object') return false;
					const t = (item as { theme?: unknown }).theme;
					return !t || (typeof t === 'object' && Object.keys(t as Record<string, unknown>).length === 0);
				}) ?? val[0];
			if (typeof fallback === 'string') return fallback;
			if (fallback && typeof fallback === 'object' && typeof (fallback as { value?: unknown }).value === 'string') {
				return (fallback as { value: string }).value;
			}
		}
		return trimmed;
	}

	function parseStopsFromObj(
		obj: Record<string, unknown>,
		activeTheme?: string
	): Array<{ offset: number; color: string }> {
		const rawStops = Array.isArray(obj.stops) ? obj.stops : Array.isArray(obj.colors) ? obj.colors : [];
		const stops: Array<{ offset: number; color: string }> = [];
		rawStops.forEach((s, idx) => {
			const fallbackOffset = rawStops.length > 1 ? idx / (rawStops.length - 1) : 0;
			if (typeof s === 'string') {
				stops.push({ offset: fallbackOffset, color: resolveVarColor(s, activeTheme) });
			} else if (s && typeof s === 'object') {
				const so = s as Record<string, unknown>;
				const col = typeof so.color === 'string' ? so.color : typeof so.fill === 'string' ? so.fill : null;
				if (!col) return;
				const rawPos =
					typeof so.offset === 'number'
						? so.offset
						: typeof so.position === 'number'
							? so.position
							: fallbackOffset;
				const offset = rawPos > 1 ? Math.min(1, Math.max(0, rawPos / 100)) : Math.min(1, Math.max(0, rawPos));
				stops.push({ offset, color: resolveVarColor(col, activeTheme) });
			}
		});
		return stops;
	}

	function extractCustomFillsFromRaw(raw: unknown, activeTheme?: string): StudioCustomFill[] {
		if (!raw || typeof raw !== 'object') return [];
		if (Array.isArray(raw)) {
			return raw.flatMap((item) => extractCustomFillsFromRaw(item, activeTheme));
		}
		const obj = raw as Record<string, unknown>;
		const kind = typeof obj.type === 'string' ? obj.type.trim().toLowerCase() : '';
		if (kind === 'radial' || kind === 'radial-gradient') {
			const stops = parseStopsFromObj(obj, activeTheme);
			if (stops.length > 0) {
				const centerObj = obj.center && typeof obj.center === 'object' ? (obj.center as Record<string, unknown>) : null;
				const rawCx =
					typeof centerObj?.x === 'number'
						? centerObj.x
						: typeof obj.cx === 'number'
							? obj.cx
							: 0.5;
				const rawCy =
					typeof centerObj?.y === 'number'
						? centerObj.y
						: typeof obj.cy === 'number'
							? obj.cy
							: 0.5;
				const rawR =
					typeof obj.r === 'number'
						? obj.r
						: typeof obj.radius === 'number'
							? obj.radius
							: 0.5;
				const cx = rawCx > 1 ? Math.min(1, Math.max(0, rawCx / 100)) : Math.min(1, Math.max(0, rawCx));
				const cy = rawCy > 1 ? Math.min(1, Math.max(0, rawCy / 100)) : Math.min(1, Math.max(0, rawCy));
				const r = rawR > 2 ? Math.min(2, Math.max(0.05, rawR / 100)) : Math.min(2, Math.max(0.05, rawR));
				return [{ type: 'radial', cx, cy, r, stops }];
			}
		}
		if (kind === 'linear' || kind === 'gradient' || kind === 'linear-gradient' || Array.isArray(obj.stops)) {
			const stops = parseStopsFromObj(obj, activeTheme);
			if (stops.length > 0) {
				const angle =
					typeof obj.angle === 'number' && Number.isFinite(obj.angle)
						? obj.angle
						: typeof obj.rotation === 'number' && Number.isFinite(obj.rotation)
							? obj.rotation
							: 180;
				return [{ type: 'linear', angle, stops }];
			}
		}
		if (kind === 'image' || typeof obj.src === 'string' || typeof obj.url === 'string') {
			const src = typeof obj.src === 'string' ? obj.src : typeof obj.url === 'string' ? obj.url : '';
			if (src.trim()) return [{ type: 'image', src: src.trim() }];
		}
		return [];
	}

	function extractShadowsFromRaw(raw: unknown, activeTheme?: string): StudioCustomShadow[] {
		if (!raw || typeof raw !== 'object') return [];
		const list = Array.isArray(raw) ? raw : [raw];
		const shadows: StudioCustomShadow[] = [];
		for (const item of list) {
			if (!item || typeof item !== 'object') continue;
			const obj = item as Record<string, unknown>;
			if (obj.enabled === false) continue;
			const kind = typeof obj.type === 'string' ? obj.type.trim().toLowerCase() : '';
			if (kind !== 'shadow' && kind !== 'inner-shadow' && kind !== 'drop-shadow') continue;
			const inner =
				kind === 'inner-shadow' ||
				(typeof obj.shadowType === 'string' && obj.shadowType.trim().toLowerCase() === 'inner');
			const rawCol = typeof obj.color === 'string' ? obj.color : '#00000026';
			const color = resolveVarColor(rawCol, activeTheme);
			const off = obj.offset && typeof obj.offset === 'object' ? (obj.offset as Record<string, unknown>) : null;
			const dx = typeof off?.x === 'number' ? off.x : typeof obj.x === 'number' ? obj.x : 0;
			const dy = typeof off?.y === 'number' ? off.y : typeof obj.y === 'number' ? obj.y : 4;
			const blur = typeof obj.blur === 'number' ? obj.blur : typeof obj.radius === 'number' ? obj.radius : 12;
			const spread = typeof obj.spread === 'number' ? obj.spread : 0;
			shadows.push({ inner, color, blur, dx, dy, spread });
		}
		return shadows;
	}

	function sanitizeFill(raw: unknown): unknown {
		if (raw === null || raw === undefined) return undefined;
		if (typeof raw === 'string') return raw;
		if (Array.isArray(raw)) {
			const cleaned = raw.map(sanitizeFill).filter((item) => item !== undefined);
			return cleaned.length > 0 ? cleaned : undefined;
		}
		if (typeof raw === 'object') {
			const obj = raw as Record<string, unknown>;
			if (typeof obj.color === 'string') return obj;
			if (typeof obj.value === 'string') return { ...obj, color: obj.value };
			if (Array.isArray(obj.stops)) {
				const first = obj.stops[0] as unknown;
				if (typeof first === 'string') return first;
				if (first && typeof first === 'object' && typeof (first as { color?: unknown }).color === 'string') {
					return (first as { color: string }).color;
				}
			}
			if (Array.isArray(obj.colors)) {
				const first = obj.colors.find((stop) => stop && typeof stop === 'object' && typeof (stop as { color?: unknown }).color === 'string') as
					| { color: string }
					| undefined;
				if (first) return first.color;
			}
			const kind = typeof obj.type === 'string' ? obj.type.trim().toLowerCase() : '';
			if (kind === 'image' || typeof obj.src === 'string' || typeof obj.url === 'string') {
				return '#2A292729';
			}
			return undefined;
		}
		return undefined;
	}

	function sanitizeStroke(raw: unknown): Record<string, unknown> | undefined {
		if (raw === null || raw === undefined) return undefined;
		if (typeof raw === 'string') return { fill: raw, thickness: 1 };
		if (Array.isArray(raw)) {
			for (const entry of raw) {
				const cleaned = sanitizeStroke(entry);
				if (cleaned) return cleaned;
			}
			return undefined;
		}
		if (typeof raw !== 'object') return undefined;
		const stroke = { ...(raw as Record<string, unknown>) };
		if (stroke.fill && typeof stroke.fill === 'object' && typeof (stroke.fill as { color?: unknown }).color === 'string') {
			stroke.fill = (stroke.fill as { color: string }).color;
		} else if (stroke.fill === undefined && typeof stroke.color === 'string') {
			stroke.fill = stroke.color;
		}
		if (typeof stroke.fill !== 'string' || !stroke.fill) return undefined;
		if (stroke.thickness === null || stroke.thickness === undefined) {
			const alt = stroke.width ?? stroke.strokeWidth;
			stroke.thickness = typeof alt === 'number' && Number.isFinite(alt) ? alt : 1;
		} else if (typeof stroke.thickness === 'string') {
			const parsed = Number(stroke.thickness);
			stroke.thickness = Number.isFinite(parsed) ? parsed : 1;
		} else if (typeof stroke.thickness === 'object') {
			const entries = Object.entries(stroke.thickness as Record<string, unknown>).filter(([, v]) => typeof v === 'number' && Number.isFinite(v));
			stroke.thickness = entries.length > 0 ? Object.fromEntries(entries) : 1;
		} else if (typeof stroke.thickness !== 'number') {
			stroke.thickness = 1;
		}
		return stroke;
	}

	function sanitizeSize(raw: unknown): number | string | undefined {
		if (typeof raw === 'number' && Number.isFinite(raw)) return raw;
		if (typeof raw === 'string' && raw.length > 0) return raw;
		return undefined;
	}

	function sanitizeCornerRadius(raw: unknown): number | string | Array<number | string> | undefined {
		if (raw === null || raw === undefined) return undefined;
		if (typeof raw === 'number' && Number.isFinite(raw)) return raw;
		if (typeof raw === 'string' && raw.length > 0) return raw;
		if (Array.isArray(raw)) {
			return raw.map((item) => sanitizeSize(item) ?? 0);
		}
		if (typeof raw === 'object') {
			const obj = raw as Record<string, unknown>;
			return [
				sanitizeSize(obj.topLeft ?? obj.tl) ?? 0,
				sanitizeSize(obj.topRight ?? obj.tr) ?? 0,
				sanitizeSize(obj.bottomRight ?? obj.br) ?? 0,
				sanitizeSize(obj.bottomLeft ?? obj.bl) ?? 0
			];
		}
		return undefined;
	}

	function sanitizePadding(raw: unknown): number | string | Array<number | string> | undefined {
		if (raw === null || raw === undefined) return undefined;
		if (typeof raw === 'number' && Number.isFinite(raw)) return raw;
		if (typeof raw === 'string' && raw.length > 0) return raw;
		if (Array.isArray(raw)) {
			const list = raw.map((item) => sanitizeSize(item) ?? 0);
			return list.length > 0 ? list : undefined;
		}
		if (typeof raw === 'object') {
			const obj = raw as Record<string, unknown>;
			return [
				sanitizeSize(obj.top) ?? 0,
				sanitizeSize(obj.right) ?? 0,
				sanitizeSize(obj.bottom) ?? 0,
				sanitizeSize(obj.left) ?? 0
			];
		}
		return undefined;
	}

	function sanitizeEffect(raw: unknown): unknown {
		if (raw === null || raw === undefined) return undefined;
		if (Array.isArray(raw)) {
			const list = raw.filter((item) => item !== null && typeof item === 'object');
			return list.length > 0 ? list : undefined;
		}
		if (typeof raw === 'object') return raw;
		return undefined;
	}

	function normalizeNode(
		node: Record<string, unknown>,
		depth: number,
		isTopLevel: boolean,
		inheritedTheme = defaultTheme
	): void {
		if (!node || typeof node !== 'object') return;

		// 1. Normalize node types
		const rawType = typeof node.type === 'string' ? node.type.toLowerCase().trim() : '';
		if (rawType === 'component') {
			node.type = 'frame';
			node.reusable = true;
		} else if (node.isComponent === true) {
			node.reusable = true;
		} else if (rawType === 'instance') {
			node.type = 'ref';
		} else if (
			rawType === 'label' ||
			rawType === 'heading' ||
			rawType === 'paragraph' ||
			rawType === 'title' ||
			rawType === 'caption'
		) {
			node.type = 'text';
		} else if (
			rawType === 'card' ||
			rawType === 'button' ||
			rawType === 'section' ||
			rawType === 'box' ||
			rawType === 'container' ||
			rawType === 'navbar' ||
			rawType === 'header' ||
			rawType === 'footer' ||
			rawType === 'nav'
		) {
			node.type = 'frame';
		} else if (!rawType) {
			if (node.ref || node.componentId) {
				node.type = 'ref';
			} else if (node.content !== undefined || node.text !== undefined || node.fontSize !== undefined) {
				node.type = 'text';
			} else {
				node.type = 'frame';
			}
		}

		// Normalize theme first so gradient fills, icons, shadows, and frameThemes see this node's theme.
		if (node.theme !== undefined) {
			if (typeof node.theme === 'string' && node.theme.length > 0) {
				node.theme = { theme: node.theme };
			} else if (!node.theme || typeof node.theme !== 'object' || Array.isArray(node.theme) || Object.keys(node.theme as Record<string, unknown>).length === 0) {
				delete node.theme;
			}
		}
		const ownTheme = extractThemeName(node.theme);
		const nodeTheme = ownTheme ?? inheritedTheme;
		if (frameThemes && typeof node.id === 'string' && node.id && (isTopLevel || ownTheme)) {
			frameThemes.set(node.id, nodeTheme);
		}
		const effectiveTheme = themeOverride ?? nodeTheme;

		// 1b. Resolve Lucide `icon` / `icon_font` nodes into customIcons (falls back to text only if unmatched)
		let matchedIcon = false;
		if (rawType === 'icon' || rawType === 'icon_font') {
			const iconCandidates = [node.icon, node.iconName, node.iconFontName, node.content, node.name];
			let resolvedPath: string | null = null;
			for (const c of iconCandidates) {
				if (typeof c === 'string' && c.trim()) {
					const found = lucideIconPath(c);
					if (found) {
						resolvedPath = found;
						break;
					}
				}
			}
			if (resolvedPath) {
				matchedIcon = true;
				const strokeObj =
					node.stroke && typeof node.stroke === 'object' && !Array.isArray(node.stroke)
						? (node.stroke as Record<string, unknown>)
						: null;
				const fillObj =
					node.fill && typeof node.fill === 'object' && !Array.isArray(node.fill)
						? (node.fill as Record<string, unknown>)
						: null;
				const rawCol =
					(typeof strokeObj?.fill === 'string' && strokeObj.fill) ||
					(typeof strokeObj?.color === 'string' && strokeObj.color) ||
					(typeof node.fill === 'string' && node.fill) ||
					(typeof fillObj?.color === 'string' && fillObj.color) ||
					(typeof node.color === 'string' && node.color) ||
					null;
				let iconColor = rawCol ? resolveVarColor(rawCol, effectiveTheme) : '';
				if (!iconColor || iconColor.startsWith('$')) {
					const fg = resolveVarColor('$color-foreground', effectiveTheme);
					const tx = resolveVarColor('$color-text', effectiveTheme);
					iconColor =
						!fg.startsWith('$')
							? fg
							: !tx.startsWith('$')
								? tx
								: effectiveTheme.toLowerCase() === 'dark'
									? '#F4F4F5'
									: '#18181B';
				}
				const strokeWidth =
					typeof node.strokeWidth === 'number' && Number.isFinite(node.strokeWidth)
						? node.strokeWidth
						: typeof strokeObj?.thickness === 'number' && Number.isFinite(strokeObj.thickness)
							? strokeObj.thickness
							: 1.75;
				if (customIcons && typeof node.id === 'string' && node.id) {
					customIcons.set(node.id, { d: resolvedPath, color: iconColor, strokeWidth });
				}
				node.type = 'rectangle';
				if (node.width === undefined || node.width === null) node.width = 20;
				if (node.height === undefined || node.height === null) node.height = 20;
				delete node.fill;
				delete node.stroke;
				delete node.content;
			} else if (rawType === 'icon') {
				node.type = 'text';
			}
		}

		// 2. Normalize text content and text metadata
		if (!matchedIcon && (node.type === 'text' || node.type === 'icon_font')) {
			const textCandidate =
				node.content ??
				node.text ??
				node.label ??
				node.value ??
				(typeof node.name === 'string' &&
				!/^node-|^text-?|^frame-?|^rect-?|^group-?/i.test(node.name)
					? node.name
					: '');
			node.content = String(textCandidate ?? '');
			if (node.fontSize === undefined || node.fontSize === null) node.fontSize = 14;
			if (node.fontFamily === undefined || node.fontFamily === null) node.fontFamily = 'Inter';
			if (typeof node.fontWeight === 'string' && /^\d+$/.test(node.fontWeight)) node.fontWeight = Number(node.fontWeight);
			if (typeof node.textAlignVertical === 'string') {
				const v = node.textAlignVertical.trim().toLowerCase();
				if (v === 'middle') node.textAlignVertical = 'center';
				else if (v === 'start') node.textAlignVertical = 'top';
				else if (v === 'end') node.textAlignVertical = 'bottom';
				else node.textAlignVertical = v;
			}
			if (customTextMeta && typeof node.id === 'string' && node.id) {
				const ovRaw = typeof node.textOverflow === 'string' ? node.textOverflow.trim().toLowerCase() : '';
				const textOverflow = ovRaw === 'ellipsis' || ovRaw === 'clip' ? ovRaw : undefined;
				const maxLines =
					typeof node.maxLines === 'number' && Number.isFinite(node.maxLines) && node.maxLines >= 1
						? Math.floor(node.maxLines)
						: undefined;
				const tabularNums =
					node.tabularNums === true ||
					(typeof node.fontVariantNumeric === 'string' &&
						node.fontVariantNumeric.trim().toLowerCase() === 'tabular-nums');
				if (textOverflow || maxLines !== undefined || tabularNums) {
					customTextMeta.set(node.id, { textOverflow, maxLines, tabularNums });
				}
			}
		}

		// 3. Normalize background / fill property aliases and sanitize paint/layout fields
		if (!matchedIcon && node.fill === undefined) {
			const altFill =
				node.background ??
				node.backgroundColor ??
				node.bg ??
				(node.type === 'text' ? node.color : undefined);
			if (altFill !== undefined) {
				node.fill = altFill;
			}
		}
		if (!matchedIcon && node.fill !== undefined) {
			if (customFills && typeof node.id === 'string' && node.id) {
				const extracted = extractCustomFillsFromRaw(node.fill, effectiveTheme);
				if (extracted.length > 0) {
					customFills.set(node.id, extracted);
				}
			}
			const cleanFill = sanitizeFill(node.fill);
			if (cleanFill === undefined) delete node.fill;
			else node.fill = cleanFill;
		}
		if (!matchedIcon && node.stroke !== undefined) {
			const cleanStroke = sanitizeStroke(node.stroke);
			if (cleanStroke === undefined) delete node.stroke;
			else node.stroke = cleanStroke;
		}
		if (node.effect !== undefined) {
			if (customShadows && typeof node.id === 'string' && node.id) {
				const extracted = extractShadowsFromRaw(node.effect, effectiveTheme);
				if (extracted.length > 0) {
					customShadows.set(node.id, extracted);
				}
			}
			const cleanEffect = sanitizeEffect(node.effect);
			if (cleanEffect === undefined) delete node.effect;
			else node.effect = cleanEffect;
		}
		if (node.width !== undefined) {
			const cleanW = sanitizeSize(node.width);
			if (cleanW === undefined) delete node.width;
			else node.width = cleanW;
		}
		if (node.height !== undefined) {
			const cleanH = sanitizeSize(node.height);
			if (cleanH === undefined) delete node.height;
			else node.height = cleanH;
		}
		if (node.gap !== undefined) {
			const cleanGap = sanitizeSize(node.gap);
			if (cleanGap === undefined) delete node.gap;
			else node.gap = cleanGap;
		}
		if (node.cornerRadius !== undefined) {
			const cleanRadius = sanitizeCornerRadius(node.cornerRadius);
			if (cleanRadius === undefined) delete node.cornerRadius;
			else node.cornerRadius = cleanRadius;
		}
		if (node.padding !== undefined) {
			const cleanPadding = sanitizePadding(node.padding);
			if (cleanPadding === undefined) delete node.padding;
			else node.padding = cleanPadding;
		}

		// 4. A top-level artboard without a fill gets the page background, so the screen reads as
		// a page on the canvas. Nested frames are drawn exactly as Sora designed them: one without
		// a fill or stroke stays transparent (no card or button styling guessed from its name or
		// corner radius).
		if (isTopLevel && (node.type === 'frame' || node.type === 'COMPONENT')) {
			if (!node.fill) {
				node.fill = '$color-bg';
			}
		}

		// 5. Component references and descendant overrides
		if (node.type === 'ref') {
			if (node.componentId && !node.ref) {
				node.ref = node.componentId;
			}
			if (node.descendants !== undefined) {
				if (!node.descendants || typeof node.descendants !== 'object' || Array.isArray(node.descendants)) {
					delete node.descendants;
				} else {
					const cleanDescendants: Record<string, Record<string, unknown>> = {};
					for (const [key, override] of Object.entries(node.descendants as Record<string, unknown>)) {
						if (!override || typeof override !== 'object' || Array.isArray(override)) continue;
						const copy = { ...(override as Record<string, unknown>) };
						if (copy.fill !== undefined) {
							const cleanFill = sanitizeFill(copy.fill);
							if (cleanFill === undefined) delete copy.fill;
							else copy.fill = cleanFill;
						}
						if (copy.width !== undefined) {
							const cleanW = sanitizeSize(copy.width);
							if (cleanW === undefined) delete copy.width;
							else copy.width = cleanW;
						}
						if (copy.height !== undefined) {
							const cleanH = sanitizeSize(copy.height);
							if (cleanH === undefined) delete copy.height;
							else copy.height = cleanH;
						}
						if (Array.isArray(copy.children)) {
							copy.children = copy.children.filter((c): c is Record<string, unknown> => c !== null && typeof c === 'object');
							for (const child of copy.children as Array<Record<string, unknown>>) {
								normalizeNode(child, depth + 1, false, nodeTheme);
							}
						}
						cleanDescendants[key] = copy;
					}
					if (Object.keys(cleanDescendants).length > 0) node.descendants = cleanDescendants;
					else delete node.descendants;
				}
			}
		}

		if (typeof node.justifyContent === 'string') {
			node.justifyContent = node.justifyContent.replaceAll('_', '-');
		}

		// 6. Recurse into children
		if (Array.isArray(node.children)) {
			const validChildren = (node.children as unknown[]).filter(
				(child): child is Record<string, unknown> => child !== null && typeof child === 'object'
			);
			node.children = validChildren;
			for (const child of validChildren) {
				normalizeNode(child, depth + 1, false, nodeTheme);
			}
		}
	}

	if (Array.isArray(doc.children)) {
		const validTop = (doc.children as unknown[]).filter(
			(child): child is Record<string, unknown> => child !== null && typeof child === 'object'
		);
		doc.children = validTop;
		let carryTheme = defaultTheme;
		for (const node of validTop) {
			const explicit = extractThemeName(node.theme);
			if (explicit) carryTheme = explicit;
			normalizeNode(node, 0, true, carryTheme);
			giveWrappingTextAWidth(node);
		}
		const topFrames = validTop.filter((c) => c.type === 'frame' || c.type === 'COMPONENT');
		// Auto-arrange top-level frames if all stacked at 0
		const allAtZero = topFrames.length > 1 && topFrames.every((f) => !f.x || f.x === 0);
		if (allAtZero) {
			let cursorX = 0;
			const frameGap = 64;
			const defaultWidth = CANVAS_ARTBOARD_WIDTHS[device];
			for (const frame of topFrames) {
				frame.x = cursorX;
				frame.y = (frame.y as number) ?? 0;
				const w =
					typeof frame.width === 'number' && frame.width > 0 ? frame.width : defaultWidth;
				cursorX += w + frameGap;
			}
		}
	}
}

/**
 * Builds and lays out a complete OpenPencil `SceneGraph` + headless `Editor` + linter pass
 * from either a raw `.pen` JSON file or the current Design Studio state.
 */
export function buildStudioSceneModel(options: {
	directions: StudioDirection[];
	preview: StudioPreview | null;
	activeDirection: StudioDirection | null;
	device?: Device;
	rawPenJson?: string | null;
	themeOverride?: string | null;
	textContext?: CanvasRenderingContext2D | null;
}): StudioSceneModel {
	// A .pen version is drawn only from its own file. Until that file is here, or when it can't be
	// read, the canvas holds nothing of the version rather than boxes standing in for its parts.
	const penVersion = isPenPreview(options.preview);
	const built = buildStudioPenDocument(penVersion ? { ...options, preview: null, directions: [] } : options);
	const raw = options.rawPenJson?.trim() || null;
	let graph: SceneGraph | null = null;
	let penDocument: PenDocument = built.doc;
	let normalizedPenJson = JSON.stringify(built.doc);
	let penUnreadable = false;
	const customFills = new Map<string, StudioCustomFill[]>();
	const customIcons = new Map<string, StudioCustomIcon>();
	const customShadows = new Map<string, StudioCustomShadow[]>();
	const customTextMeta = new Map<string, StudioTextMeta>();
	const frameThemes = new Map<string, string>();
	const themeOverride = options.themeOverride ?? null;

	if (raw) {
		try {
			const parsed = JSON.parse(raw) as Record<string, unknown>;
			normalizeRawPenDocument(
				parsed,
				built.doc.variables,
				options.activeDirection,
				options.device ?? 'desktop',
				customFills,
				frameThemes,
				themeOverride,
				customIcons,
				customShadows,
				customTextMeta
			);
			const json = JSON.stringify(parsed);
			graph = parsePenFile(json);
			normalizedPenJson = json;
			penDocument = parsed as unknown as PenDocument;
		} catch (err) {
			console.error('[openPencilCanvas] Failed to parse .pen document:', err);
			penUnreadable = true;
		}
	}
	graph ??= parsePenFile(normalizedPenJson);
	const fromRaw = raw !== null && !penUnreadable;

	const firstCollection = graph.variableCollections.values().next().value;
	const docThemesObj = (penDocument as { themes?: Record<string, string[]> }).themes;
	const docThemeValues = docThemesObj ? Object.values(docThemesObj)[0] : undefined;
	const themes: string[] =
		Array.isArray(docThemeValues) && docThemeValues.length > 0
			? docThemeValues
			: firstCollection && firstCollection.modes.length > 1
				? firstCollection.modes.map((m) => m.name)
				: [];
	const defaultTheme = themes[0] || firstCollection?.modes[0]?.name || 'light';

	const pages = graph.getPages(false);
	const pageId = pages[0]?.id ?? graph.rootId;
	syncGraphThemeBindings(graph, pageId, frameThemes, themeOverride, defaultTheme);
	layOutWithDrawnText(graph, pageId, options.textContext ?? browserTextContext(), customTextMeta, (node) => {
		let theme: string | undefined;
		for (let at: SceneNode | undefined = node; at && !theme; at = at.parentId ? graph.getNode(at.parentId) : undefined) {
			theme = frameThemes.get(at.id);
		}
		return modeIdForThemeName(graph, themeOverride ?? theme ?? defaultTheme);
	});

	const editor = createEditor({ graph });
	const nodeTargets = new Map(built.nodeTargets);
	const elementNodeIds = new Map(built.elementNodeIds);
	const pageNodeIds = new Map(built.pageNodeIds);

	// If loaded from rawPenJson, also index every top-level frame and child node in the parsed SceneGraph
	if (fromRaw) {
		const topFrames = graph.getChildren(pageId);
		topFrames.forEach((frame, idx) => {
			const pagePath = pageOfFrame(options.preview, frame, idx)?.path ?? frame.id;
			pageNodeIds.set(pagePath, frame.id);
			if (!nodeTargets.has(frame.id)) {
				nodeTargets.set(frame.id, {
					nodeId: frame.id,
					elementId: null,
					pagePath,
					label: frame.name || pagePath,
					kind: 'page'
				});
			}
			for (const entry of graph.flattenTree(frame.id)) {
				if (entry.node.id === frame.id) continue;
				const elMatch = options.preview?.elements.find((e) => e.id === entry.node.id);
				const kind: StudioElementKind =
					elMatch?.kind ??
					(entry.node.type === 'COMPONENT' || entry.node.type === 'INSTANCE'
						? 'component'
						: entry.depth <= 1
							? 'section'
							: 'element');
				elementNodeIds.set(`${pagePath}::${entry.node.id}`, entry.node.id);
				if (!elementNodeIds.has(entry.node.id)) {
					elementNodeIds.set(entry.node.id, entry.node.id);
				}
				nodeTargets.set(entry.node.id, {
					nodeId: entry.node.id,
					elementId: entry.node.id,
					pagePath,
					label: elMatch?.label ?? (entry.node.name || entry.node.id),
					kind
				});
			}
		});
	}

	const topFrames = graph.getChildren(pageId);
	const frames: StudioCanvasFrame[] = topFrames.map((node, index) => {
		const bounds = graph.getAbsoluteBounds(node.id);
		const meta = built.frameMeta.find((m) => m.nodeId === node.id);
		const fallbackPage = pageOfFrame(options.preview, node, index);
		return {
			id: meta?.id ?? node.id,
			nodeId: node.id,
			kind: meta?.kind ?? 'page',
			title: meta?.title ?? (node.name || fallbackPage?.title || `Frame ${index + 1}`),
			subtitle: meta?.subtitle ?? fallbackPage?.path ?? `${Math.round(bounds.width)}×${Math.round(bounds.height)}`,
			pagePath: meta?.pagePath ?? fallbackPage?.path ?? null,
			directionId: meta?.directionId ?? options.preview?.direction_id ?? null,
			x: bounds.x,
			y: bounds.y,
			width: bounds.width,
			height: bounds.height
		};
	});

	const inspectModeId = modeIdForThemeName(graph, themeOverride ?? defaultTheme);
	const variables: StudioTokenVariable[] = [];
	for (const variable of graph.variables.values()) {
		const val = resolveVariableForMode(graph, variable.id, inspectModeId);
		if (variable.type === 'COLOR') {
			variables.push({
				id: variable.id,
				name: variable.name,
				type: 'COLOR',
				cssValue: isColorVariableValue(val) ? colorToCSS(val) : '#000000'
			});
		} else {
			variables.push({
				id: variable.id,
				name: variable.name,
				type: variable.type,
				cssValue: String(val ?? '')
			});
		}
	}

	let lintIssues: StudioLintIssue[] = [];
	try {
		const linter = createLinter({ preset: 'recommended' });
		const lintResult = linter.lintGraph(graph);
		lintIssues = lintResult.messages.slice(0, 25).map((m) => ({
			ruleId: m.ruleId,
			severity: m.severity,
			message: m.message,
			nodeId: m.nodeId
		}));
	} catch {
		lintIssues = [];
	}

	const SYSTEM_FONTS = new Set([
		'sans-serif',
		'serif',
		'monospace',
		'system-ui',
		'-apple-system',
		'arial',
		'helvetica',
		'georgia',
		'times new roman',
		'courier new',
		'ui-sans-serif',
		'ui-serif',
		'ui-monospace'
	]);
	const fontSet = new Set<string>();
	const faceSet = new Set<string>();
	for (const topFrame of topFrames) {
		const frameModeId = modeIdForThemeName(graph, themeOverride ?? frameThemes.get(topFrame.id) ?? defaultTheme);
		for (const entry of graph.flattenTree(topFrame.id)) {
			if (entry.node.type !== 'TEXT') continue;
			const boundFontId = entry.node.boundVariables['fontFamily'];
			const resolvedFont = boundFontId ? resolveVariableForMode(graph, boundFontId, frameModeId) : undefined;
			const rawFamily =
				(typeof resolvedFont === 'string' && resolvedFont.trim()) || entry.node.fontFamily?.trim();
			if (!rawFamily || rawFamily.startsWith('$')) continue;
			const primary = rawFamily.split(',')[0]?.trim().replace(/^["']|["']$/g, '');
			if (primary && !SYSTEM_FONTS.has(primary.toLowerCase())) {
				fontSet.add(primary);
				faceSet.add(`${entry.node.fontWeight || 400} 16px ${formatCanvasFontFamily(primary).split(', ')[0]}`);
			}
		}
	}
	for (const v of variables) {
		if (v.type === 'STRING' && /font/i.test(v.name)) {
			const primary = v.cssValue.split(',')[0]?.trim().replace(/^["']|["']$/g, '');
			if (primary && !SYSTEM_FONTS.has(primary.toLowerCase())) {
				fontSet.add(primary);
			}
		}
	}
	const fontFamilies = [...fontSet];

	return {
		penDocument,
		penJson: normalizedPenJson,
		graph,
		editor,
		pageId,
		frames,
		nodeTargets,
		elementNodeIds,
		pageNodeIds,
		variables,
		lintIssues,
		customFills,
		customIcons,
		customShadows,
		customTextMeta,
		fontFamilies,
		fontFaces: [...faceSet],
		themes,
		frameThemes,
		themeOverride,
		penUnreadable
	};
}

/**
 * Hit-tests a point `(canvasX, canvasY)` in OpenPencil world coordinates and returns
 * the semantic target (`section`, `component`, `element`, `page`, or `direction-cta`),
 * its absolute bounding box, and the normalized pin `(0..1)`.
 */
export function hitTestStudioScene(
	model: StudioSceneModel,
	canvasX: number,
	canvasY: number
): StudioHitResult | null {
	const rawHit =
		model.graph.hitTestDeep(canvasX, canvasY, model.pageId, 2) ??
		model.editor.hitTestAtPoint(canvasX, canvasY, true);
	if (!rawHit) return null;

	const matchedNode = model.graph.closest(rawHit.id, (n) => model.nodeTargets.has(n.id));
	if (!matchedNode) return null;

	const target = model.nodeTargets.get(matchedNode.id);
	if (!target) return null;

	const bounds = model.graph.getAbsoluteBounds(matchedNode.id);
	const relX = bounds.width > 0 ? (canvasX - bounds.x) / bounds.width : 0.5;
	const relY = bounds.height > 0 ? (canvasY - bounds.y) / bounds.height : 0.5;
	const pin: StudioPin = {
		x: Math.round(Math.min(1, Math.max(0, relX)) * 1000) / 1000,
		y: Math.round(Math.min(1, Math.max(0, relY)) * 1000) / 1000
	};

	return {
		target,
		bounds,
		pin
	};
}

/**
 * Looks up the OpenPencil scene-graph bounding box for an element (`elementId`) on `pagePath`,
 * or for the page frame itself when `elementId` is null.
 */
export function getStudioTargetBounds(
	model: StudioSceneModel,
	pagePath: string | null,
	elementId: string | null
): { x: number; y: number; width: number; height: number; nodeId: string } | null {
	if (elementId) {
		const scopedId = pagePath ? model.elementNodeIds.get(`${pagePath}::${elementId}`) : undefined;
		const nodeId = scopedId ?? model.elementNodeIds.get(elementId);
		if (nodeId && model.graph.getNode(nodeId)) {
			const b = model.graph.getAbsoluteBounds(nodeId);
			return { ...b, nodeId };
		}
	}
	if (pagePath) {
		const pageNodeId = model.pageNodeIds.get(pagePath);
		if (pageNodeId && model.graph.getNode(pageNodeId)) {
			const b = model.graph.getAbsoluteBounds(pageNodeId);
			return { ...b, nodeId: pageNodeId };
		}
	}
	const firstFrame = model.frames[0];
	if (firstFrame) {
		return {
			x: firstFrame.x,
			y: firstFrame.y,
			width: firstFrame.width,
			height: firstFrame.height,
			nodeId: firstFrame.nodeId
		};
	}
	return null;
}

/**
 * Exports a specific frame or the entire current OpenPencil page to vector SVG using `@open-pencil/core`.
 */
export function exportStudioSceneToSVG(model: StudioSceneModel, nodeIds?: string[]): string | null {
	const ids = nodeIds && nodeIds.length > 0 ? nodeIds : model.frames.map((f) => f.nodeId);
	if (ids.length === 0) return null;
	return renderNodesToSVG(model.graph, model.pageId, ids, { xmlDeclaration: false });
}

type IndependentStrokeWeights = { top: number; right: number; bottom: number; left: number };

interface ResolvedStroke {
	css: string;
	weight: number;
	align: 'INSIDE' | 'CENTER' | 'OUTSIDE';
	independent: IndependentStrokeWeights | null;
}

function isColorVariableValue(val: VariableValue | undefined): val is Color {
	return typeof val === 'object' && val !== null && 'r' in val && 'g' in val && 'b' in val;
}

function modeIdForThemeName(graph: SceneGraph, themeName: string | null | undefined): string | null {
	const collection = graph.variableCollections.values().next().value;
	if (!collection || collection.modes.length === 0) return null;
	if (themeName) {
		const target = themeName.trim().toLowerCase();
		const match = collection.modes.find((m) => m.name.trim().toLowerCase() === target);
		if (match) return match.modeId;
	}
	return collection.defaultModeId ?? collection.modes[0]?.modeId ?? null;
}

function resolveVariableForMode(
	graph: SceneGraph,
	varId: string,
	modeId: string | null
): VariableValue | undefined {
	const variable = graph.variables.get(varId);
	if (!variable) return undefined;
	if (modeId && modeId in variable.valuesByMode) {
		return variable.valuesByMode[modeId];
	}
	const collection = graph.variableCollections.get(variable.collectionId);
	if (collection && collection.defaultModeId in variable.valuesByMode) {
		return variable.valuesByMode[collection.defaultModeId];
	}
	return Object.values(variable.valuesByMode)[0];
}

function syncGraphThemeBindings(
	graph: SceneGraph,
	pageId: string,
	frameThemes: Map<string, string>,
	themeOverride: string | null,
	defaultTheme: string
): void {
	function walk(nodeId: string, inheritedTheme: string): void {
		const node = graph.getNode(nodeId);
		if (!node) return;
		const nodeTheme = frameThemes.get(node.id) ?? inheritedTheme;
		const activeTheme = themeOverride ?? nodeTheme;
		const modeId = modeIdForThemeName(graph, activeTheme);

		for (const [key, varId] of Object.entries(node.boundVariables)) {
			const val = resolveVariableForMode(graph, varId, modeId);
			if (val === undefined) continue;
			if ((key.startsWith('fills[') || key === 'fill') && isColorVariableValue(val)) {
				const idx = key === 'fill' ? 0 : Number.parseInt(key.match(/\d+/)?.[0] ?? '0', 10);
				if (node.fills[idx]) {
					node.fills[idx] = { ...node.fills[idx], color: val, opacity: val.a };
				}
			} else if ((key.startsWith('strokes[') || key === 'stroke') && isColorVariableValue(val)) {
				const idx = key === 'stroke' ? 0 : Number.parseInt(key.match(/\d+/)?.[0] ?? '0', 10);
				if (node.strokes[idx]) {
					node.strokes[idx] = { ...node.strokes[idx], color: val, opacity: val.a };
				}
			} else if (key === 'fontFamily' && typeof val === 'string' && val.trim()) {
				node.fontFamily = val.trim();
			}
		}

		for (const childId of node.childIds) {
			walk(childId, nodeTheme);
		}
	}

	for (const topNode of graph.getChildren(pageId)) {
		walk(topNode.id, defaultTheme);
	}

	const collection = graph.variableCollections.values().next().value;
	if (collection) {
		const resetModeId = modeIdForThemeName(graph, themeOverride ?? defaultTheme);
		if (resetModeId) {
			graph.activeMode.set(collection.id, resetModeId);
		}
	}
}

function resolveNodeFontFamily(graph: SceneGraph, node: SceneNode, modeId: string | null): string | undefined {
	const boundVarId = node.boundVariables['fontFamily'];
	if (boundVarId) {
		const resolved = resolveVariableForMode(graph, boundVarId, modeId);
		if (typeof resolved === 'string' && resolved.trim()) {
			return resolved.trim();
		}
	}
	return node.fontFamily;
}

function formatCanvasFontFamily(raw: string | undefined): string {
	const GENERICS = new Set(['sans-serif', 'serif', 'monospace', 'system-ui', 'ui-sans-serif', 'ui-serif', 'ui-monospace']);
	const parts = (raw?.trim() || 'Inter')
		.split(',')
		.map((part) => part.trim().replace(/^["']|["']$/g, ''))
		.filter(Boolean)
		.map((part) => (GENERICS.has(part.toLowerCase()) ? part : /\s/.test(part) ? `"${part}"` : part));
	if (!parts.some((p) => GENERICS.has(p.toLowerCase()))) {
		parts.push('sans-serif');
	}
	return parts.join(', ');
}

function canvasNodeText(node: SceneNode): string {
	const authored = node as unknown as { content?: string; label?: string; value?: string };
	const name = node.name && !/^text-?|^node-?/i.test(node.name) ? node.name : '';
	return node.text || authored.content || authored.label || authored.value || name || '';
}

function setCanvasTextStyle(
	ctx: CanvasRenderingContext2D,
	graph: SceneGraph,
	node: SceneNode,
	modeId: string | null,
	meta: StudioTextMeta | undefined
): void {
	ctx.font = `${node.fontWeight || 400} ${node.fontSize || 14}px ${formatCanvasFontFamily(resolveNodeFontFamily(graph, node, modeId))}`;
	if (meta?.tabularNums && 'fontVariantNumeric' in ctx) {
		(ctx as CanvasRenderingContext2D & { fontVariantNumeric?: string }).fontVariantNumeric = 'tabular-nums';
	}
	if (node.letterSpacing && Math.abs(node.letterSpacing) > 0.01 && 'letterSpacing' in ctx) {
		(ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = `${node.letterSpacing}px`;
	}
}

function canvasLineHeight(node: SceneNode): number {
	const size = node.fontSize || 14;
	const raw = node.lineHeight;
	if (!raw) return Math.round(size * 1.38);
	return raw < 5 ? Math.round(size * raw) : raw;
}

function wrapCanvasText(ctx: CanvasRenderingContext2D, text: string, maxWidth: number): string[] {
	const lines: string[] = [];
	for (const paragraph of text.split('\n')) {
		let line = '';
		for (const word of paragraph.split(/\s+/)) {
			const longer = line ? `${line} ${word}` : word;
			if (line && ctx.measureText(longer).width > maxWidth) {
				lines.push(line);
				line = word;
			} else {
				line = longer;
			}
		}
		if (line || paragraph === '') lines.push(line);
	}
	return lines;
}

function canvasTextMeasurer(
	ctx: CanvasRenderingContext2D,
	graph: SceneGraph,
	modeOf: (node: SceneNode) => string | null,
	textMeta: Map<string, StudioTextMeta>
): TextMeasurer {
	return (node, maxWidth) => {
		const text = canvasNodeText(node);
		if (!text) return null;
		const meta = textMeta.get(node.id);
		ctx.save();
		setCanvasTextStyle(ctx, graph, node, modeOf(node), meta);
		const lines = wrapCanvasText(ctx, text, maxWidth && maxWidth > 0 ? maxWidth : Infinity);
		const width = Math.ceil(Math.max(0, ...lines.map((line) => ctx.measureText(line).width)));
		ctx.restore();
		const wraps = node.textAutoResize === 'HEIGHT';
		const mostLines = meta?.textOverflow === 'ellipsis' ? (meta.maxLines ?? (wraps ? Infinity : 1)) : Infinity;
		return { width, height: Math.ceil(Math.min(lines.length, mostLines) * canvasLineHeight(node)) };
	};
}

function layOutWithDrawnText(
	graph: SceneGraph,
	pageId: string,
	ctx: CanvasRenderingContext2D | null,
	textMeta: Map<string, StudioTextMeta>,
	modeOf: (node: SceneNode) => string | null
): void {
	setTextMeasurer(ctx ? canvasTextMeasurer(ctx, graph, modeOf, textMeta) : null);
	try {
		computeAllLayouts(graph, pageId);
	} finally {
		setTextMeasurer(null);
	}
}

let sharedTextContext: CanvasRenderingContext2D | null | undefined;

function browserTextContext(): CanvasRenderingContext2D | null {
	if (typeof document === 'undefined') return null;
	sharedTextContext ??= document.createElement('canvas').getContext('2d');
	return sharedTextContext;
}

function resolvePaintAlpha(color: Color, paintOpacity: number | undefined, bound: boolean): number {
	if (bound) return color.a;
	// @open-pencil/pen stores alpha in both color.a and fill.opacity; avoid squaring alpha.
	return color.a < 0.999 ? color.a : (paintOpacity ?? 1);
}

function resolveNodeFillsCss(graph: SceneGraph, node: SceneNode, modeId: string | null): string[] {
	const out: string[] = [];
	for (let i = 0; i < node.fills.length; i++) {
		const fill = node.fills[i];
		if (!fill || fill.visible === false || fill.type !== 'SOLID') continue;
		const boundVarId =
			node.boundVariables[`fills[${i}]`] ??
			node.boundVariables[`fills[${i}].color`] ??
			node.boundVariables['fill'];
		let color: Color = fill.color;
		let bound = false;
		if (boundVarId) {
			const resolved = resolveVariableForMode(graph, boundVarId, modeId);
			if (isColorVariableValue(resolved)) {
				color = resolved;
				bound = true;
			}
		}
		out.push(colorToCSS({ ...color, a: resolvePaintAlpha(color, fill.opacity, bound) }));
	}
	return out;
}

function resolveNodeStrokeCss(
	graph: SceneGraph,
	node: SceneNode,
	modeId: string | null
): ResolvedStroke | null {
	for (let i = 0; i < node.strokes.length; i++) {
		const stroke = node.strokes[i];
		if (!stroke || stroke.visible === false) continue;
		const boundVarId =
			node.boundVariables[`strokes[${i}]`] ??
			node.boundVariables[`strokes[${i}].color`] ??
			node.boundVariables['stroke'];
		let color: Color = stroke.color;
		let bound = false;
		if (boundVarId) {
			const resolved = resolveVariableForMode(graph, boundVarId, modeId);
			if (isColorVariableValue(resolved)) {
				color = resolved;
				bound = true;
			}
		}
		let independent: IndependentStrokeWeights | null = null;
		if (node.independentStrokeWeights) {
			const weights: IndependentStrokeWeights = {
				top: node.borderTopWeight || 0,
				right: node.borderRightWeight || 0,
				bottom: node.borderBottomWeight || 0,
				left: node.borderLeftWeight || 0
			};
			const values = Object.values(weights);
			if (values.some((v) => v <= 0) && values.some((v) => v > 0)) {
				independent = weights;
			}
		}
		return {
			css: colorToCSS({ ...color, a: resolvePaintAlpha(color, stroke.opacity, bound) }),
			weight: stroke.weight || 1,
			align: stroke.align || 'CENTER',
			independent
		};
	}
	return null;
}

function strokeNodeBox(
	ctx: CanvasRenderingContext2D,
	bounds: { x: number; y: number; width: number; height: number },
	radius: number | [number, number, number, number],
	stroke: ResolvedStroke
): void {
	if (stroke.independent && typeof ctx.moveTo === 'function' && typeof ctx.lineTo === 'function') {
		const { top, right, bottom, left } = stroke.independent;
		ctx.save();
		ctx.strokeStyle = stroke.css;
		if (top > 0) {
			const y = stroke.align === 'INSIDE' ? bounds.y + top / 2 : stroke.align === 'OUTSIDE' ? bounds.y - top / 2 : bounds.y;
			ctx.lineWidth = top;
			ctx.beginPath();
			ctx.moveTo(bounds.x, y);
			ctx.lineTo(bounds.x + bounds.width, y);
			ctx.stroke();
		}
		if (right > 0) {
			const x =
				stroke.align === 'INSIDE'
					? bounds.x + bounds.width - right / 2
					: stroke.align === 'OUTSIDE'
						? bounds.x + bounds.width + right / 2
						: bounds.x + bounds.width;
			ctx.lineWidth = right;
			ctx.beginPath();
			ctx.moveTo(x, bounds.y);
			ctx.lineTo(x, bounds.y + bounds.height);
			ctx.stroke();
		}
		if (bottom > 0) {
			const y =
				stroke.align === 'INSIDE'
					? bounds.y + bounds.height - bottom / 2
					: stroke.align === 'OUTSIDE'
						? bounds.y + bounds.height + bottom / 2
						: bounds.y + bounds.height;
			ctx.lineWidth = bottom;
			ctx.beginPath();
			ctx.moveTo(bounds.x, y);
			ctx.lineTo(bounds.x + bounds.width, y);
			ctx.stroke();
		}
		if (left > 0) {
			const x = stroke.align === 'INSIDE' ? bounds.x + left / 2 : stroke.align === 'OUTSIDE' ? bounds.x - left / 2 : bounds.x;
			ctx.lineWidth = left;
			ctx.beginPath();
			ctx.moveTo(x, bounds.y);
			ctx.lineTo(x, bounds.y + bounds.height);
			ctx.stroke();
		}
		ctx.restore();
		return;
	}

	const w = stroke.weight;
	const delta = stroke.align === 'INSIDE' ? w / 2 : stroke.align === 'OUTSIDE' ? -w / 2 : 0;
	const sx = bounds.x + delta;
	const sy = bounds.y + delta;
	const sw = Math.max(0.5, bounds.width - delta * 2);
	const sh = Math.max(0.5, bounds.height - delta * 2);
	const sr: number | [number, number, number, number] = Array.isArray(radius)
		? [
				Math.max(0, radius[0] - delta),
				Math.max(0, radius[1] - delta),
				Math.max(0, radius[2] - delta),
				Math.max(0, radius[3] - delta)
			]
		: Math.max(0, radius - delta);
	ctx.save();
	roundedRectPath(ctx, sx, sy, sw, sh, sr);
	ctx.strokeStyle = stroke.css;
	ctx.lineWidth = w;
	ctx.stroke();
	ctx.restore();
}

function cssColorLuminance(css: string | null): number {
	if (!css) return 1;
	const s = css.trim().toLowerCase();
	let r = 255;
	let g = 255;
	let b = 255;
	if (s.startsWith('#')) {
		const hex = s.slice(1);
		if (hex.length === 3 || hex.length === 4) {
			r = parseInt(hex[0] + hex[0], 16);
			g = parseInt(hex[1] + hex[1], 16);
			b = parseInt(hex[2] + hex[2], 16);
		} else if (hex.length === 6 || hex.length === 8) {
			r = parseInt(hex.slice(0, 2), 16);
			g = parseInt(hex.slice(2, 4), 16);
			b = parseInt(hex.slice(4, 6), 16);
		} else {
			return 1;
		}
	} else {
		const m = s.match(/rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)/);
		if (!m) return 1;
		r = Number(m[1]);
		g = Number(m[2]);
		b = Number(m[3]);
	}
	return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
}

function isNearWhiteCss(css: string): boolean {
	const s = css.trim().toLowerCase();
	if (s === '#fff' || s === '#ffffff' || s === 'white' || s === 'rgb(255, 255, 255)' || s === 'rgba(255, 255, 255, 1)') {
		return true;
	}
	return cssColorLuminance(s) > 0.94;
}

function nodeRadii(node: SceneNode): number | [number, number, number, number] {
	if (node.independentCorners) {
		return [
			node.topLeftRadius || 0,
			node.topRightRadius || 0,
			node.bottomRightRadius || 0,
			node.bottomLeftRadius || 0
		];
	}
	return node.cornerRadius || 0;
}

function roundedRectPath(
	ctx: CanvasRenderingContext2D,
	x: number,
	y: number,
	w: number,
	h: number,
	r: number | [number, number, number, number]
): void {
	const maxR = Math.min(w, h) / 2;
	const clamped = Array.isArray(r)
		? r.map((v) => Math.max(0, Math.min(v, maxR)))
		: Math.max(0, Math.min(r, maxR));
	ctx.beginPath();
	if (typeof ctx.roundRect === 'function') {
		ctx.roundRect(x, y, w, h, clamped);
	} else {
		ctx.rect(x, y, w, h);
	}
}

function traceEllipsePath(
	ctx: CanvasRenderingContext2D,
	x: number,
	y: number,
	w: number,
	h: number
): void {
	const cx = x + w / 2;
	const cy = y + h / 2;
	const rx = Math.max(0.5, w / 2);
	const ry = Math.max(0.5, h / 2);
	ctx.beginPath();
	if (typeof ctx.ellipse === 'function') {
		ctx.ellipse(cx, cy, rx, ry, 0, 0, Math.PI * 2);
	} else if (typeof ctx.arc === 'function') {
		ctx.arc(cx, cy, Math.min(rx, ry), 0, Math.PI * 2);
	} else {
		ctx.rect(x, y, w, h);
	}
}

function traceVectorNetwork(
	ctx: CanvasRenderingContext2D,
	ox: number,
	oy: number,
	vn: NonNullable<SceneNode['vectorNetwork']>
): boolean {
	if (!vn.vertices?.length || !vn.segments?.length) return false;
	ctx.beginPath();
	let prevEnd = -1;
	for (const seg of vn.segments) {
		const a = vn.vertices[seg.start];
		const b = vn.vertices[seg.end];
		if (!a || !b) continue;
		if (seg.start !== prevEnd) {
			ctx.moveTo(ox + a.x, oy + a.y);
		}
		const ts = seg.tangentStart;
		const te = seg.tangentEnd;
		const hasCurve =
			(ts && (Math.abs(ts.x) > 0.001 || Math.abs(ts.y) > 0.001)) ||
			(te && (Math.abs(te.x) > 0.001 || Math.abs(te.y) > 0.001));
		if (hasCurve && typeof ctx.bezierCurveTo === 'function') {
			ctx.bezierCurveTo(
				ox + a.x + (ts?.x ?? 0),
				oy + a.y + (ts?.y ?? 0),
				ox + b.x + (te?.x ?? 0),
				oy + b.y + (te?.y ?? 0),
				ox + b.x,
				oy + b.y
			);
		} else if (typeof ctx.lineTo === 'function') {
			ctx.lineTo(ox + b.x, oy + b.y);
		}
		prevEnd = seg.end;
	}
	return true;
}

function nodeShadows(model: StudioSceneModel, node: SceneNode): StudioCustomShadow[] {
	const custom = model.customShadows?.get(node.id);
	if (custom && custom.length > 0) return custom;
	if (!Array.isArray(node.effects)) return [];
	const out: StudioCustomShadow[] = [];
	for (const eff of node.effects) {
		if (!eff || eff.visible === false) continue;
		if (eff.type !== 'DROP_SHADOW' && eff.type !== 'INNER_SHADOW') continue;
		out.push({
			inner: eff.type === 'INNER_SHADOW',
			color: eff.color ? colorToCSS(eff.color) : 'rgba(0, 0, 0, 0.14)',
			blur: eff.radius || 0,
			dx: eff.offset?.x || 0,
			dy: eff.offset?.y || 0,
			spread: (eff as unknown as { spread?: number }).spread || 0
		});
	}
	return out;
}

export function resolveDesignImageUrl(src: string, sessionId?: string): string | null {
	const trimmed = src.trim();
	if (!trimmed) return null;
	if (
		trimmed.startsWith('data:image/') ||
		trimmed.startsWith('/design-images/') ||
		trimmed.startsWith('http://') ||
		trimmed.startsWith('https://')
	) {
		return trimmed;
	}
	const match = trimmed.match(/^(?:\.\/|\/)?_images\/([^/\\]+)$/);
	if (match && sessionId) {
		return `/design-images/${encodeURIComponent(sessionId)}/${encodeURIComponent(match[1])}`;
	}
	return null;
}

export function googleFontsHref(families: string[]): string | null {
	const cleaned = families
		.map((f) => f.trim())
		.filter((f) => f.length > 0 && /^[A-Za-z0-9\s-]+$/.test(f));
	if (cleaned.length === 0) return null;
	const params = cleaned
		.slice(0, 8)
		.map((f) => `family=${encodeURIComponent(f).replace(/%20/g, '+')}:wght@300;400;500;600;700;800`)
		.join('&');
	return `https://fonts.googleapis.com/css2?${params}&display=swap`;
}

function buildLinearCanvasGradient(
	ctx: CanvasRenderingContext2D,
	x: number,
	y: number,
	w: number,
	h: number,
	angleDeg: number,
	stops: Array<{ offset: number; color: string }>
): CanvasGradient | string {
	if (typeof ctx.createLinearGradient !== 'function' || stops.length === 0) {
		return stops[0]?.color ?? '#1A1917';
	}
	const rad = (angleDeg * Math.PI) / 180;
	const dx = Math.sin(rad);
	const dy = -Math.cos(rad);
	const x1 = x + (0.5 - dx * 0.5) * w;
	const y1 = y + (0.5 - dy * 0.5) * h;
	const x2 = x + (0.5 + dx * 0.5) * w;
	const y2 = y + (0.5 + dy * 0.5) * h;
	const grad = ctx.createLinearGradient(x1, y1, x2, y2);
	for (const s of stops) {
		try {
			grad.addColorStop(Math.min(1, Math.max(0, s.offset)), s.color);
		} catch {
			// Ignore malformed stop colors so the rest of the gradient still paints.
		}
	}
	return grad;
}

function buildRadialCanvasGradient(
	ctx: CanvasRenderingContext2D,
	x: number,
	y: number,
	w: number,
	h: number,
	cx: number,
	cy: number,
	r: number,
	stops: Array<{ offset: number; color: string }>
): CanvasGradient | string {
	if (typeof ctx.createRadialGradient !== 'function' || stops.length === 0) {
		return stops[0]?.color ?? '#1A1917';
	}
	const gx = x + cx * w;
	const gy = y + cy * h;
	const gr = Math.max(1, r * Math.max(w, h));
	const grad = ctx.createRadialGradient(gx, gy, 0, gx, gy, gr);
	for (const s of stops) {
		try {
			grad.addColorStop(Math.min(1, Math.max(0, s.offset)), s.color);
		} catch {
			// Ignore malformed stop colors so the rest of the gradient still paints.
		}
	}
	return grad;
}

function truncateCanvasLineWithEllipsis(
	ctx: CanvasRenderingContext2D,
	line: string,
	maxW: number
): string {
	const trimmed = line.trimEnd();
	if (ctx.measureText(`${trimmed}…`).width <= maxW) {
		return `${trimmed}…`;
	}
	let out = trimmed;
	while (out.length > 0) {
		out = out.slice(0, -1).trimEnd();
		if (ctx.measureText(`${out}…`).width <= maxW) {
			return `${out}…`;
		}
	}
	return '…';
}

function drawImageCover(
	ctx: CanvasRenderingContext2D,
	img: HTMLImageElement,
	x: number,
	y: number,
	w: number,
	h: number
): void {
	if (typeof ctx.drawImage !== 'function' || w <= 0 || h <= 0) return;
	const iw = img.naturalWidth || img.width;
	const ih = img.naturalHeight || img.height;
	if (!iw || !ih) return;
	const imgAspect = iw / ih;
	const boxAspect = w / h;
	let sx = 0;
	let sy = 0;
	let sw = iw;
	let sh = ih;
	if (imgAspect > boxAspect) {
		sw = ih * boxAspect;
		sx = (iw - sw) / 2;
	} else {
		sh = iw / boxAspect;
		sy = (ih - sh) / 2;
	}
	ctx.drawImage(img, sx, sy, sw, sh, x, y, w, h);
}

/**
 * Paints the OpenPencil `SceneGraph` onto an HTML `<canvas>` at 60fps with DPI scaling,
 * selection/hover chrome, component badges, and rulers, and keeps `model.editor.state` synchronized.
 */
export function paintOpenPencilSceneCanvas(
	canvas: HTMLCanvasElement,
	model: StudioSceneModel,
	view: {
		panX: number;
		panY: number;
		zoom: number;
		hoveredNodeId: string | null;
		selectedNodeId: string | null;
		canvasBgCss?: string;
		accentCss?: string;
		componentCss?: string;
		sessionId?: string;
		imageCache?: Map<string, HTMLImageElement>;
		onImageLoad?: () => void;
	}
): void {
	const dpr = typeof window !== 'undefined' ? window.devicePixelRatio || 1 : 1;
	const cssW = canvas.clientWidth || 960;
	const cssH = canvas.clientHeight || 640;
	const targetW = Math.max(1, Math.round(cssW * dpr));
	const targetH = Math.max(1, Math.round(cssH * dpr));
	if (canvas.width !== targetW || canvas.height !== targetH) {
		canvas.width = targetW;
		canvas.height = targetH;
	}

	// Keep OpenPencil's EditorState synchronized with the viewport & selection
	model.editor.state.panX = view.panX;
	model.editor.state.panY = view.panY;
	model.editor.state.zoom = view.zoom;
	model.editor.setHoveredNode(view.hoveredNodeId);
	if (view.selectedNodeId) {
		model.editor.select([view.selectedNodeId]);
	} else {
		model.editor.clearSelection();
	}

	const rawCtx = canvas.getContext('2d');
	if (!rawCtx) return;
	const ctx: CanvasRenderingContext2D = rawCtx;

	ctx.save();
	ctx.scale(dpr, dpr);
	ctx.clearRect(0, 0, cssW, cssH);

	// 1. Transform into OpenPencil world coordinates
	ctx.save();
	ctx.translate(view.panX, view.panY);
	ctx.scale(view.zoom, view.zoom);

	const accentCss = view.accentCss || '#2563EB';
	const componentCss = view.componentCss || '#8B5CF6';

	function paintCustomFills(
		fills: StudioCustomFill[],
		bounds: { x: number; y: number; width: number; height: number },
		traceShape: () => void
	): void {
		for (const fill of fills) {
			if (fill.type === 'linear') {
				ctx.save();
				traceShape();
				ctx.fillStyle = buildLinearCanvasGradient(
					ctx,
					bounds.x,
					bounds.y,
					bounds.width,
					bounds.height,
					fill.angle,
					fill.stops
				);
				ctx.fill();
				ctx.restore();
			} else if (fill.type === 'radial') {
				ctx.save();
				traceShape();
				ctx.fillStyle = buildRadialCanvasGradient(
					ctx,
					bounds.x,
					bounds.y,
					bounds.width,
					bounds.height,
					fill.cx,
					fill.cy,
					fill.r,
					fill.stops
				);
				ctx.fill();
				ctx.restore();
			} else if (fill.type === 'image') {
				const url = resolveDesignImageUrl(fill.src, view.sessionId);
				if (!url) continue;
				const cache = view.imageCache;
				let img = cache?.get(url);
				if (!img && typeof Image !== 'undefined') {
					img = new Image();
					img.crossOrigin = 'anonymous';
					img.onload = () => view.onImageLoad?.();
					img.src = url;
					cache?.set(url, img);
				}
				if (img && img.complete && img.naturalWidth > 0) {
					ctx.save();
					traceShape();
					ctx.clip();
					drawImageCover(ctx, img, bounds.x, bounds.y, bounds.width, bounds.height);
					ctx.restore();
				}
			}
		}
	}

	function paintInnerShadowLayers(
		shadows: StudioCustomShadow[],
		bounds: { x: number; y: number; width: number; height: number },
		radii: number | [number, number, number, number],
		isEllipse: boolean,
		traceShape: () => void
	): void {
		if (shadows.length === 0 || bounds.width <= 0 || bounds.height <= 0) return;
		for (const sh of shadows) {
			ctx.save();
			traceShape();
			ctx.clip();
			const pad = Math.max(32, sh.blur * 2 + Math.abs(sh.dx) + Math.abs(sh.dy) + 16);
			ctx.shadowColor = sh.color;
			ctx.shadowBlur = sh.blur;
			ctx.shadowOffsetX = sh.dx;
			ctx.shadowOffsetY = sh.dy;
			ctx.fillStyle = sh.color;
			ctx.beginPath();
			ctx.rect(bounds.x - pad, bounds.y - pad, bounds.width + pad * 2, bounds.height + pad * 2);
			if (isEllipse && typeof ctx.ellipse === 'function') {
				const cx = bounds.x + bounds.width / 2;
				const cy = bounds.y + bounds.height / 2;
				const rx = Math.max(0.5, bounds.width / 2 - sh.spread);
				const ry = Math.max(0.5, bounds.height / 2 - sh.spread);
				ctx.ellipse(cx, cy, rx, ry, 0, 0, Math.PI * 2);
			} else if (typeof ctx.roundRect === 'function') {
				const ir = Array.isArray(radii)
					? radii.map((v) => Math.max(0, v - sh.spread))
					: Math.max(0, radii - sh.spread);
				ctx.roundRect(
					bounds.x + sh.spread,
					bounds.y + sh.spread,
					Math.max(0.5, bounds.width - sh.spread * 2),
					Math.max(0.5, bounds.height - sh.spread * 2),
					ir
				);
			} else {
				ctx.rect(bounds.x + sh.spread, bounds.y + sh.spread, bounds.width, bounds.height);
			}
			ctx.fill('evenodd');
			ctx.restore();
		}
	}

	const topNodes = model.graph.getChildren(model.pageId);
	const defaultTheme = model.themes[0] || 'light';

	function drawSceneSubtree(
		node: SceneNode,
		isTopLevel = false,
		inheritedBg: string | null = null,
		inheritedTheme = defaultTheme
	): void {
		if (!node.visible) return;
		const bounds = model.graph.getAbsoluteBounds(node.id);
		const nodeTheme = model.frameThemes?.get(node.id) ?? inheritedTheme;
		const activeTheme = model.themeOverride ?? nodeTheme;
		const modeId = modeIdForThemeName(model.graph, activeTheme);
		let fillsCss = resolveNodeFillsCss(model.graph, node, modeId);
		const customNodeFills = model.customFills?.get(node.id);
		let stroke = resolveNodeStrokeCss(model.graph, node, modeId);
		const radius = nodeRadii(node);

		ctx.save();
		if (node.opacity < 1) {
			ctx.globalAlpha *= node.opacity;
		}
		if (node.rotation && Math.abs(node.rotation) > 0.01 && typeof ctx.rotate === 'function') {
			const cx = bounds.x + bounds.width / 2;
			const cy = bounds.y + bounds.height / 2;
			ctx.translate(cx, cy);
			ctx.rotate((node.rotation * Math.PI) / 180);
			ctx.translate(-cx, -cy);
		}

		let currentBg = inheritedBg;
		let filled = false;
		if (isTopLevel && (node.type === 'FRAME' || node.type === 'COMPONENT')) {
			if (fillsCss.length === 0) {
				const bgVar = model.variables.find((v) => v.name === 'color-bg' || v.name === 'color-background');
				fillsCss = [bgVar?.cssValue || (activeTheme.toLowerCase() === 'dark' ? '#141416' : '#FAF8F5')];
			}
			currentBg = fillsCss[fillsCss.length - 1];
			if (!stroke) {
				stroke = { css: 'rgba(0, 0, 0, 0.08)', weight: 1, align: 'INSIDE', independent: null };
			}
			// Subtle card drop shadow for artboards so they stand out from the canvas
			for (let i = 0; i < fillsCss.length; i++) {
				ctx.save();
				if (i === 0) {
					ctx.shadowColor = 'rgba(0, 0, 0, 0.06)';
					ctx.shadowBlur = 12 / view.zoom;
					ctx.shadowOffsetY = 4 / view.zoom;
				}
				roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, radius || 4);
				ctx.fillStyle = fillsCss[i];
				ctx.fill();
				ctx.restore();
			}
			if (customNodeFills && customNodeFills.length > 0) {
				paintCustomFills(customNodeFills, bounds, () =>
					roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, radius || 4)
				);
			}
			filled = true;
		}

		if (node.type === 'TEXT') {
			const rawText = canvasNodeText(node);
			const textMeta = model.customTextMeta?.get(node.id);
			const bgLum = cssColorLuminance(currentBg);
			let textColor = fillsCss[fillsCss.length - 1] ?? null;
			if (!textColor) {
				textColor = bgLum < 0.45 ? '#F5F5F4' : '#1A1917';
			} else if (isNearWhiteCss(textColor) && bgLum > 0.72) {
				// Only rescue accidental white-on-light text; preserve white text on dark/brand fills.
				textColor = '#1A1917';
			}
			const size = node.fontSize || 14;
			setCanvasTextStyle(ctx, model.graph, node, modeId, textMeta);
			ctx.fillStyle = textColor;
			ctx.textBaseline = 'top';
			const alignH = node.textAlignHorizontal;
			let tx = bounds.x;
			if (alignH === 'CENTER') {
				ctx.textAlign = 'center';
				tx = bounds.x + bounds.width / 2;
			} else if (alignH === 'RIGHT') {
				ctx.textAlign = 'right';
				tx = bounds.x + bounds.width;
			} else {
				ctx.textAlign = 'left';
			}
			const lineHeight = canvasLineHeight(node);
			const constrainW = bounds.width > 0 ? bounds.width : Infinity;
			const wrappedLines = wrapCanvasText(ctx, rawText, constrainW);
			if (textMeta?.textOverflow === 'ellipsis' && wrappedLines.length > 0) {
				const maxLines =
					textMeta.maxLines ?? (bounds.height > 0 ? Math.max(1, Math.floor(bounds.height / lineHeight)) : 1);
				if (wrappedLines.length > maxLines) {
					wrappedLines.length = maxLines;
					const lastIdx = maxLines - 1;
					wrappedLines[lastIdx] =
						Number.isFinite(constrainW)
							? truncateCanvasLineWithEllipsis(ctx, wrappedLines[lastIdx], constrainW)
							: `${wrappedLines[lastIdx].trimEnd()}…`;
				} else if (Number.isFinite(constrainW)) {
					const lastIdx = wrappedLines.length - 1;
					if (ctx.measureText(wrappedLines[lastIdx]).width > constrainW) {
						wrappedLines[lastIdx] = truncateCanvasLineWithEllipsis(ctx, wrappedLines[lastIdx], constrainW);
					}
				}
			}
			if (wrappedLines.length > 0 && rawText.length > 0) {
				const totalTextH = (wrappedLines.length - 1) * lineHeight + size;
				let startY = bounds.y + Math.max(0, (lineHeight - size) / 2);
				if (node.textAlignVertical === 'CENTER' && bounds.height > totalTextH) {
					startY = bounds.y + (bounds.height - totalTextH) / 2;
				} else if (node.textAlignVertical === 'BOTTOM' && bounds.height > totalTextH) {
					startY = bounds.y + bounds.height - totalTextH;
				}
				const maxBottom = bounds.height > 0 ? bounds.y + bounds.height + lineHeight : Infinity;
				const clipped = textMeta?.textOverflow === 'clip' && bounds.width > 0 && bounds.height > 0;
				if (clipped) {
					ctx.save();
					ctx.beginPath();
					ctx.rect(bounds.x, bounds.y, bounds.width, bounds.height);
					ctx.clip();
				}
				let lineY = startY;
				for (const line of wrappedLines) {
					if (lineY > maxBottom) break;
					if (line) ctx.fillText(line, tx, lineY);
					lineY += lineHeight;
				}
				if (clipped) {
					ctx.restore();
				}
			}
		} else if (node.type === 'ELLIPSE') {
			if (fillsCss.length > 0) currentBg = fillsCss[fillsCss.length - 1];
			const shadows = nodeShadows(model, node);
			const outerShadows = shadows.filter((s) => !s.inner);
			const innerShadows = shadows.filter((s) => s.inner);
			for (let i = 0; i < fillsCss.length; i++) {
				ctx.save();
				if (i === 0 && outerShadows.length > 0) {
					const sh = outerShadows[0];
					ctx.shadowColor = sh.color;
					ctx.shadowBlur = sh.blur;
					ctx.shadowOffsetX = sh.dx;
					ctx.shadowOffsetY = sh.dy;
				}
				traceEllipsePath(ctx, bounds.x, bounds.y, bounds.width, bounds.height);
				ctx.fillStyle = fillsCss[i];
				ctx.fill();
				ctx.restore();
			}
			for (let i = 1; i < outerShadows.length; i++) {
				const sh = outerShadows[i];
				ctx.save();
				ctx.shadowColor = sh.color;
				ctx.shadowBlur = sh.blur;
				ctx.shadowOffsetX = sh.dx;
				ctx.shadowOffsetY = sh.dy;
				traceEllipsePath(ctx, bounds.x, bounds.y, bounds.width, bounds.height);
				ctx.fillStyle = fillsCss[0] ?? 'rgba(0, 0, 0, 1)';
				ctx.fill();
				ctx.restore();
			}
			if (customNodeFills && customNodeFills.length > 0) {
				paintCustomFills(customNodeFills, bounds, () =>
					traceEllipsePath(ctx, bounds.x, bounds.y, bounds.width, bounds.height)
				);
			}
			paintInnerShadowLayers(innerShadows, bounds, 0, true, () =>
				traceEllipsePath(ctx, bounds.x, bounds.y, bounds.width, bounds.height)
			);
			if (stroke) {
				traceEllipsePath(ctx, bounds.x, bounds.y, bounds.width, bounds.height);
				ctx.strokeStyle = stroke.css;
				ctx.lineWidth = stroke.weight;
				ctx.stroke();
			}
		} else if (node.type === 'VECTOR' && node.vectorNetwork && traceVectorNetwork(ctx, bounds.x, bounds.y, node.vectorNetwork)) {
			if (fillsCss.length > 0) {
				const rule = node.vectorNetwork.regions?.[0]?.windingRule === 'EVENODD' ? 'evenodd' : 'nonzero';
				for (const css of fillsCss) {
					ctx.fillStyle = css;
					ctx.fill(rule);
				}
			}
			if (stroke) {
				ctx.strokeStyle = stroke.css;
				ctx.lineWidth = stroke.weight;
				ctx.lineCap = 'round';
				ctx.lineJoin = 'round';
				ctx.stroke();
			}
		} else if (model.customIcons?.get(node.id)) {
			const iconSpec = model.customIcons.get(node.id)!;
			ctx.save();
			ctx.strokeStyle = iconSpec.color;
			ctx.lineWidth = iconSpec.strokeWidth;
			ctx.lineCap = 'round';
			ctx.lineJoin = 'round';
			if (typeof Path2D !== 'undefined') {
				ctx.translate(bounds.x, bounds.y);
				ctx.scale(Math.max(0.1, bounds.width / 24), Math.max(0.1, bounds.height / 24));
				ctx.stroke(new Path2D(iconSpec.d));
			} else {
				ctx.beginPath();
				ctx.rect(bounds.x, bounds.y, bounds.width, bounds.height);
				ctx.stroke();
			}
			ctx.restore();
		} else {
			let activeFills = fillsCss;
			let activeStroke = stroke;
			let activeRadius = radius;
			if (node.type === 'INSTANCE') {
				const compId = (node as unknown as { componentId?: string }).componentId;
				if (compId) {
					const comp = model.graph.getNode(compId);
					if (comp) {
						if (activeFills.length === 0) activeFills = resolveNodeFillsCss(model.graph, comp, modeId);
						if (!activeStroke) activeStroke = resolveNodeStrokeCss(model.graph, comp, modeId);
						if (!activeRadius || (Array.isArray(activeRadius) && activeRadius.every((v) => v === 0))) {
							activeRadius = nodeRadii(comp);
						}
					}
				}
			}
			if (activeFills.length > 0) currentBg = activeFills[activeFills.length - 1];
			const shadows = !isTopLevel ? nodeShadows(model, node) : [];
			const outerShadows = shadows.filter((s) => !s.inner);
			const innerShadows = shadows.filter((s) => s.inner);
			if (!filled) {
				for (let i = 0; i < activeFills.length; i++) {
					ctx.save();
					if (i === 0 && outerShadows.length > 0) {
						const sh = outerShadows[0];
						ctx.shadowColor = sh.color;
						ctx.shadowBlur = sh.blur;
						ctx.shadowOffsetX = sh.dx;
						ctx.shadowOffsetY = sh.dy;
					}
					roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, activeRadius);
					ctx.fillStyle = activeFills[i];
					ctx.fill();
					ctx.restore();
				}
				const extraStart = activeFills.length > 0 ? 1 : 0;
				for (let i = extraStart; i < outerShadows.length; i++) {
					const sh = outerShadows[i];
					ctx.save();
					ctx.shadowColor = sh.color;
					ctx.shadowBlur = sh.blur;
					ctx.shadowOffsetX = sh.dx;
					ctx.shadowOffsetY = sh.dy;
					roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, activeRadius);
					ctx.fillStyle = activeFills[0] ?? 'rgba(0, 0, 0, 1)';
					ctx.fill();
					ctx.restore();
				}
			}
			if (!filled && customNodeFills && customNodeFills.length > 0) {
				paintCustomFills(customNodeFills, bounds, () =>
					roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, activeRadius)
				);
			}
			if (!filled) {
				paintInnerShadowLayers(innerShadows, bounds, activeRadius, false, () =>
					roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, activeRadius)
				);
			}
			if (activeStroke) {
				strokeNodeBox(ctx, bounds, activeRadius, activeStroke);
			}
		}

		if (node.clipsContent && node.childIds.length > 0 && bounds.width > 10 && bounds.height > 10) {
			roundedRectPath(ctx, bounds.x, bounds.y, bounds.width, bounds.height, radius);
			ctx.clip();
		}

		// If this is an INSTANCE with no explicit child nodes, render master component children in the instance's theme
		if (node.type === 'INSTANCE' && node.childIds.length === 0) {
			const compId = (node as unknown as { componentId?: string }).componentId;
			if (compId) {
				const comp = model.graph.getNode(compId);
				if (comp && comp.childIds.length > 0) {
					const compBounds = model.graph.getAbsoluteBounds(comp.id);
					ctx.save();
					ctx.translate(bounds.x - compBounds.x, bounds.y - compBounds.y);
					for (const childId of comp.childIds) {
						const child = model.graph.getNode(childId);
						if (child) drawSceneSubtree(child, false, currentBg, nodeTheme);
					}
					ctx.restore();
				}
			}
		}

		for (const childId of node.childIds) {
			const child = model.graph.getNode(childId);
			if (child) drawSceneSubtree(child, false, currentBg, nodeTheme);
		}
		ctx.restore();
	}

	for (const topNode of topNodes) {
		drawSceneSubtree(topNode, true, null, defaultTheme);
	}

	// 2. Draw hover and selection outlines in OpenPencil / Figma style
	if (view.hoveredNodeId && view.hoveredNodeId !== view.selectedNodeId) {
		const hovered = model.graph.getNode(view.hoveredNodeId);
		if (hovered) {
			const b = model.graph.getAbsoluteBounds(hovered.id);
			const isComp = hovered.type === 'COMPONENT' || hovered.type === 'INSTANCE';
			ctx.save();
			ctx.strokeStyle = isComp ? componentCss : accentCss;
			ctx.lineWidth = 1.5 / view.zoom;
			ctx.strokeRect(b.x, b.y, b.width, b.height);
			ctx.restore();
		}
	}

	if (view.selectedNodeId) {
		const selected = model.graph.getNode(view.selectedNodeId);
		if (selected) {
			const b = model.graph.getAbsoluteBounds(selected.id);
			const isComp = selected.type === 'COMPONENT' || selected.type === 'INSTANCE';
			const outlineColor = isComp ? componentCss : accentCss;
			ctx.save();
			ctx.strokeStyle = outlineColor;
			ctx.lineWidth = 2 / view.zoom;
			ctx.strokeRect(b.x, b.y, b.width, b.height);
			// Corner handles
			const handleSize = 6 / view.zoom;
			ctx.fillStyle = '#FFFFFF';
			for (const [hx, hy] of [
				[b.x, b.y],
				[b.x + b.width, b.y],
				[b.x, b.y + b.height],
				[b.x + b.width, b.y + b.height]
			]) {
				ctx.fillRect(hx - handleSize / 2, hy - handleSize / 2, handleSize, handleSize);
				ctx.strokeRect(hx - handleSize / 2, hy - handleSize / 2, handleSize, handleSize);
			}
			ctx.restore();
		}
	}

	ctx.restore();
	ctx.restore();
}

export { parseColor };
