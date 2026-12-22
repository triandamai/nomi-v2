#!/usr/bin/env node
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { hexToOklab } from './taste_index.mjs';

export const CANONICAL_MODULES_V2 = [
	'profile',
	'overview',
	'brand_identity',
	'colours',
	'typography',
	'surfaces',
	'layout',
	'elevation',
	'interactions',
	'structure',
	'data_display',
	'motion_design',
	'navigation',
	'icons',
	'page_sections',
	'media',
];

export const CANONICAL_MODULES = CANONICAL_MODULES_V2;

const DEFAULT_AGY_BIN = '/Users/marioprasetyo/.local/bin/agy';
const DEFAULT_VISION_MODEL = 'gemini-4-hydrogen-low';

const FONT_SWAPS = [
	[/\b(Linear\s+Display|Linear\s+Text|SF\s+Pro\s+Display|SF\s+Pro\s+Text|SF\s+Pro|San\s+Francisco|Neue\s+Haas\s+Grotesk|Helvetica\s+Neue|Sohne|Söhne|Universal\s+Sans|Systemia|Uber\s+Move|UberMove|CoinbaseDisplay|CoinbaseSans|CoinbaseText)\b/gi, 'Inter'],
	[/\b(ArcadiaDisplay|Arcadia|Cereal|Airbnb\s+Cereal|SoDoSans|SoDo\s+Sans|Roobert|Mona\s+Sans|GitLab\s+Sans|Charlie\s+Display|Saans|Garnett|Texta|Forma\s+DJR\s*Micro|Forma\s+DJR|GT\s+Planar|ES\s+Build)\b/gi, 'Plus Jakarta Sans'],
	[/\b(SpotifyMixUITitle|SpotifyMixUI|CircularSp|Circular\s+Std|Graphik|Styrene\s*[AB]?|Anthropic\s+Sans)\b/gi, 'DM Sans'],
	[/\b(Cal\s+Sans|LamboType|NouvelR|Manuka|Futura|Titillium\s+Web)\b/gi, 'Space Grotesk'],
	[/\b(Editorial\s+New|PP\s+Editorial\s+New|Reckless|Tiempos|Exposure|Anthropic\s+Serif|Copernicus|Canela)\b/gi, 'Newsreader'],
	[/\b(Berkeley\s+Mono|SF\s+Mono|JetBrainsMono|CoinbaseMono)\b/gi, 'JetBrains Mono'],
	[/\b(Geist\s+Mono)\b/gi, 'IBM Plex Mono'],
	[/\b(Geist)\b/gi, 'Inter Tight'],
];

const BRAND_TERMS = [
	'Linear', 'Stripe', 'Vercel', 'Airbnb', 'Spotify', 'Oura', 'Apple', 'Google',
	'Anthropic', 'Claude', 'OpenAI', 'Meta', 'Microsoft', 'Atlassian', 'Square',
	'Starbucks', 'Nike', 'Saint Laurent', 'YSL', 'Ferrari', 'Lamborghini', 'Bugatti',
	'Tesla', 'BMW', 'Renault', 'Uber', 'Netflix', 'Shopify', 'Supabase', 'Figma',
	'Notion', 'Raycast', 'Cursor', 'Revolut', 'Wise', 'Mercury', 'Ramp', 'Coinbase',
	'Kraken', 'PayPal', 'Chase', 'Mastercard', 'Binance', 'NerdWallet', 'GitHub',
	'GitLab', 'Docker', 'HashiCorp', 'MongoDB', 'Databricks', 'Snowflake', 'ClickHouse',
	'PlanetScale', 'PostHog', 'Sentry', 'Mixpanel', 'Algolia', 'Netlify', 'Prisma',
	'Sanity', 'Oracle', 'IBM', 'SAP', 'Deloitte', 'McKinsey', 'Palantir', 'Vodafone',
	'PlayStation', 'SpaceX', 'NVIDIA', 'DJI', 'Pinterest', 'Threads', 'The Verge',
	'WIRED', 'Al Jazeera', 'Suno', 'Midjourney', 'Runway', 'ElevenLabs', 'Perplexity',
	'Mistral', 'Cohere', 'DeepSeek', 'Gemini', 'Hugging Face', 'HuggingFace', 'LangChain',
	'Ollama', 'Replicate', 'Together', 'MiniMax', 'VoltAgent', 'xAI', 'Character.AI',
	'Composio', 'Jobright', 'Lovable', 'OpenCode', 'Basecamp', 'Cal.com', 'Gamma',
	'GitBook', 'Intercom', 'Mintlify', 'Monday', 'Resend', 'Todoist', 'Zapier',
	'Airtable', 'Dribbble', 'Framer', 'Miro', 'Sketch', 'Webflow', 'Bitbucket',
	'CircleCI', 'Expo', 'Jenkins', 'Nuxt', 'Replit', 'Retool', 'Storybook',
	'Superhuman', 'Svelte', 'Tailwind', 'Vite', 'Warp', 'Slack', 'mydealz',
	'Loom', 'Ghost', '1win', 'Dell', 'Nintendo', 'HP', 'Lineto', 'CircularSp',
	'SoDo', 'LamboType', 'NouvelR', 'Apple HIG', 'SwiftUI', 'Remotion', 'getdesign.md',
	'Pickle', 'Tolan', 'Amie', 'Flighty', 'Aesop', 'Resy', 'Sweetgreen', 'Postman',
	'Blank Street', 'Blue Bottle', 'ToastTab', 'Readwise', '1Password', 'Clerk',
	'Attio', 'Granola', 'Turso', 'Upstash', 'Liveblocks', 'Shadcn', 'Inngest', 'Brex',
];

const BANNED_WEEDS = [
	'fills are solid',
	'solid fills only',
	'no gradients',
	'tone-filled placeholder',
	"can't make the photo",
	'cannot make the photo',
	"doesn't draw images",
	'gen_image.py',
	'cannot run yourself',
	'npx hyperframes',
	'data-composition-src',
	'__timelines',
	'fx-runtime.js',
	'editable pptx',
	'swiftui',
	'apple hig',
	'remotion',
];

const OPEN_GOOGLE_FONTS = new Set([
	'inter', 'inter tight', 'plus jakarta sans', 'dm sans', 'instrument sans',
	'space grotesk', 'outfit', 'newsreader', 'fraunces', 'dm serif display',
	'playfair display', 'ibm plex mono', 'jetbrains mono', 'roboto', 'open sans',
	'poppins', 'montserrat', 'source serif 4', 'sora', 'manrope', 'work sans',
	'lato', 'ibm plex sans', 'fira code', 'dm mono', 'lora', 'merriweather',
	'jost', 'syne', 'archivo', 'bricolage grotesque', 'instrument serif',
]);

const PRETTY_FONT_MAP = {
	'ibm plex mono': 'IBM Plex Mono',
	'ibm plex sans': 'IBM Plex Sans',
	'dm sans': 'DM Sans',
	'dm serif display': 'DM Serif Display',
	'dm mono': 'DM Mono',
	'jetbrains mono': 'JetBrains Mono',
	'fira code': 'Fira Code',
};

function escapeRegex(str) {
	return str.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

const BRAND_REGEX = new RegExp(
	`\\b(?:${[...BRAND_TERMS].sort((a, b) => b.length - a.length).map(escapeRegex).join('|')})(?:'s|’s)?\\b`,
	'gi',
);
const URL_REGEX = /https?:\/\/\S+|\b[a-z0-9-]+\.(?:com|app|ai|io|dev|org|net|co|sh|so|do|de)\b/gi;

function swapFonts(text) {
	let out = String(text || '');
	for (const [pat, repl] of FONT_SWAPS) {
		out = out.replace(pat, repl);
	}
	return out;
}

/**
 * Scrub proprietary font names, third-party brand trademarks, URLs, and banned weeds.
 */
export function sanitizeBrandAndFonts(text) {
	let out = swapFonts(String(text || ''));
	out = out.replace(URL_REGEX, 'this reference');
	out = out.replace(BRAND_REGEX, 'this system');
	out = out.replace(/\b(?:the|a|an)\s+this system\b/gi, 'this system');
	out = out.replace(/\bthis system(?:\s+this system)+\b/gi, 'this system');
	out = out.replace(/\b(?:the\s+signature|iconic)\s+this system\s+/gi, 'the signature ');
	out = out.replace(/\bthis system\s+(blue|green|red|orange|yellow|purple|coral|mint|teal|gold|pink|indigo|violet)\b/gi, 'accent $1');
	out = out.replace(/\bthis system\s+(sans|serif|mono|display|text|ui|web|app)\b/gi, '$1');
	out = out.replace(/\bthis system(?:'s|’s)\b/gi, "this system's");
	out = out.replace(/\bof\s+this system\s+design\s+language\b/gi, 'of this design language');
	out = out.replace(/^this system\b/, 'This system');
	for (const weed of BANNED_WEEDS) {
		out = out.replace(new RegExp(escapeRegex(weed), 'gi'), 'clean surfaces');
	}
	return out.replace(/\s+/g, ' ').trim();
}

/**
 * Map a raw CSS font-family stack to an open-license Google Font name.
 */
export function normalizeGoogleFont(rawFamily = '') {
	const first = String(rawFamily || '').split(',')[0].trim().replace(/^['"]|['"]$/g, '');
	const swapped = swapFonts(first);
	const low = swapped.toLowerCase();
	if (OPEN_GOOGLE_FONTS.has(low)) {
		return PRETTY_FONT_MAP[low] || swapped;
	}
	if (/mono|code|console|courier|menlo/i.test(low)) return 'JetBrains Mono';
	if (/serif|editorial|garamond|times|georgia|baskerville|caslon|tiempos|reckless|canela|copernicus|charter/i.test(low)) return 'Newsreader';
	if (/display|grotesk|grotesque|futura|avant|condensed|extended|wide|heavy|title|heading/i.test(low)) {
		return /futura|condensed|tech|auto/i.test(low) ? 'Space Grotesk' : 'Inter Tight';
	}
	if (/rounded|soft|friendly|geometric|circular|cereal|sodo|arcadia/i.test(low)) return 'Plus Jakarta Sans';
	return 'Inter';
}

function cleanText(text, anonymize) {
	const raw = String(text || '').trim();
	return anonymize ? sanitizeBrandAndFonts(raw) : raw;
}

function extractPrimaryFamily(stack = 'Inter') {
	const first = String(stack || 'Inter').split(',')[0].trim().replace(/^['"]|['"]$/g, '');
	return first || 'Inter';
}

function formatFontFamily(rawStack, anonymize) {
	const stack = String(rawStack || 'Inter').trim() || 'Inter';
	if (anonymize) {
		const normalized = normalizeGoogleFont(stack);
		return { font_family: normalized, font_stack: swapFonts(stack) };
	}
	return { font_family: extractPrimaryFamily(stack), font_stack: stack };
}

function hexToRgb(hex = '#808080') {
	let clean = String(hex).trim().replace(/^#/, '');
	if (clean.length === 3) clean = clean.split('').map((c) => c + c).join('');
	if (!/^[0-9a-f]{6}$/i.test(clean)) return null;
	return {
		r: Number.parseInt(clean.slice(0, 2), 16),
		g: Number.parseInt(clean.slice(2, 4), 16),
		b: Number.parseInt(clean.slice(4, 6), 16),
	};
}

function hexLuminance(hex = '#808080') {
	const rgb = hexToRgb(hex);
	if (!rgb) return 0.5;
	return (0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b) / 255;
}

function classifyHueFamily(hex = '#808080') {
	const rgb = hexToRgb(hex);
	if (!rgb) return 'neutral';
	const r = rgb.r / 255;
	const g = rgb.g / 255;
	const b = rgb.b / 255;
	const max = Math.max(r, g, b);
	const min = Math.min(r, g, b);
	const delta = max - min;
	const sat = max === 0 ? 0 : delta / max;
	if (sat < 0.14) return max < 0.25 ? 'charcoal' : max > 0.85 ? 'ivory' : 'neutral';
	let hue = 0;
	if (max === r) hue = ((g - b) / delta) % 6;
	else if (max === g) hue = (b - r) / delta + 2;
	else hue = (r - g) / delta + 4;
	hue = (hue * 60 + 360) % 360;
	if (hue < 20 || hue >= 340) return 'red';
	if (hue < 45) return 'orange';
	if (hue < 70) return 'amber';
	if (hue < 165) return 'green';
	if (hue < 205) return 'teal';
	if (hue < 255) return 'blue';
	if (hue < 295) return 'indigo';
	return 'purple';
}

function normalizeSpecimens(list = [], anonymize = false) {
	return list.map((item) => {
		const rawStack = item.fontFamily || item.font_stack || item.font_family || 'Inter';
		const { font_family, font_stack } = formatFontFamily(rawStack, anonymize);
		return {
			tag: item.tag || 'p',
			font_family,
			font_stack,
			font_size: item.fontSize || item.font_size || '16px',
			font_weight: item.fontWeight || item.font_weight || '400',
			line_height: item.lineHeight || item.line_height || '1.5',
			letter_spacing: item.letterSpacing || item.letter_spacing || '0em',
			color: item.color || '#111111',
			sample: cleanText(item.sample || '', anonymize),
		};
	});
}

function buildAsciiWireframe(landmarks = [], topNav = {}, brandLabel = 'BRAND') {
	const lines = ['+------------------------------------------------------------------+'];
	const navLinks = topNav.linkCount || 4;
	const tag = `[${String(brandLabel).toUpperCase().slice(0, 12)}]`.padEnd(16);
	lines.push(`| ${tag}  nav(${navLinks} links)                 [CTA]          |`);
	lines.push('+------------------------------------------------------------------+');

	const bodyLandmarks = landmarks.filter((l) => l.tag !== 'header' && l.tag !== 'footer');
	if (bodyLandmarks.length === 0) {
		lines.push('|                       HERO HEADLINE & CTA                        |');
		lines.push('|                  [ 1-col / 2-col product stage ]                 |');
		lines.push('+------------------------------------------------------------------+');
	} else {
		for (const lm of bodyLandmarks.slice(0, 6)) {
			const cols = Math.max(1, Math.min(4, Number(lm.columns) || 1));
			const label = (lm.role || lm.tag || 'section').toUpperCase().slice(0, 22);
			lines.push(`|  ${label.padEnd(62)}  |`);
			if (cols > 1) {
				const cellW = Math.floor(60 / cols);
				const cells = Array.from({ length: cols }, (_, i) => `[col ${i + 1}]`.padEnd(cellW)).join(' ');
				lines.push(`|  ${cells.slice(0, 62).padEnd(62)}  |`);
			}
			lines.push('+------------------------------------------------------------------+');
		}
	}
	lines.push('|  FOOTER: [col 1]     [col 2]     [col 3]     [col 4]             |');
	lines.push('+------------------------------------------------------------------+');
	return lines.join('\n');
}

function titleFromSlug(slug = 'reference-system') {
	return slug
		.split('-')
		.filter(Boolean)
		.map((w) => w.charAt(0).toUpperCase() + w.slice(1))
		.join(' ');
}

function deriveRealBrandName(rawDom = {}, slug = 'extracted-reference') {
	const ogSite = String(rawDom.meta?.ogSiteName || '').trim();
	if (ogSite && ogSite.length <= 40) return ogSite;

	const title = String(rawDom.meta?.title || '').trim();
	if (title) {
		const prefix = title.split(/\s[–—|:\-·•]\s/)[0]?.trim();
		if (prefix && prefix.length >= 2 && prefix.length <= 32) {
			return prefix;
		}
	}

	const rawUrl = rawDom.meta?.url || rawDom.meta?.finalUrl;
	if (rawUrl) {
		try {
			const host = new URL(rawUrl).hostname.replace(/^www\./i, '');
			const firstLabel = host.split('.')[0];
			if (firstLabel && !/^\d+$/.test(firstLabel) && firstLabel !== 'localhost') {
				return firstLabel
					.split(/[-_]+/)
					.filter(Boolean)
					.map((w) => w.charAt(0).toUpperCase() + w.slice(1))
					.join(' ');
			}
		} catch {
			// Fall back to slug
		}
	}
	return titleFromSlug(slug);
}

const COLOURFUL = 0.08;
const READABLE = 4.5;

function chroma(hex) {
	const { a, b } = hexToOklab(hex);
	return Math.hypot(a, b);
}

export const isColourful = (hex) => chroma(hex) >= COLOURFUL;

export function contrast(hexA, hexB) {
	const [light, dark] = [hexToOklab(hexA).L ** 3, hexToOklab(hexB).L ** 3].sort((x, y) => y - x);
	return (light + 0.05) / (dark + 0.05);
}

function solidHex(css = '') {
	const rgb = String(css).match(/^rgb\((\d+), (\d+), (\d+)\)$/);
	return rgb ? `#${rgb.slice(1).map((channel) => Number(channel).toString(16).padStart(2, '0')).join('')}` : null;
}

const BROWSER_LINK_BLUE = '#0000ee';

export function derivePaletteRoles(measured = [], buttonProbes = []) {
	const paletteClusters = measured.filter((c) => c.hex?.toLowerCase() !== BROWSER_LINK_BLUE);
	const marked = (role) => paletteClusters.find((c) => c.role === role)?.hex;
	const ground = marked('ground') || paletteClusters[0]?.hex || '#ffffff';
	const isDark = hexLuminance(ground) < 0.35;
	const readable = paletteClusters.filter((c) => c.hex !== ground).sort((x, y) => contrast(y.hex, ground) - contrast(x.hex, ground))[0]?.hex;
	const markedInk = paletteClusters.find((c) => c.role === 'ink' && contrast(c.hex, ground) >= READABLE)?.hex;
	const ink = markedInk || readable || (isDark ? '#ffffff' : '#000000');
	const surface = paletteClusters.find((c) => c.role === 'surface' && !isColourful(c.hex) && contrast(c.hex, ink) >= READABLE)?.hex || ground;
	const quiet = paletteClusters.find((c) => c.role === 'ink' && !isColourful(c.hex) && contrast(c.hex, ground) >= 3 && contrast(c.hex, ground) < contrast(ink, ground) * 0.7);
	const muted = marked('muted') || quiet?.hex || ink;
	const mainButton = buttonProbes.filter((probe) => probe.variant === 'primary_cta').map((probe) => solidHex(probe.defaultStyle?.backgroundColor)).find((hex) => hex && isColourful(hex));
	const markedAccent = marked('accent');
	const strength = (c) => chroma(c.hex) * Math.log2(2 + (c.count || 0));
	const mostColourful = paletteClusters.filter((c) => c.hex !== ground && isColourful(c.hex)).sort((x, y) => strength(y) - strength(x))[0]?.hex;
	const accent = mainButton || (markedAccent && isColourful(markedAccent) ? markedAccent : mostColourful) || ink;
	return { isDark, ground, surface, ink, muted, accent };
}

function findCssAliasesForHex(hex, rootVars = [], colorAliases = []) {
	const target = String(hex || '').toLowerCase();
	if (!target) return [];
	const hits = [];
	for (const v of rootVars) {
		if (String(v.value || '').toLowerCase().includes(target)) hits.push(v.name);
		if (hits.length >= 3) break;
	}
	for (const a of colorAliases) {
		if (String(a.value || '').toLowerCase().includes(target)) hits.push(a.selector);
		if (hits.length >= 5) break;
	}
	return hits;
}

function groupColorsByFamily(swatches = [], rootVars = [], colorAliases = []) {
	const groups = new Map();
	for (const sw of swatches) {
		const hex = String(sw.hex || '').toLowerCase();
		if (!hex) continue;
		const family = classifyHueFamily(hex);
		const entry = {
			hex,
			role: sw.role || 'surface',
			area_ratio: sw.area_ratio ?? sw.areaRatio ?? 0,
			aliases: findCssAliasesForHex(hex, rootVars, colorAliases),
		};
		const existing = groups.get(family) || { family, shades: [] };
		if (!existing.shades.some((s) => s.hex === hex)) existing.shades.push(entry);
		groups.set(family, existing);
	}
	return Array.from(groups.values());
}

function buildBreakpointsStructure(rawBreakpoints = []) {
	const fallback = ['640px', '768px', '1024px', '1280px'];
	const normalized = Array.from(new Set((rawBreakpoints.length ? rawBreakpoints : fallback).map((b) => String(b).trim())));
	const pxValues = normalized
		.map((b) => ({ raw: b, px: Number.parseFloat(b) * (b.endsWith('rem') || b.endsWith('em') ? 16 : 1) }))
		.filter((b) => Number.isFinite(b.px) && b.px > 0)
		.sort((a, b) => a.px - b.px);

	if (pxValues.length === 0) {
		return [
			{ name: 'mobile', range: '< 768px', columns: 4, gutter: '16px' },
			{ name: 'tablet', range: '768px - 1023px', columns: 8, gutter: '20px' },
			{ name: 'desktop', range: '>= 1024px', columns: 12, gutter: '24px' },
		];
	}
	const unique = Array.from(new Map(pxValues.map((b) => [b.raw, b])).values()).slice(0, 6);
	return unique.map((bp, idx) => ({
		name: bp.px < 640 ? 'xs' : bp.px < 768 ? 'mobile' : bp.px < 1024 ? 'tablet' : bp.px < 1280 ? 'desktop' : 'wide',
		range: idx === 0 ? `< ${bp.raw}` : `>= ${bp.raw}`,
		columns: bp.px < 640 ? 4 : bp.px < 1024 ? 8 : 12,
		gutter: bp.px < 768 ? '16px' : '24px',
	}));
}

function labelRadius(radiusStr = '0px') {
	const px = Number.parseFloat(String(radiusStr));
	if (!Number.isFinite(px) || px <= 0) return 'Sharp (0px)';
	if (px >= 999) return 'Pill (full)';
	if (px <= 4) return `Subtle (${px}px)`;
	if (px <= 10) return `Soft (${px}px)`;
	return `Rounded (${px}px)`;
}

function variantDisplayName(variant = 'primary_cta') {
	const map = {
		primary_cta: 'Primary CTA',
		secondary_outlined: 'Secondary Outlined',
		light_secondary: 'Light Secondary',
		filter_chip_selected: 'Filter Chip (Selected)',
		filter_chip_unselected: 'Filter Chip (Default)',
		tertiary_link: 'Tertiary Link',
		icon_button: 'Icon Button',
		nav_cta: 'Navigation CTA',
	};
	return map[variant] || titleFromSlug(String(variant).replace(/_/g, '-'));
}

function buildButtonCards(buttonProbes = [], anonymize = false) {
	return buttonProbes.map((b, idx) => {
		const variant = b.variant || b.role || 'primary_cta';
		const radius = b.defaultStyle?.borderRadius || '8px';
		const deltaKeys = Object.keys(b.delta || {});
		return {
			name: variantDisplayName(variant),
			variant,
			label: cleanText(b.text || `Action ${idx + 1}`, anonymize),
			role: b.role || variant,
			radius_label: labelRadius(radius),
			description: deltaKeys.length > 0
				? `Shifts ${deltaKeys.join(', ')} on hover.`
				: 'Crisp interactive control with restrained state change.',
			sizes_summary: `${b.defaultStyle?.fontSize || '14px'} / ${b.defaultStyle?.padding || '8px 14px'}`,
			default: b.defaultStyle || {},
			hover: b.hoverStyle || {},
			hover_changes: deltaKeys,
		};
	});
}

function buildPageSections(landmarks = [], palette = {}, anonymize = false) {
	return landmarks.map((lm, index) => {
		const hints = Array.isArray(lm.childComponentHints) ? lm.childComponentHints : [];
		const name = cleanText(
			lm.heading || (lm.role === 'navigation' ? 'Top Navigation' : lm.role === 'footer' ? 'Footer' : `Section ${index + 1}`),
			anonymize,
		);
		const components = hints.map((h) => ({
			type: h,
			title: titleFromSlug(h.replace(/_/g, '-')),
			notes: `Detected inside ${lm.tag || 'section'} band`,
		}));
		return {
			index: index + 1,
			name,
			tag: lm.tag || 'section',
			role: lm.role || 'section',
			layout_summary: `${lm.layoutMode || 'block'} layout across ${lm.columns || 1} column${(lm.columns || 1) === 1 ? '' : 's'}`,
			heading: cleanText(lm.heading || '', anonymize),
			subheadline: cleanText(lm.subheadline || '', anonymize),
			copy_summary: cleanText(lm.copySnippet || '', anonymize),
			layout_mode: lm.layoutMode || 'block',
			columns: lm.columns || 1,
			bg_color: lm.bgColor || palette.ground,
			components,
		};
	});
}

function buildStyleRationale({ mode, palette, primaryFont, bodyFont, maxCols, hasBackdropBlur, bordersCount }) {
	return {
		color: `${mode}-mode palette led by ${palette.ground} ground and ${palette.accent} accent`,
		typography: `${primaryFont} display headlines paired with ${bodyFont} body copy`,
		shape: bordersCount > 0 ? 'Defined geometric containers framed with hairline borders' : 'Open surface blocks anchored by whitespace',
		texture: hasBackdropBlur ? 'Frosted translucent chrome over crisp matte content planes' : 'Flat matte surface hierarchy with high legibility',
		layout: maxCols >= 3 ? `Modular ${maxCols}-column grid rhythm` : 'Focused single-to-dual column editorial flow',
	};
}

/**
 * Deterministically synthesize all 16 canonical v2 BrandSystemSpec modules from `rawDom`.
 * Real brand names and exact raw CSS font stacks are preserved by default unless `{ anonymize: true }`.
 */
export function synthesizeBrandSystem(rawDom = {}, options = {}) {
	const anonymize = options.anonymize === true;
	const slug = options.slug || 'extracted-reference';
	const palette = derivePaletteRoles(rawDom.paletteClusters || [], rawDom.buttonProbes || []);
	const mode = palette.isDark ? 'dark' : 'light';
	const archetype = options.archetype || (palette.isDark ? 'dark-technical' : 'light-editorial');
	const vertical = options.vertical || 'Productivity & SaaS';
	const bestFor = cleanText(options.best_for || rawDom.meta?.description || 'modern web product interfaces', anonymize);
	const rawBrandName = deriveRealBrandName(rawDom, slug);
	const brandName = anonymize ? 'This System' : rawBrandName;
	const displayTitle = anonymize ? sanitizeBrandAndFonts(titleFromSlug(slug)) : (rawBrandName || titleFromSlug(slug));

	const sheets = rawDom.stylesheetsSummary || {};
	const typo = rawDom.typography || {};
	const nav = rawDom.topNavigation || {};
	const landmarks = rawDom.landmarks || [];
	const buttonProbes = rawDom.buttonProbes || [];
	const icons = rawDom.svgIcons || [];
	const rootVars = rawDom.rootVars || [];
	const colorAliases = sheets.colorAliases || [];

	const titles = normalizeSpecimens(typo.titles || [], anonymize);
	const paragraphs = normalizeSpecimens(typo.paragraphs || [], anonymize);
	const labels = normalizeSpecimens(typo.labels || [], anonymize);
	const other = normalizeSpecimens(typo.other || [], anonymize);

	const displayPick = titles[0] || paragraphs[0] || formatFontFamily('Inter', anonymize);
	const bodyPick = paragraphs[0] || displayPick;
	const monoPick = other.find((t) => /mono|code|fira|courier|jetbrains|berkeley|sf mono/i.test(t.font_stack || t.font_family))
		|| labels.find((t) => /mono|code|fira|courier|jetbrains|berkeley|sf mono/i.test(t.font_stack || t.font_family))
		|| formatFontFamily(anonymize ? 'JetBrains Mono' : 'JetBrains Mono, monospace', anonymize);
	const serifPick = [...titles, ...paragraphs].find((t) => /serif|newsreader|garamond|georgia|editorial|tiempos|fraunces/i.test(t.font_stack || t.font_family));

	const primaryFont = displayPick.font_family;
	const bodyFont = bodyPick.font_family;
	const monoFont = monoPick.font_family;

	const baselineSwatches = [
		{ hex: palette.ground, role: 'ground', area_ratio: 0.6 },
		{ hex: palette.surface, role: 'surface', area_ratio: 0.2 },
		{ hex: palette.ink, role: 'ink', area_ratio: 0.1 },
		{ hex: palette.muted, role: 'muted', area_ratio: 0.06 },
		{ hex: palette.accent, role: 'accent', area_ratio: 0.04 },
	];
	const secondarySwatches = (rawDom.paletteClusters || [])
		.filter((c) => ![palette.ground, palette.surface, palette.ink].includes(c.hex))
		.slice(0, 8)
		.map((c) => ({ hex: c.hex, rgba: c.rgba, role: c.role, area_ratio: c.areaRatio || 0 }));

	const maxCols = Math.max(1, ...landmarks.map((l) => Number(l.columns) || 1));
	const hasBackdropBlur = (sheets.backdropFilters || []).length > 0;
	const hasGradients = (sheets.gradients || []).length > 0;
	const borders = (sheets.borders || []).slice(0, 12);
	const shadows = (sheets.shadows || []).slice(0, 12);
	const gradients = (sheets.gradients || []).slice(0, 10);
	const wireframe = buildAsciiWireframe(landmarks, nav, anonymize ? 'BRAND' : brandName);

	const rawBreakpoints = (sheets.mediaBreakpoints || ['640px', '768px', '1024px', '1280px']).slice(0, 10);
	const structuredBreakpoints = buildBreakpointsStructure(rawBreakpoints);

	const rationale = buildStyleRationale({
		mode,
		palette,
		primaryFont,
		bodyFont,
		maxCols,
		hasBackdropBlur,
		bordersCount: borders.length,
	});

	const iconGroups = icons.reduce((acc, ic) => {
		const g = ic.group || 'ui_icon';
		acc[g] = (acc[g] || 0) + 1;
		return acc;
	}, {});
	const iconFamilies = Object.entries(iconGroups).map(([group, count]) => ({
		group,
		count,
		style: icons.filter((ic) => (ic.group || 'ui_icon') === group).some((ic) => ic.filled === false) ? 'outlined' : 'filled',
		samples: icons.filter((ic) => (ic.group || 'ui_icon') === group).slice(0, 4).map((ic) => ({
			id: ic.id,
			viewBox: ic.viewBox,
			svg: ic.svg || null,
		})),
	}));

	const motionPatternTags = Array.isArray(rawDom.motionPatterns) ? [...new Set(rawDom.motionPatterns)] : [];
	if ((sheets.keyframes || []).length > 0 && !motionPatternTags.includes('keyframe motion')) {
		motionPatternTags.push('keyframe motion');
	}

	const accordionData = rawDom.accordions || { count: 0, items: [] };
	const dataDisplayTiles = (rawDom.dataDisplayClusters || []).map((cl) => ({
		title: cleanText(cl.title || 'Content Grid', anonymize),
		description: `${cl.count} items across ${cl.columns} columns${cl.hasImage ? ' with media' : ''}${cl.hasBorder ? ', bordered frame' : ''}.`,
		layout: `${cl.columns}-col grid`,
		count: cl.count,
		bg_color: cl.bgColor || palette.surface,
		border_radius: cl.borderRadius || '8px',
		has_image: Boolean(cl.hasImage),
		has_badge: Boolean(cl.hasBadge),
	}));

	const solidCards = baselineSwatches.slice(0, 4).map((s) => ({
		role: s.role,
		hex: s.hex,
		family: classifyHueFamily(s.hex),
		aliases: findCssAliasesForHex(s.hex, rootVars, colorAliases),
	}));
	const gradientCards = gradients.slice(0, 6).map((css, i) => ({
		name: `Gradient ${i + 1}`,
		css,
		usage: 'Background atmospheric surface',
	}));
	const shadowCards = shadows.slice(0, 8).map((css, i) => ({
		level: i + 1,
		name: `Elevation ${i + 1}`,
		css,
	}));
	const borderCards = borders.slice(0, 8).map((css, i) => ({
		name: `Border ${i + 1}`,
		css,
	}));

	const pageSections = buildPageSections(landmarks, palette, anonymize);
	const textureTags = [
		hasBackdropBlur ? 'frosted-glass' : 'matte-solid',
		hasGradients ? 'subtle-gradient' : 'flat-planes',
		borders.length > 0 ? 'hairline-framed' : 'borderless',
	];

	return {
		schema_version: 2,
		llm_enriched: false,
		vision_model: null,
		profile: {
			slug,
			brand_name: brandName,
			title: displayTitle,
			tagline: cleanText(rawDom.meta?.description || '', anonymize).slice(0, 120),
			source_url: anonymize ? null : (rawDom.meta?.url || rawDom.meta?.finalUrl || null),
			page_type_category: 'Web Application & Marketing',
			page_type: 'Landing Page',
			industry: vertical,
			primary_purpose: bestFor,
			main_cta: cleanText(buttonProbes[0]?.text || 'Get started', anonymize),
		},
		overview: {
			slug,
			brand_name: brandName,
			title: displayTitle,
			vertical,
			archetype,
			mode,
			best_for: bestFor,
			captured_at: rawDom.meta?.capturedAt || new Date().toISOString(),
			lang: rawDom.meta?.lang || 'en',
		},
		brand_identity: {
			keywords: [mode, archetype, vertical.toLowerCase(), primaryFont.toLowerCase(), maxCols >= 3 ? 'grid-modular' : 'focused-flow'],
			copy_tone: archetype.includes('editorial') ? 'Measured editorial prose with calm hierarchy' : 'Concise technical utility copy with direct action verbs',
			visual_highlights: [
				`${mode}-mode surface ladder (${palette.ground} -> ${palette.surface})`,
				hasBackdropBlur ? 'Frosted translucent navigation chrome' : 'Crisp opaque layered surfaces',
				`${primaryFont} headline voice at ${titles[0]?.font_size || '48px'}`,
			],
			accent_strategy: `Surgical single-hue accent (${palette.accent}) reserved for primary CTAs and active indicators against ${mode} neutral planes.`,
			target_audience: bestFor,
			executive_synthesis: cleanText(
				`${brandName} presents a ${mode}-mode ${archetype} design system built on ${palette.ground} ground and ${palette.surface} elevated surfaces, pairing ${primaryFont} display typography with ${bodyFont} body copy.`,
				anonymize,
			),
			style_classification: {
				primary: archetype,
				primary_rationale: rationale,
				secondary: maxCols >= 3 ? 'bento-grid' : 'editorial-column',
				secondary_rationale: {
					...rationale,
					layout: maxCols >= 3 ? `Repeated ${maxCols}-column card modules` : 'Linear vertical narrative pacing',
				},
				contemporary_aesthetic: hasBackdropBlur ? 'Precision translucent modern product UI' : 'Crisp flat-modern editorial minimalism',
				forensic_evidence: cleanText(
					`${rootVars.length} CSS custom properties, ${borders.length} hairline border tokens, ${shadows.length} shadow layers, primary headline at ${titles[0]?.font_size || '48px'}.`,
					anonymize,
				),
				key_differentiator: cleanText(
					`High-contrast ${mode} surface discipline (${palette.ground} -> ${palette.surface}) with ${hasBackdropBlur ? 'frosted translucent chrome' : 'crisp opaque surface steps'} and ${monoFont} technical metadata.`,
					anonymize,
				),
			},
		},
		colours: {
			baseline: {
				ground: palette.ground,
				surface: palette.surface,
				ink: palette.ink,
				muted: palette.muted,
				accent: palette.accent,
				mode,
			},
			baseline_families: groupColorsByFamily(baselineSwatches, rootVars, colorAliases),
			secondary: secondarySwatches,
			secondary_families: groupColorsByFamily(secondarySwatches, rootVars, colorAliases),
			insights: [
				`Ground (${palette.ground}) to surface (${palette.surface}) establishes ${mode}-mode elevation without heavy drop shadows.`,
				`Accent (${palette.accent}) stays restrained across primary triggers while ${palette.ink} maintains high-contrast legibility.`,
			],
		},
		typography: {
			titles,
			paragraphs,
			labels,
			other,
			font_faces: (sheets.fontFaces || []).slice(0, 40),
			highlights: {
				display_font: primaryFont,
				display_stack: displayPick.font_stack,
				body_font: bodyFont,
				body_stack: bodyPick.font_stack,
				mono_font: monoFont,
				mono_stack: monoPick.font_stack,
				...(serifPick ? { serif_font: serifPick.font_family, serif_stack: serifPick.font_stack } : {}),
				open_type_features: typo.openTypeFeatures || [],
			},
			insights: [
				`Display scale opens at ${titles[0]?.font_size || '48px'} in ${primaryFont} with tight tracking (${titles[0]?.letter_spacing || '-0.02em'}).`,
				`Body copy stabilizes at ${paragraphs[0]?.font_size || '16px'} in ${bodyFont} paired with ${monoFont} for technical labels.`,
			],
		},
		surfaces: {
			texture_style: hasBackdropBlur ? 'translucent-frosted-planes' : 'matte-layered-surfaces',
			texture_tags: textureTags,
			solid_colors: [palette.ground, palette.surface],
			solid_cards: solidCards,
			gradients,
			gradient_cards: gradientCards,
			highlights: [
				hasGradients ? 'Uses subtle atmospheric radial/linear gradients behind hero focus planes.' : 'Relies on clean stepped neutral planes for surface hierarchy.',
				hasBackdropBlur ? `Header and overlays apply ${(sheets.backdropFilters || [])[0]}.` : 'Surfaces remain crisp and opaque for maximum contrast.',
			],
		},
		layout: {
			classification: maxCols >= 3 ? 'multi-column-bento-and-editorial' : 'focused-vertical-narrative',
			classification_tags: [
				maxCols >= 3 ? 'multi-column' : 'single-column',
				`${maxCols}-col-max`,
				borders.length > 0 ? 'framed-sections' : 'open-sections',
			],
			grid: {
				max_columns: maxCols,
				columns: 12,
				gutter: '24px',
				container_max_width: '1280px',
				section_count: landmarks.length,
			},
			breakpoints: structuredBreakpoints,
			raw_breakpoints: rawBreakpoints,
			section_separation: borders.length > 0 ? 'hairline-borders-and-surface-steps' : 'whitespace-rhythm',
			layout_template: wireframe,
			visual_annotations: landmarks.slice(0, 8).map((lm, i) => ({
				step: i + 1,
				region: lm.role || lm.tag,
				note: `${lm.layoutMode || 'block'} (${lm.columns || 1} col)`,
			})),
			insights: [
				`Top-to-bottom rhythm organizes ${landmarks.length || 4} distinct bands peaking at ${maxCols} grid columns.`,
			],
		},
		elevation: {
			shadows,
			shadow_cards: shadowCards,
			borders,
			border_cards: borderCards,
		},
		interactions: {
			buttons: buildButtonCards(buttonProbes, anonymize),
			button_group: {
				primary_radius: buttonProbes[0]?.defaultStyle?.borderRadius || '8px',
				primary_padding: buttonProbes[0]?.defaultStyle?.padding || '8px 14px',
				spacing: '8px',
				note: buttonProbes.length > 1 ? 'Pairs primary high-contrast trigger with quiet secondary control.' : 'Single primary trigger hierarchy.',
				probe_count: buttonProbes.length,
			},
			links: {
				nav_link_count: nav.linkCount || 0,
				text_decoration: 'none',
				hover_feedback: buttonProbes.some((b) => b.delta?.color || b.delta?.backgroundColor)
					? 'Measured hover state shifts color/surface cleanly'
					: 'Subtle opacity/underline hover shift',
			},
		},
		structure: {
			accordion: {
				present: (accordionData.count || 0) > 0,
				interaction_spec: (accordionData.count || 0) > 0 ? 'Click trigger toggles aria-expanded/details panel disclosure.' : 'None detected on landing page.',
				item_count: accordionData.count || 0,
			},
			dividers: borders.slice(0, 6),
			divider_cards: borders.slice(0, 6).map((css, i) => ({ name: `Divider ${i + 1}`, css })),
		},
		data_display: {
			tiles: dataDisplayTiles,
		},
		motion_design: {
			pattern_tags: motionPatternTags,
			global_patterns: (sheets.transitions || []).slice(0, 12),
			animations: (sheets.keyframes || []).slice(0, 12),
			insights: [
				(sheets.transitions || []).length > 0
					? `Measured ${(sheets.transitions || []).length} CSS transitions (primary duration ${(sheets.transitions[0] || {}).duration || '150ms'}).`
					: 'Uses crisp 150ms–200ms composite micro-transitions.',
			],
		},
		navigation: {
			top_navigation: {
				height: nav.height || 64,
				position: nav.position || 'sticky',
				background: nav.background || palette.ground,
				blur: nav.blur || 'none',
				border_bottom: nav.border_bottom || 'none',
				link_count: nav.linkCount || 0,
				has_search: Boolean(nav.hasSearch),
				has_primary_cta: Boolean(nav.hasPrimaryCta),
			},
			tabs: (rawDom.tabProbes || []).slice(0, 10),
			announcement_bar: rawDom.announcementBar
				? {
					...rawDom.announcementBar,
					text: cleanText(rawDom.announcementBar.text || '', anonymize),
				}
				: null,
		},
		icons: {
			count: icons.length,
			families: iconFamilies,
			groups: iconGroups,
			inventory: icons.slice(0, 32),
		},
		page_sections: pageSections,
		media: {
			website_assets: {
				og_image: rawDom.media?.ogImage || null,
				favicons: rawDom.media?.favicons || [],
				images: (rawDom.media?.images || []).slice(0, 24),
				videos: (rawDom.media?.videos || []).slice(0, 12),
				illustrations: (rawDom.media?.illustrations || []).slice(0, 8),
			},
			logos: {
				header_logotype_svg: rawDom.media?.headerLogotypeSvg || null,
				footer_logotype_svg: rawDom.media?.footerLogotypeSvg || null,
				primary: rawDom.media?.headerLogotypeSvg ? [{ role: 'header_wordmark', svg: rawDom.media.headerLogotypeSvg }] : [],
				secondary: (rawDom.media?.partnerLogos || []).slice(0, 16),
			},
		},
	};
}

/**
 * Optionally enrich synthesis via an OpenAI-compatible endpoint, preserving brands/fonts unless `anonymize: true`.
 */
export async function enrichWithLlm(spec, rawDom = {}, screenshots = {}, llmUrl = '', options = {}) {
	if (!llmUrl) {
		return { ...spec, llm_enriched: false };
	}
	const anonymize = options.anonymize === true;
	const endpoint = `${String(llmUrl).replace(/\/$/, '')}/v1/chat/completions`;
	const compactSummary = {
		brand_name: anonymize ? undefined : spec.overview?.brand_name,
		mode: spec.overview.mode,
		archetype: spec.overview.archetype,
		baseline_colours: spec.colours.baseline,
		fonts: spec.typography.highlights,
		sections: spec.page_sections.map((s) => ({ index: s.index, tag: s.tag, role: s.role, columns: s.columns })),
		keyframes_count: spec.motion_design.animations.length,
		transitions_count: spec.motion_design.global_patterns.length,
	};

	const contentParts = [
		{
			type: 'text',
			text: [
				anonymize
					? 'Analyze this anonymized CSSOM summary and return JSON with keys:'
					: 'Analyze this CSSOM summary preserving the real brand name and exact font names, returning JSON with keys:',
				'{ "executive_synthesis": string, "forensic_evidence": string, "key_differentiator": string, "section_roles": string[] }',
				...(anonymize ? ['Never include brand names or proprietary font names.'] : []),
				JSON.stringify(compactSummary),
			].join('\n'),
		},
	];

	if (screenshots.hero && fs.existsSync(screenshots.hero)) {
		const b64 = fs.readFileSync(screenshots.hero).toString('base64');
		contentParts.push({
			type: 'image_url',
			image_url: { url: `data:image/png;base64,${b64}` },
		});
	}

	const controller = new AbortController();
	const timer = setTimeout(() => controller.abort(), options.timeoutMs || 30000);
	try {
		const res = await fetch(endpoint, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: options.model || 'default',
				temperature: 0.2,
				max_tokens: 700,
				messages: [
					{
						role: 'system',
						content: 'You are a design-systems analyst. Reply with strict JSON only.',
					},
					{
						role: 'user',
						content: contentParts.length === 1 ? contentParts[0].text : contentParts,
					},
				],
			}),
			signal: controller.signal,
		});

		if (!res.ok) return { ...spec, llm_enriched: false };
		const payload = await res.json();
		const rawContent = payload?.choices?.[0]?.message?.content;
		if (!rawContent || typeof rawContent !== 'string') return { ...spec, llm_enriched: false };
		const cleanedJson = rawContent.replace(/^```json\s*|\s*```$/g, '').trim();
		const parsed = JSON.parse(cleanedJson);

		const enriched = structuredClone(spec);
		enriched.llm_enriched = true;
		if (parsed.executive_synthesis) {
			enriched.brand_identity.executive_synthesis = cleanText(parsed.executive_synthesis, anonymize);
		}
		if (parsed.forensic_evidence) {
			enriched.brand_identity.style_classification.forensic_evidence = cleanText(parsed.forensic_evidence, anonymize);
		}
		if (parsed.key_differentiator) {
			enriched.brand_identity.style_classification.key_differentiator = cleanText(parsed.key_differentiator, anonymize);
		}
		if (Array.isArray(parsed.section_roles)) {
			enriched.page_sections = enriched.page_sections.map((sec, idx) => ({
				...sec,
				role: parsed.section_roles[idx] ? cleanText(String(parsed.section_roles[idx]), anonymize) : sec.role,
			}));
		}
		return enriched;
	} catch {
		return { ...spec, llm_enriched: false };
	} finally {
		clearTimeout(timer);
	}
}

const VISION_RATIONALE_SCHEMA = {
	type: 'object',
	properties: {
		color: { type: 'string' },
		typography: { type: 'string' },
		shape: { type: 'string' },
		texture: { type: 'string' },
		layout: { type: 'string' },
	},
	required: ['color', 'typography', 'shape', 'texture', 'layout'],
};

const VISION_OUTPUT_SCHEMA = {
	type: 'object',
	properties: {
		brand_name: { type: 'string' },
		tagline: { type: 'string' },
		page_type_category: { type: 'string' },
		page_type: { type: 'string' },
		industry: { type: 'string' },
		primary_purpose: { type: 'string' },
		main_cta: { type: 'string' },
		keywords: { type: 'array', items: { type: 'string' } },
		copy_tone: { type: 'string' },
		visual_highlights: { type: 'array', items: { type: 'string' } },
		accent_strategy: { type: 'string' },
		target_audience: { type: 'string' },
		executive_synthesis: { type: 'string' },
		style_classification: {
			type: 'object',
			properties: {
				primary: { type: 'string' },
				primary_rationale: VISION_RATIONALE_SCHEMA,
				secondary: { type: 'string' },
				secondary_rationale: VISION_RATIONALE_SCHEMA,
				contemporary_aesthetic: { type: 'string' },
				forensic_evidence: { type: 'string' },
				key_differentiator: { type: 'string' },
			},
		},
		colour_insights: { type: 'array', items: { type: 'string' } },
		typography_insights: { type: 'array', items: { type: 'string' } },
		surface_highlights: { type: 'array', items: { type: 'string' } },
		motion_insights: { type: 'array', items: { type: 'string' } },
		data_display_tiles: {
			type: 'array',
			items: {
				type: 'object',
				properties: {
					title: { type: 'string' },
					description: { type: 'string' },
					layout: { type: 'string' },
				},
			},
		},
		page_sections: {
			type: 'array',
			items: {
				type: 'object',
				properties: {
					name: { type: 'string' },
					layout_summary: { type: 'string' },
					heading: { type: 'string' },
					subheadline: { type: 'string' },
					components: {
						type: 'array',
						items: {
							type: 'object',
							properties: {
								type: { type: 'string' },
								title: { type: 'string' },
								notes: { type: 'string' },
							},
						},
					},
				},
			},
		},
		ascii_wireframe: { type: 'string' },
	},
	required: ['brand_name', 'executive_synthesis', 'style_classification'],
};

function unwrapVisionJson(stdout = '') {
	const trimmed = String(stdout || '').trim();
	if (!trimmed) throw new Error('Empty agy stdout');
	const parsed = JSON.parse(trimmed);
	if (parsed && typeof parsed === 'object') {
		if (parsed.structured_output && typeof parsed.structured_output === 'object') return parsed.structured_output;
		if (typeof parsed.result === 'string') {
			return JSON.parse(parsed.result.replace(/^```json\s*|\s*```$/g, '').trim());
		}
		if (parsed.result && typeof parsed.result === 'object') return parsed.result;
		if (typeof parsed.content === 'string') {
			return JSON.parse(parsed.content.replace(/^```json\s*|\s*```$/g, '').trim());
		}
		if (parsed.executive_synthesis || parsed.style_classification) return parsed;
	}
	throw new Error('Unrecognized agy JSON envelope');
}

function runCommandWithTimeout(cmd, args, timeoutMs) {
	return new Promise((resolve, reject) => {
		const isJs = /\.(?:m?js|cjs)$/i.test(cmd);
		const bin = isJs ? process.execPath : cmd;
		const fullArgs = isJs ? [cmd, ...args] : args;
		const child = spawn(bin, fullArgs, { stdio: ['ignore', 'pipe', 'pipe'] });
		let stdout = '';
		let stderr = '';
		let settled = false;
		const timer = setTimeout(() => {
			if (settled) return;
			settled = true;
			child.kill('SIGTERM');
			reject(new Error(`agy vision timed out after ${timeoutMs}ms`));
		}, timeoutMs);
		child.stdout.on('data', (d) => { stdout += d; });
		child.stderr.on('data', (d) => { stderr += d; });
		child.on('error', (err) => {
			if (settled) return;
			settled = true;
			clearTimeout(timer);
			reject(err);
		});
		child.on('close', (code) => {
			if (settled) return;
			settled = true;
			clearTimeout(timer);
			if (code !== 0) {
				reject(new Error(`agy exited with code ${code}: ${stderr.slice(0, 300)}`));
				return;
			}
			resolve(stdout);
		});
	});
}

function mergeVisionPayload(spec, payload, model, anonymize) {
	const enriched = structuredClone(spec);
	enriched.llm_enriched = true;
	enriched.vision_model = model;
	delete enriched.vision_error;

	const clean = (v) => cleanText(String(v || ''), anonymize);
	const cleanList = (arr) => (Array.isArray(arr) ? arr.filter(Boolean).map(clean) : null);

	if (payload.brand_name && !anonymize) {
		enriched.profile.brand_name = clean(payload.brand_name);
		enriched.overview.brand_name = clean(payload.brand_name);
		enriched.overview.title = clean(payload.brand_name);
		enriched.profile.title = clean(payload.brand_name);
	}
	for (const key of ['tagline', 'page_type_category', 'page_type', 'industry', 'primary_purpose', 'main_cta']) {
		if (payload[key]) enriched.profile[key] = clean(payload[key]);
	}
	if (payload.industry) enriched.overview.vertical = clean(payload.industry);

	const kw = cleanList(payload.keywords);
	if (kw && kw.length) enriched.brand_identity.keywords = kw;
	if (payload.copy_tone) enriched.brand_identity.copy_tone = clean(payload.copy_tone);
	const vh = cleanList(payload.visual_highlights);
	if (vh && vh.length) enriched.brand_identity.visual_highlights = vh;
	if (payload.accent_strategy) enriched.brand_identity.accent_strategy = clean(payload.accent_strategy);
	if (payload.target_audience) enriched.brand_identity.target_audience = clean(payload.target_audience);
	if (payload.executive_synthesis) enriched.brand_identity.executive_synthesis = clean(payload.executive_synthesis);

	if (payload.style_classification && typeof payload.style_classification === 'object') {
		const src = payload.style_classification;
		const dst = enriched.brand_identity.style_classification;
		if (src.primary) dst.primary = clean(src.primary);
		if (src.secondary) dst.secondary = clean(src.secondary);
		if (src.contemporary_aesthetic) dst.contemporary_aesthetic = clean(src.contemporary_aesthetic);
		if (src.forensic_evidence) dst.forensic_evidence = clean(src.forensic_evidence);
		if (src.key_differentiator) dst.key_differentiator = clean(src.key_differentiator);
		for (const rKey of ['primary_rationale', 'secondary_rationale']) {
			if (src[rKey] && typeof src[rKey] === 'object') {
				dst[rKey] = {
					...dst[rKey],
					...Object.fromEntries(Object.entries(src[rKey]).filter(([, v]) => Boolean(v)).map(([k, v]) => [k, clean(v)])),
				};
			}
		}
	}

	const cIns = cleanList(payload.colour_insights);
	if (cIns && cIns.length) enriched.colours.insights = cIns;
	const tIns = cleanList(payload.typography_insights);
	if (tIns && tIns.length) enriched.typography.insights = tIns;
	const sHi = cleanList(payload.surface_highlights);
	if (sHi && sHi.length) enriched.surfaces.highlights = sHi;
	const mIns = cleanList(payload.motion_insights);
	if (mIns && mIns.length) enriched.motion_design.insights = mIns;

	if (Array.isArray(payload.data_display_tiles) && payload.data_display_tiles.length > 0) {
		enriched.data_display.tiles = payload.data_display_tiles.map((tile, i) => ({
			...(enriched.data_display.tiles[i] || {}),
			title: clean(tile.title || `Tile ${i + 1}`),
			description: clean(tile.description || ''),
			layout: clean(tile.layout || 'card'),
		}));
	}

	if (Array.isArray(payload.page_sections) && payload.page_sections.length > 0) {
		enriched.page_sections = payload.page_sections.map((sec, i) => {
			const base = enriched.page_sections[i] || {
				index: i + 1,
				tag: 'section',
				role: 'section',
				layout_mode: 'block',
				columns: 1,
				bg_color: enriched.colours.baseline.ground,
			};
			return {
				...base,
				name: clean(sec.name || base.name || `Section ${i + 1}`),
				layout_summary: clean(sec.layout_summary || base.layout_summary || ''),
				heading: clean(sec.heading ?? base.heading ?? ''),
				subheadline: clean(sec.subheadline ?? base.subheadline ?? ''),
				components: Array.isArray(sec.components)
					? sec.components.map((c) => ({
						type: clean(c.type || 'component'),
						title: clean(c.title || 'Component'),
						notes: clean(c.notes || ''),
					}))
					: base.components || [],
			};
		});
	}

	if (payload.ascii_wireframe && String(payload.ascii_wireframe).includes('+-')) {
		enriched.layout.layout_template = String(payload.ascii_wireframe).trim();
	}
	return enriched;
}

/**
 * Enrich a deterministic v2 BrandSystemSpec using the local `agy` CLI with vision screenshot inspection.
 * Never overwrites measured hex colors, CSS custom properties, font stacks, SVG markup, or source URLs.
 */
export async function enrichWithVisionAgy(spec, rawDom = {}, screenshots = {}, options = {}) {
	const agyBin = options.agyBin || process.env.AGY_BIN || DEFAULT_AGY_BIN;
	const model = options.model || DEFAULT_VISION_MODEL;
	const timeoutMs = options.timeoutMs || 90000;
	const anonymize = options.anonymize === true;

	if (!fs.existsSync(agyBin)) {
		return { ...spec, llm_enriched: false, vision_model: null, vision_error: `agy binary not found: ${agyBin}` };
	}

	const heroExists = screenshots.hero && fs.existsSync(screenshots.hero);
	const fullExists = screenshots.full && fs.existsSync(screenshots.full);
	const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-vision-'));
	const schemaPath = path.join(tmpDir, 'schema.json');

	try {
		fs.writeFileSync(schemaPath, JSON.stringify(VISION_OUTPUT_SCHEMA, null, 2));
		const compactCssom = {
			brand_hint: spec.overview?.brand_name,
			mode: spec.overview?.mode,
			baseline_colours: spec.colours?.baseline,
			fonts: spec.typography?.highlights,
			section_count: spec.page_sections?.length || 0,
			landmarks: (rawDom.landmarks || []).slice(0, 12).map((l) => ({ tag: l.tag, role: l.role, heading: l.heading, columns: l.columns })),
			button_variants: (spec.interactions?.buttons || []).map((b) => ({ name: b.name, label: b.label })),
			motion_patterns: spec.motion_design?.pattern_tags || [],
		};
		const prompt = [
			'Inspect the rendered website screenshots and compact CSSOM summary, then emit strict JSON matching the schema.',
			heroExists ? `Read hero screenshot: ${path.resolve(screenshots.hero)}` : 'No hero screenshot available.',
			fullExists ? `Read full-page screenshot: ${path.resolve(screenshots.full)}` : '',
			anonymize
				? 'Do NOT include brand names or proprietary font names.'
				: 'Preserve the REAL brand name and EXACT measured font family names.',
			'Describe only what is visibly supported by the screenshots and measured tokens. Do not invent hex colors or URLs.',
			`CSSOM Summary:\n${JSON.stringify(compactCssom, null, 2)}`,
		].filter(Boolean).join('\n');

		const stdout = await runCommandWithTimeout(agyBin, [
			'-p', prompt,
			'--output-format', 'json',
			'--json-schema', schemaPath,
			'--mode', 'auto',
			'--dangerously-skip-permissions',
			'--disable-slash-commands',
			'--model', model,
		], timeoutMs);

		const payload = unwrapVisionJson(stdout);
		return mergeVisionPayload(spec, payload, model, anonymize);
	} catch (err) {
		return {
			...spec,
			llm_enriched: false,
			vision_model: null,
			vision_error: err?.message || String(err),
		};
	} finally {
		fs.rmSync(tmpDir, { recursive: true, force: true });
	}
}

/**
 * Render a `# Taste Card:` markdown reference from a synthesized spec.
 * Preserves real brand name and exact font stacks by default; pass `{ anonymize: true }` to scrub.
 */
export function renderTasteCardMarkdown(spec, options = {}) {
	const anonymize = options.anonymize === true;
	const ov = spec.overview || {};
	const base = spec.colours?.baseline || {};
	const typo = spec.typography?.highlights || {};
	const btn = spec.interactions?.button_group || {};
	const displayTitle = anonymize
		? sanitizeBrandAndFonts(ov.title || titleFromSlug(ov.slug || 'reference'))
		: (ov.brand_name || ov.title || titleFromSlug(ov.slug || 'reference'));
	const bestFor = cleanText(ov.best_for || 'product interfaces', anonymize);
	const synthesis = cleanText(spec.brand_identity?.executive_synthesis || '', anonymize);
	const forensic = cleanText(spec.brand_identity?.style_classification?.forensic_evidence || '', anonymize);
	const differentiator = cleanText(spec.brand_identity?.style_classification?.key_differentiator || '', anonymize);

	const rawDisplayFont = typo.display_font || 'Inter';
	const rawBodyFont = typo.body_font || rawDisplayFont;
	const rawMonoFont = typo.mono_font || 'JetBrains Mono';
	const displayFont = anonymize ? normalizeGoogleFont(rawDisplayFont) : rawDisplayFont;
	const bodyFont = anonymize ? normalizeGoogleFont(rawBodyFont) : rawBodyFont;
	const monoFont = anonymize ? normalizeGoogleFont(rawMonoFont) : rawMonoFont;
	const fonts = [displayFont, bodyFont, monoFont].filter((v, i, arr) => arr.indexOf(v) === i);

	const borderStr = spec.elevation?.borders?.[0] || '1px solid rgba(128,128,128,0.14)';
	const shadowStr = spec.elevation?.shadows?.[0] || '0 1px 2px rgba(0,0,0,0.12)';
	const md = [
		`# Taste Card: ${displayTitle}`,
		`- **Category:** ${ov.vertical || 'Productivity & SaaS'} | **Archetype:** ${ov.archetype || 'dark-technical'} | **Mode:** ${ov.mode || 'dark'} | **Fonts:** ${fonts.join(', ')}`,
		`- **Best For:** ${bestFor}`,
		'',
		synthesis,
		'',
		'## Measured Tokens (`:root`)',
		'```css',
		':root {',
		`  --taste-ground: ${base.ground || '#08090a'};`,
		`  --taste-surface: ${base.surface || '#121316'};`,
		`  --taste-ink: ${base.ink || '#f7f8f8'};`,
		`  --taste-muted: ${base.muted || '#8a8f98'};`,
		`  --taste-accent: ${base.accent || '#5e6ad2'};`,
		`  --taste-sans: '${displayFont}', system-ui, -apple-system, sans-serif;`,
		`  --taste-mono: '${monoFont}', monospace;`,
		`  --taste-radius: ${btn.primary_radius || '8px'};`,
		`  --taste-border: ${borderStr};`,
		`  --taste-shadow: ${shadowStr};`,
		'}',
		'```',
		'',
		anonymize ? '## Typography & Open-License Swaps' : '## Typography & Measured Font Stacks',
		`- **Display:** \`${displayFont}\` (${spec.typography?.titles?.[0]?.font_size || '48px'}, weight ${spec.typography?.titles?.[0]?.font_weight || '500'})`,
		`- **Body:** \`${bodyFont}\` (${spec.typography?.paragraphs?.[0]?.font_size || '16px'})`,
		`- **Mono:** \`${monoFont}\``,
		'',
		'## Shapes, Elevation & Motion Signature',
		`- **Forensic Signature:** ${forensic}`,
		`- **Key Differentiator:** ${differentiator}`,
		`- **Navigation:** ${spec.navigation?.top_navigation?.height || 64}px ${spec.navigation?.top_navigation?.position || 'sticky'} bar (blur: ${spec.navigation?.top_navigation?.blur || 'none'}).`,
		`- **Motion:** ${(spec.motion_design?.insights || [])[0] || 'Composite 150ms–200ms micro-transitions.'}`,
		'',
		'## Layout Grammar',
		'```text',
		spec.layout?.layout_template || '+---+\n|   |\n+---+',
		'```',
		'',
		'## Do & Avoid',
		`- **Do:** Keep accent hue (${base.accent || '#5e6ad2'}) surgical on primary CTAs and active indicators.`,
		anonymize
			? '- **Avoid:** Never hardcode third-party brand copy, logos, or unswapped proprietary font stacks.'
			: '- **Avoid:** Do not flatten surface hierarchy or break typographic contrast ratios.',
		'',
	].join('\n');

	if (!anonymize) return md;
	return md
		.split('\n')
		.map((line) => (line.startsWith('  --') || line.startsWith('|') || line.startsWith('+-') || line.startsWith('```') ? swapFonts(line) : sanitizeBrandAndFonts(line)))
		.join('\n');
}

export function parseCliArgs(argv) {
	const args = {};
	for (let i = 0; i < argv.length; i++) {
		const tok = argv[i];
		if (!tok.startsWith('--')) continue;
		const eq = tok.indexOf('=');
		if (eq !== -1) {
			args[tok.slice(2, eq)] = tok.slice(eq + 1);
		} else {
			const k = tok.slice(2);
			const next = argv[i + 1];
			if (next !== undefined && !next.startsWith('--')) {
				args[k] = next;
				i += 1;
			} else {
				args[k] = true;
			}
		}
	}
	return args;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
	const args = parseCliArgs(process.argv.slice(2));
	if (!args.raw || !args.out) {
		console.error('Usage: node scripts/taste_extract_synth.mjs --raw <raw-dom.json> --out <dir> [--slug <slug>] [--archetype <arch>] [--vertical <vert>] [--best-for <text>] [--llm-url <url>] [--vision-agy] [--anonymize]');
		process.exit(1);
	}
	const anonymize = Boolean(args.anonymize);
	const rawDom = JSON.parse(fs.readFileSync(path.resolve(String(args.raw)), 'utf8'));
	const outDir = path.resolve(String(args.out));
	fs.mkdirSync(outDir, { recursive: true });

	let spec = synthesizeBrandSystem(rawDom, {
		slug: args.slug ? String(args.slug) : path.basename(outDir),
		archetype: args.archetype ? String(args.archetype) : undefined,
		vertical: args.vertical ? String(args.vertical) : undefined,
		best_for: args['best-for'] ? String(args['best-for']) : undefined,
		anonymize,
	});
	const screenshots = {
		hero: path.join(outDir, 'crawl', 'hero.png'),
		full: path.join(outDir, 'crawl', 'full.jpg'),
	};
	if (args['vision-agy']) {
		spec = await enrichWithVisionAgy(spec, rawDom, screenshots, {
			model: args.model ? String(args.model) : undefined,
			anonymize,
		});
	} else if (args['llm-url']) {
		spec = await enrichWithLlm(spec, rawDom, screenshots, String(args['llm-url']), { anonymize });
	}
	const cardMd = renderTasteCardMarkdown(spec, { anonymize });
	fs.writeFileSync(path.join(outDir, 'brand-system.json'), JSON.stringify(spec, null, 2));
	fs.writeFileSync(path.join(outDir, 'taste-card.md'), cardMd);
	console.log(JSON.stringify({ ok: true, slug: spec.overview.slug, schema_version: spec.schema_version, llm_enriched: spec.llm_enriched }));
}
