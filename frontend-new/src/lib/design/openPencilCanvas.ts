import {
	createEditor,
	createLinter,
	renderNodesToSVG,
	type Editor
} from '@open-pencil/core';
import { parsePenFile, type PenDocument, type PenNode, type PenVariable } from '@open-pencil/pen';
import { colorToCSS, parseColor } from '@open-pencil/scene-graph/color';
import { parseSVGPath } from '@open-pencil/scene-graph/parse-path';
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
import { DEFAULT_FONT_SIZE, DEFAULT_LINE_HEIGHT, SMALLEST_FONT_SIZE, expandPenComponents, layOutPen, penNumber, type LaidOutBox, type LaidOutText, type MeasureText, type PenLayoutNode } from './penLayout';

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
	| { type: 'solid'; color: string }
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
	customFills: Map<string, StudioCustomFill[]>;
	/** Lucide 24x24 stroke icons preserved per node id. */
	customIcons?: Map<string, StudioCustomIcon>;
	/** Multi-layer drop & inner shadows preserved per node id. */
	customShadows?: Map<string, StudioCustomShadow[]>;
	/** Text overflow, maxLines, and tabularNums metadata preserved per node id. */
	customTextMeta?: Map<string, StudioTextMeta>;
	textLayouts: Map<string, LaidOutText>;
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
		cleaned.length === 3 || cleaned.length === 4
			? cleaned
					.slice(0, 3)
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

type Backdrop = [number, number, number];

const DARK_BACKDROP_LUMINANCE = 0.25;
const UNSET_TEXT_COLOR = '#111111';

function hexAlpha(hex: string): number {
	const digits = hex.trim().replace(/^#/, '');
	if (digits.length === 8) return parseInt(digits.slice(6), 16) / 255;
	return digits.length === 4 ? parseInt(digits[3] + digits[3], 16) / 255 : 1;
}

function relativeLuminance(hex: string): number {
	const rgb = parseHexRgb(hex);
	return rgb ? channelLuminance(rgb) : 0.5;
}

function channelLuminance(rgb: [number, number, number]): number {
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

const FONT_WEIGHTS: Record<string, number> = { thin: 100, extralight: 200, light: 300, medium: 500, semibold: 600, bold: 700, extrabold: 800, black: 900 };
const ICON_SIZE = 20;

function fontWeight(raw: unknown): number {
	const named = typeof raw === 'string' ? (FONT_WEIGHTS[raw.trim().toLowerCase().replace('-', '')] ?? Number(raw)) : raw;
	return typeof named === 'number' && Number.isFinite(named) ? Math.min(900, Math.max(100, named)) : 400;
}

function iconSize(raw: unknown): unknown {
	if (raw === 'fill_container') return `fill_container(${ICON_SIZE})`;
	const decides = typeof raw === 'number' || (typeof raw === 'string' && /^(\$|\d|fill_container\(|fit_content\()/.test(raw.trim()));
	return decides ? raw : ICON_SIZE;
}

function normalizeRawPenDocument(
	doc: Record<string, unknown>,
	builtVariables: Record<string, PenVariable> | undefined,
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
		if (typeof v === 'number') {
			normalizedVars[k] = { type: 'number', value: v };
			continue;
		}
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

	function solidFill(raw: string, activeTheme?: string): StudioCustomFill[] {
		const color = resolveVarColor(raw, activeTheme);
		return color.startsWith('$') ? [] : [{ type: 'solid', color }];
	}

	function extractCustomFillsFromRaw(raw: unknown, activeTheme?: string): StudioCustomFill[] {
		if (typeof raw === 'string') return solidFill(raw, activeTheme);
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
		return typeof obj.color === 'string' ? solidFill(obj.color, activeTheme) : [];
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
		if (typeof raw === 'string') return sanitizeStroke({ fill: raw });
		if (Array.isArray(raw)) {
			for (const entry of raw) {
				const cleaned = sanitizeStroke(entry);
				if (cleaned) return cleaned;
			}
			return undefined;
		}
		if (typeof raw !== 'object') return undefined;
		const stroke: Record<string, unknown> = { align: 'inside', cap: 'round', join: 'round', ...(raw as Record<string, unknown>) };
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

	function backdropUnder(node: Record<string, unknown>, activeTheme: string, inherited: Backdrop | null): Backdrop | null {
		const opacity = typeof node.opacity === 'number' ? node.opacity : 1;
		let backdrop = inherited;
		for (const fill of extractCustomFillsFromRaw(node.fill, activeTheme)) {
			if (fill.type !== 'solid') continue;
			const rgb = parseHexRgb(fill.color);
			if (!rgb) continue;
			const alpha = hexAlpha(fill.color) * opacity;
			backdrop = backdrop ? (rgb.map((v, i) => v * alpha + backdrop![i] * (1 - alpha)) as Backdrop) : rgb;
		}
		return backdrop;
	}

	function normalizeNode(
		node: Record<string, unknown>,
		isTopLevel: boolean,
		inheritedTheme = defaultTheme,
		inheritedBackdrop: Backdrop | null = null
	): void {
		if (!node || typeof node !== 'object') return;

		// 1. Normalize node types
		const rawType = typeof node.type === 'string' ? node.type.toLowerCase().trim() : '';
		if (rawType === 'component') {
			node.type = 'frame';
			node.reusable = true;
		} else if (node.isComponent === true) {
			node.reusable = true;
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
			if (node.content !== undefined || node.text !== undefined || node.fontSize !== undefined) {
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
					const ink = resolveVarColor('$color-foreground', effectiveTheme);
					const onDark = inheritedBackdrop !== null && channelLuminance(inheritedBackdrop) < DARK_BACKDROP_LUMINANCE;
					iconColor = onDark ? '#FFFFFF' : ink.startsWith('$') ? UNSET_TEXT_COLOR : ink;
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
				node.width = iconSize(node.width);
				node.height = iconSize(node.height);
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
			node.fontSize = Math.max(SMALLEST_FONT_SIZE, penNumber(node.fontSize, normalizedVars, effectiveTheme) ?? DEFAULT_FONT_SIZE);
			node.letterSpacing = penNumber(node.letterSpacing, normalizedVars, effectiveTheme) ?? 0;
			node.lineHeight = penNumber(node.lineHeight, normalizedVars, effectiveTheme) ?? DEFAULT_LINE_HEIGHT;
			if (node.fontFamily === undefined || node.fontFamily === null) node.fontFamily = 'Inter';
			node.fontWeight = fontWeight(node.fontWeight);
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
		if (node.type === 'text' && !node.fill) node.fill = UNSET_TEXT_COLOR;
		if (!matchedIcon && node.fill !== undefined) {
			if (customFills && typeof node.id === 'string' && node.id) {
				const extracted = extractCustomFillsFromRaw(node.fill, effectiveTheme);
				if (extracted.some((fill) => fill.type !== 'solid')) {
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

		if (typeof node.justifyContent === 'string') {
			node.justifyContent = node.justifyContent.replaceAll('_', '-');
		}

		const backdrop = backdropUnder(node, effectiveTheme, inheritedBackdrop);
		if (Array.isArray(node.children)) {
			const validChildren = (node.children as unknown[]).filter(
				(child): child is Record<string, unknown> => child !== null && typeof child === 'object'
			);
			node.children = validChildren;
			for (const child of validChildren) {
				normalizeNode(child, false, nodeTheme, backdrop);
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
			normalizeNode(node, true, carryTheme);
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
	let componentOf = new Map<string, string>();

	if (raw) {
		try {
			const written = JSON.parse(raw) as Record<string, unknown>;
			const { componentOf: uses, ...parsed } = { ...written, ...expandPenComponents(written) };
			componentOf = uses;
			normalizeRawPenDocument(
				parsed,
				built.doc.variables,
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
	const modeOf = (node: SceneNode) => {
		let theme: string | undefined;
		for (let at: SceneNode | undefined = node; at && !theme; at = at.parentId ? graph.getNode(at.parentId) : undefined) {
			theme = frameThemes.get(at.id);
		}
		return modeIdForThemeName(graph, themeOverride ?? theme ?? defaultTheme);
	};
	const boxes = layOutPen(penDocument as unknown as { children: PenLayoutNode[]; variables?: unknown }, {
		measure: textMeasurer(options.textContext ?? browserTextContext(), graph, modeOf, customTextMeta),
		themeOf: (screen) => themeOverride ?? frameThemes.get(screen.id ?? '') ?? defaultTheme
	});
	const textLayouts = applyLayout(graph, boxes, penDocument.children as unknown as PenLayoutNode[]);
	for (const [id, component] of componentOf) {
		const use = graph.getNode(id);
		if (use) Object.assign(use, { type: 'INSTANCE', componentId: component });
	}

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
		textLayouts,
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
type Box = { x: number; y: number; width: number; height: number };
type Radii = number | [number, number, number, number];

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

function canvasFont(graph: SceneGraph, node: SceneNode, modeId: string | null): string {
	return `${node.fontWeight || 400} ${node.fontSize || 14}px ${formatCanvasFontFamily(resolveNodeFontFamily(graph, node, modeId))}`;
}

function setCanvasTextStyle(
	ctx: CanvasRenderingContext2D,
	graph: SceneGraph,
	node: SceneNode,
	modeId: string | null,
	meta: StudioTextMeta | undefined
): void {
	ctx.font = canvasFont(graph, node, modeId);
	if (meta?.tabularNums && 'fontVariantNumeric' in ctx) {
		(ctx as CanvasRenderingContext2D & { fontVariantNumeric?: string }).fontVariantNumeric = 'tabular-nums';
	}
	if (node.letterSpacing && Math.abs(node.letterSpacing) > 0.01 && 'letterSpacing' in ctx) {
		(ctx as CanvasRenderingContext2D & { letterSpacing: string }).letterSpacing = `${node.letterSpacing}px`;
	}
}

const ESTIMATED_LETTER_WIDTH = { mono: 0.6, bold: 0.58, regular: 0.55 };

function estimateLetterWidth(node: SceneNode, family: string): number {
	if (family.includes('monospace') || /mono|code|fira/i.test(family)) return node.fontSize * ESTIMATED_LETTER_WIDTH.mono;
	return node.fontSize * (node.fontWeight >= 600 ? ESTIMATED_LETTER_WIDTH.bold : ESTIMATED_LETTER_WIDTH.regular);
}

function textMeasurer(
	ctx: CanvasRenderingContext2D | null,
	graph: SceneGraph,
	modeOf: (node: SceneNode) => string | null,
	textMeta: Map<string, StudioTextMeta>
): MeasureText {
	const fonts = new Map<string, Map<string, number>>();
	const fontOf = new Map<string, string>();

	function letterWidth(font: string, letter: string): number {
		let widths = fonts.get(font);
		if (!widths) fonts.set(font, (widths = new Map()));
		let width = widths.get(letter);
		if (width === undefined) {
			ctx!.font = font;
			widths.set(letter, (width = ctx!.measureText(letter).width));
		}
		return width;
	}

	return (pen, text) => {
		const node = graph.getNode(pen.id ?? '');
		if (!node) return 0;
		if (!ctx) return [...text].length * estimateLetterWidth(node, node.fontFamily ?? '');
		let font = fontOf.get(node.id);
		if (!font) fontOf.set(node.id, (font = canvasFont(graph, node, modeOf(node))));
		const sameWidthDigits = textMeta.get(node.id)?.tabularNums;
		let width = 0;
		for (const letter of text) {
			width += sameWidthDigits && /\d/.test(letter) ? Math.max(...[...'0123456789'].map((digit) => letterWidth(font, digit))) : letterWidth(font, letter);
		}
		return width;
	};
}

const PATH_UNITS = 24;

function pathAt(geometry: string, scaleX: number, scaleY: number): NonNullable<SceneNode['vectorNetwork']> {
	const network = parseSVGPath(geometry, 'NONZERO', { includeOpenRegions: true });
	for (const vertex of network.vertices) {
		vertex.x *= scaleX;
		vertex.y *= scaleY;
	}
	for (const segment of network.segments) {
		segment.tangentStart = { x: segment.tangentStart.x * scaleX, y: segment.tangentStart.y * scaleY };
		segment.tangentEnd = { x: segment.tangentEnd.x * scaleX, y: segment.tangentEnd.y * scaleY };
	}
	return network;
}

function pathScale(width: number, height: number): { x: number; y: number } {
	return { x: Math.max(0.1, width / PATH_UNITS), y: Math.max(0.1, height / PATH_UNITS) };
}

function applyLayout(graph: SceneGraph, boxes: Map<string, LaidOutBox>, screens: PenLayoutNode[]): Map<string, LaidOutText> {
	const texts = new Map<string, LaidOutText>();
	graph.withLayoutMutations(() => {
		for (const [id, { x, y, width, height, text }] of boxes) {
			if (graph.getNode(id)) graph.updateNode(id, { x, y, width, height });
			if (text) texts.set(id, text);
		}
	});
	const placePaths = (nodes: PenLayoutNode[]) => {
		for (const pen of nodes) {
			const node = graph.getNode(pen.id ?? '');
			if (node && pen.type === 'path' && typeof pen.geometry === 'string') {
				const scale = pathScale(node.width, node.height);
				node.vectorNetwork = pathAt(pen.geometry, scale.x, scale.y);
			}
			placePaths(pen.children ?? []);
		}
	};
	placePaths(screens);
	return texts;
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
	bounds: Box,
	radius: Radii,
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
	const sr: Radii = Array.isArray(radius)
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

function nodeRadii(node: SceneNode): Radii {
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
): void {
	if (!vn.vertices?.length || !vn.segments?.length) return;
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

type GradientFill = Extract<StudioCustomFill, { type: 'linear' | 'radial' }>;

function unitGradient(ctx: CanvasRenderingContext2D, fill: GradientFill): CanvasGradient {
	const angle = fill.type === 'linear' ? (fill.angle * Math.PI) / 180 : 0;
	const dx = Math.sin(angle) / 2;
	const dy = -Math.cos(angle) / 2;
	const gradient =
		fill.type === 'linear'
			? ctx.createLinearGradient(0.5 - dx, 0.5 - dy, 0.5 + dx, 0.5 + dy)
			: ctx.createRadialGradient(fill.cx, fill.cy, 0, fill.cx, fill.cy, fill.r);
	for (const { offset, color } of fill.stops) {
		if (isCssColor(color)) gradient.addColorStop(offset, color);
	}
	return gradient;
}

function isCssColor(color: string): boolean {
	return typeof CSS === 'undefined' || typeof CSS.supports !== 'function' || CSS.supports('color', color);
}

function networkBounds(network: NonNullable<SceneNode['vectorNetwork']>): Box {
	const xs: number[] = [];
	const ys: number[] = [];
	for (const segment of network.segments) {
		const from = network.vertices[segment.start];
		const to = network.vertices[segment.end];
		for (const [axis, reach] of [['x', xs], ['y', ys]] as const) {
			const start = from[axis];
			const end = to[axis];
			reach.push(...curveReach(start, start + segment.tangentStart[axis], end + segment.tangentEnd[axis], end));
		}
	}
	if (xs.length === 0) return { x: 0, y: 0, width: 0, height: 0 };
	const x = Math.min(...xs);
	const y = Math.min(...ys);
	return { x, y, width: Math.max(...xs) - x, height: Math.max(...ys) - y };
}

function curveReach(p0: number, p1: number, p2: number, p3: number): number[] {
	const a = p3 - 3 * p2 + 3 * p1 - p0;
	const b = 2 * (p2 - 2 * p1 + p0);
	const c = p1 - p0;
	const root = Math.sqrt(Math.max(0, b * b - 4 * a * c));
	const turns = Math.abs(a) < 1e-9 ? [-c / b] : [(-b + root) / (2 * a), (-b - root) / (2 * a)];
	const at = (t: number) => (1 - t) ** 3 * p0 + 3 * (1 - t) ** 2 * t * p1 + 3 * (1 - t) * t ** 2 * p2 + t ** 3 * p3;
	return [p0, p3, ...turns.filter((t) => t > 0 && t < 1).map(at)];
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

const BASELINE_DROP = 0.8;
const LINE_CAPS: Record<string, CanvasLineCap> = { NONE: 'butt', SQUARE: 'square' };
const LINE_JOINS: Record<string, CanvasLineJoin> = { MITER: 'miter', BEVEL: 'bevel' };
const OUT_OF_SIGHT = 20_000;
const MISSING_IMAGE_COLOR = '#2A292729';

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

	const deviceScale = view.zoom * dpr;

	function loadedImage(src: string): HTMLImageElement | null {
		const url = resolveDesignImageUrl(src, view.sessionId);
		if (!url) return null;
		let image = view.imageCache?.get(url);
		if (!image && typeof Image !== 'undefined') {
			image = new Image();
			image.crossOrigin = 'anonymous';
			image.onload = () => view.onImageLoad?.();
			image.src = url;
			view.imageCache?.set(url, image);
		}
		return image?.complete && image.naturalWidth > 0 ? image : null;
	}

	function paintFill(fill: StudioCustomFill, bounds: Box, trace: () => void): void {
		ctx.save();
		trace();
		if (fill.type === 'solid') {
			ctx.fillStyle = fill.color;
			ctx.fill();
		} else if (fill.type === 'image') {
			const image = loadedImage(fill.src);
			if (image) {
				ctx.clip();
				drawImageCover(ctx, image, bounds.x, bounds.y, bounds.width, bounds.height);
			} else {
				ctx.fillStyle = MISSING_IMAGE_COLOR;
				ctx.fill();
			}
		} else if (fill.stops.length > 0 && bounds.width > 0 && bounds.height > 0) {
			ctx.translate(bounds.x, bounds.y);
			ctx.scale(bounds.width, bounds.height);
			ctx.fillStyle = unitGradient(ctx, fill);
			ctx.fill();
		}
		ctx.restore();
	}

	function castShadow(shadow: StudioCustomShadow, angle: number, trace: () => void, rule: CanvasFillRule = 'nonzero'): void {
		const dx = shadow.dx + OUT_OF_SIGHT;
		ctx.save();
		ctx.shadowColor = shadow.color;
		ctx.shadowBlur = shadow.blur * deviceScale;
		ctx.shadowOffsetX = (dx * Math.cos(angle) - shadow.dy * Math.sin(angle)) * deviceScale;
		ctx.shadowOffsetY = (dx * Math.sin(angle) + shadow.dy * Math.cos(angle)) * deviceScale;
		ctx.translate(-OUT_OF_SIGHT, 0);
		trace();
		ctx.fillStyle = '#000000';
		ctx.fill(rule);
		ctx.restore();
	}

	function traceBox(box: Box, radii: Radii, round: boolean): void {
		if (round) traceEllipsePath(ctx, box.x, box.y, box.width, box.height);
		else roundedRectPath(ctx, box.x, box.y, box.width, box.height, radii);
	}

	function grown(box: Box, by: number): Box {
		return { x: box.x - by, y: box.y - by, width: Math.max(0.5, box.width + by * 2), height: Math.max(0.5, box.height + by * 2) };
	}

	function grownRadii(radii: Radii, by: number): Radii {
		const grow = (radius: number) => (radius > 0 ? Math.max(0, radius + by) : 0);
		return Array.isArray(radii) ? (radii.map(grow) as [number, number, number, number]) : grow(radii);
	}

	function paintInnerShadows(shadows: StudioCustomShadow[], bounds: Box, radii: Radii, round: boolean, angle: number): void {
		if (bounds.width <= 0 || bounds.height <= 0) return;
		for (const shadow of shadows) {
			const reach = Math.max(32, shadow.blur * 2 + Math.abs(shadow.dx) + Math.abs(shadow.dy) + 24);
			const around = grown(bounds, reach);
			ctx.save();
			traceBox(bounds, radii, round);
			ctx.clip();
			castShadow(
				shadow,
				angle,
				() => {
					traceBox(grown(bounds, -shadow.spread), grownRadii(radii, -shadow.spread), round);
					ctx.rect(around.x, around.y, around.width, around.height);
				},
				'evenodd'
			);
			ctx.restore();
		}
	}

	function paintText(node: SceneNode, bounds: Box, color: string, modeId: string | null): void {
		const laidOut = model.textLayouts.get(node.id);
		if (!laidOut) return;
		const { lines, fontSize, lineHeight, align } = laidOut;
		const meta = model.customTextMeta?.get(node.id);
		const spare = Math.max(0, bounds.height - lines.length * lineHeight);
		const drop = node.textAlignVertical === 'CENTER' ? spare / 2 : node.textAlignVertical === 'BOTTOM' ? spare : 0;
		const baseline = bounds.y + drop + Math.max(0, lineHeight - fontSize) / 2 + fontSize * BASELINE_DROP;
		const x = align === 'center' ? bounds.x + bounds.width / 2 : align === 'right' ? bounds.x + bounds.width : bounds.x;
		ctx.save();
		if (meta?.textOverflow === 'clip' && bounds.width > 0 && bounds.height > 0) {
			ctx.beginPath();
			ctx.rect(bounds.x, bounds.y, bounds.width, bounds.height);
			ctx.clip();
		}
		setCanvasTextStyle(ctx, graph, node, modeId, meta);
		ctx.fillStyle = color;
		ctx.textBaseline = 'alphabetic';
		ctx.textAlign = align;
		lines.forEach((line, i) => {
			if (line) ctx.fillText(line, x, baseline + i * lineHeight);
		});
		ctx.restore();
	}

	function paintIcon(icon: StudioCustomIcon, bounds: Box): void {
		if (typeof Path2D === 'undefined') return;
		const scale = pathScale(bounds.width, bounds.height);
		ctx.save();
		ctx.translate(bounds.x, bounds.y);
		ctx.scale(scale.x, scale.y);
		ctx.strokeStyle = icon.color;
		ctx.lineWidth = icon.strokeWidth;
		ctx.lineCap = 'round';
		ctx.lineJoin = 'round';
		ctx.stroke(new Path2D(icon.d));
		ctx.restore();
	}

	function paintPath(node: SceneNode, bounds: Box, fills: StudioCustomFill[], stroke: ResolvedStroke | null): void {
		const network = node.vectorNetwork;
		if (!network) return;
		const trace = () => traceVectorNetwork(ctx, bounds.x, bounds.y, network);
		const reach = networkBounds(network);
		const topFill = fills.at(-1);
		if (topFill) paintFill(topFill, { ...reach, x: bounds.x + reach.x, y: bounds.y + reach.y }, trace);
		if (!stroke) return;
		const scale = pathScale(bounds.width, bounds.height);
		trace();
		ctx.strokeStyle = stroke.css;
		ctx.lineWidth = stroke.weight * Math.sqrt(scale.x * scale.y);
		ctx.lineCap = LINE_CAPS[node.strokeCap] ?? 'round';
		ctx.lineJoin = LINE_JOINS[node.strokeJoin] ?? 'round';
		ctx.stroke();
	}

	function paintScreenEdge(bounds: Box): void {
		const shadow = { inner: false, color: 'rgba(0, 0, 0, 0.06)', blur: 12 / view.zoom, dx: 0, dy: 4 / view.zoom, spread: 0 };
		castShadow(shadow, 0, () => traceBox(bounds, 0, false));
		const edge = 1 / view.zoom;
		traceBox(grown(bounds, edge / 2), 0, false);
		ctx.strokeStyle = 'rgba(0, 0, 0, 0.08)';
		ctx.lineWidth = edge;
		ctx.stroke();
	}

	const graph = model.graph;
	const defaultTheme = model.themes[0] || 'light';

	function drawSceneSubtree(node: SceneNode, isScreen: boolean, inheritedTheme: string, inheritedAngle: number, originX: number, originY: number): void {
		if (!node.visible) return;
		const bounds: Box = { x: originX + node.x, y: originY + node.y, width: node.width, height: node.height };
		const nodeTheme = model.frameThemes?.get(node.id) ?? inheritedTheme;
		const modeId = modeIdForThemeName(graph, model.themeOverride ?? nodeTheme);
		const solids = resolveNodeFillsCss(graph, node, modeId);
		const fills = model.customFills.get(node.id) ?? solids.map((color): StudioCustomFill => ({ type: 'solid', color }));
		const stroke = resolveNodeStrokeCss(graph, node, modeId);
		const radii = nodeRadii(node);
		const angle = inheritedAngle + ((node.rotation || 0) * Math.PI) / 180;

		if (isScreen) paintScreenEdge(bounds);
		ctx.save();
		if (node.opacity < 1) ctx.globalAlpha *= node.opacity;
		if (angle !== inheritedAngle) {
			const cx = bounds.x + bounds.width / 2;
			const cy = bounds.y + bounds.height / 2;
			ctx.translate(cx, cy);
			ctx.rotate(angle - inheritedAngle);
			ctx.translate(-cx, -cy);
		}

		const icon = model.customIcons?.get(node.id);
		if (node.type === 'TEXT') {
			paintText(node, bounds, solids.at(-1) ?? UNSET_TEXT_COLOR, modeId);
		} else if (node.type === 'VECTOR') {
			paintPath(node, bounds, fills, stroke);
		} else if (icon) {
			paintIcon(icon, bounds);
		} else {
			const round = node.type === 'ELLIPSE';
			const shadows = isScreen ? [] : nodeShadows(model, node);
			if (fills.length > 0) {
				for (const shadow of shadows.filter((s) => !s.inner)) {
					castShadow(shadow, angle, () => traceBox(grown(bounds, shadow.spread), grownRadii(radii, shadow.spread), round));
				}
			}
			for (const fill of round ? fills.slice(-1) : fills) paintFill(fill, bounds, () => traceBox(bounds, radii, round));
			paintInnerShadows(shadows.filter((s) => s.inner), bounds, radii, round, angle);
			if (stroke && round) {
				traceBox(bounds, radii, round);
				ctx.strokeStyle = stroke.css;
				ctx.lineWidth = stroke.weight;
				ctx.stroke();
			} else if (stroke) {
				strokeNodeBox(ctx, bounds, radii, stroke);
			}
		}

		if (node.clipsContent && node.childIds.length > 0) {
			traceBox(bounds, radii, false);
			ctx.clip();
		}
		for (const childId of node.childIds) {
			const child = graph.getNode(childId);
			if (child) drawSceneSubtree(child, false, nodeTheme, angle, bounds.x, bounds.y);
		}
		ctx.restore();
	}

	for (const screen of graph.getChildren(model.pageId)) {
		drawSceneSubtree(screen, true, defaultTheme, 0, 0, 0);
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
