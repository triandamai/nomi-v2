#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

export const CANONICAL_MODULES = [
	'overview',
	'brand_identity',
	'colours',
	'typography',
	'surfaces',
	'layout',
	'elevation',
	'interactions',
	'structure',
	'motion_design',
	'navigation',
	'icons',
	'page_sections',
];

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

function hexLuminance(hex = '#808080') {
	const clean = String(hex).replace(/^#/, '');
	if (!/^[0-9a-f]{6}$/i.test(clean)) return 0.5;
	const r = Number.parseInt(clean.slice(0, 2), 16) / 255;
	const g = Number.parseInt(clean.slice(2, 4), 16) / 255;
	const b = Number.parseInt(clean.slice(4, 6), 16) / 255;
	return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function normalizeSpecimens(list = []) {
	return list.map((item) => ({
		tag: item.tag || 'p',
		font_family: normalizeGoogleFont(item.fontFamily || item.font_family || 'Inter'),
		font_size: item.fontSize || item.font_size || '16px',
		font_weight: item.fontWeight || item.font_weight || '400',
		line_height: item.lineHeight || item.line_height || '1.5',
		letter_spacing: item.letterSpacing || item.letter_spacing || '0em',
		color: item.color || '#111111',
		sample: sanitizeBrandAndFonts(item.sample || ''),
	}));
}

function buildAsciiWireframe(landmarks = [], topNav = {}) {
	const lines = ['+------------------------------------------------------------------+'];
	const navLinks = topNav.linkCount || 4;
	lines.push(`| [BRAND]            nav(${navLinks} links)                 [CTA]     |`);
	lines.push('+------------------------------------------------------------------+');

	const bodyLandmarks = landmarks.filter((l) => l.tag !== 'header' && l.tag !== 'footer');
	if (bodyLandmarks.length === 0) {
		lines.push('|                       HERO HEADLINE & CTA                        |');
		lines.push('|                  [ 1-col / 2-col product stage ]                 |');
		lines.push('+------------------------------------------------------------------+');
	} else {
		for (const lm of bodyLandmarks.slice(0, 5)) {
			const cols = Math.max(1, Math.min(4, Number(lm.columns) || 1));
			const label = (lm.role || lm.tag || 'section').toUpperCase().slice(0, 18);
			if (cols === 1) {
				lines.push(`|  ${label.padEnd(62)}  |`);
			} else {
				const cellW = Math.floor(60 / cols);
				const cells = Array.from({ length: cols }, (_, i) => `[col ${i + 1}]`.padEnd(cellW)).join(' ');
				lines.push(`|  ${label.padEnd(62)}  |`);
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

function derivePaletteRoles(paletteClusters = []) {
	const findRole = (r, fallback) => paletteClusters.find((c) => c.role === r)?.hex || fallback;
	const ground = findRole('ground', paletteClusters[0]?.hex || '#ffffff');
	const isDark = hexLuminance(ground) < 0.35;
	const surface = findRole('surface', isDark ? '#141519' : '#f5f5f4');
	const ink = findRole('ink', isDark ? '#f5f6f8' : '#111214');
	const muted = findRole('muted', isDark ? '#8a8f98' : '#6b7280');
	const accent = findRole('accent', isDark ? '#5e6ad2' : '#2563eb');
	return { isDark, ground, surface, ink, muted, accent };
}

/**
 * Deterministically synthesize all 13 canonical TasteLabs modules + media from `rawDom`.
 */
export function synthesizeBrandSystem(rawDom = {}, options = {}) {
	const slug = options.slug || 'extracted-reference';
	const archetype = options.archetype || (derivePaletteRoles(rawDom.paletteClusters).isDark ? 'dark-technical' : 'light-editorial');
	const vertical = options.vertical || 'Productivity & SaaS';
	const bestFor = sanitizeBrandAndFonts(options.best_for || rawDom.meta?.description || 'modern web product interfaces');
	const displayTitle = sanitizeBrandAndFonts(titleFromSlug(slug));

	const palette = derivePaletteRoles(rawDom.paletteClusters || []);
	const mode = palette.isDark ? 'dark' : 'light';
	const sheets = rawDom.stylesheetsSummary || {};
	const typo = rawDom.typography || {};
	const nav = rawDom.topNavigation || {};
	const landmarks = rawDom.landmarks || [];
	const buttonProbes = rawDom.buttonProbes || [];
	const icons = rawDom.svgIcons || [];

	const titles = normalizeSpecimens(typo.titles || []);
	const paragraphs = normalizeSpecimens(typo.paragraphs || []);
	const labels = normalizeSpecimens(typo.labels || []);
	const other = normalizeSpecimens(typo.other || []);

	const primaryFont = titles[0]?.font_family || paragraphs[0]?.font_family || 'Inter';
	const bodyFont = paragraphs[0]?.font_family || primaryFont;
	const monoFont = other.find((t) => /mono/i.test(t.font_family))?.font_family
		|| labels.find((t) => /mono/i.test(t.font_family))?.font_family
		|| 'JetBrains Mono';

	const secondarySwatches = (rawDom.paletteClusters || [])
		.filter((c) => ![palette.ground, palette.surface, palette.ink].includes(c.hex))
		.slice(0, 6)
		.map((c) => ({ hex: c.hex, rgba: c.rgba, role: c.role, area_ratio: c.areaRatio || 0 }));

	const maxCols = Math.max(1, ...landmarks.map((l) => Number(l.columns) || 1));
	const wireframe = buildAsciiWireframe(landmarks, nav);
	const hasBackdropBlur = (sheets.backdropFilters || []).length > 0;
	const hasGradients = (sheets.gradients || []).length > 0;

	return {
		schema_version: 1,
		llm_enriched: false,
		overview: {
			slug,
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
			accent_strategy: `Surgical single-hue accent (${palette.accent}) reserved for primary CTAs and active indicators against ${mode} neutral planes.`,
			target_audience: bestFor,
			executive_synthesis: sanitizeBrandAndFonts(
				`A ${mode}-mode ${archetype} design system built on ${palette.ground} ground and ${palette.surface} elevated surfaces, pairing ${primaryFont} display typography with ${bodyFont} body copy.`,
			),
			style_classification: {
				primary: archetype,
				secondary: maxCols >= 3 ? 'bento-grid' : 'editorial-column',
				forensic_evidence: sanitizeBrandAndFonts(
					`${(rawDom.rootVars || []).length} CSS custom properties, ${(sheets.borders || []).length} hairline border tokens, ${(sheets.shadows || []).length} shadow layers, primary headline at ${titles[0]?.font_size || '48px'}.`,
				),
				key_differentiator: sanitizeBrandAndFonts(
					`High-contrast ${mode} surface discipline (${palette.ground} -> ${palette.surface}) with ${hasBackdropBlur ? 'frosted translucent chrome' : 'crisp opaque surface steps'} and ${monoFont} technical metadata.`,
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
			secondary: secondarySwatches,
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
			highlights: {
				display_font: primaryFont,
				body_font: bodyFont,
				mono_font: monoFont,
				open_type_features: typo.openTypeFeatures || [],
			},
			insights: [
				`Display scale opens at ${titles[0]?.font_size || '48px'} in ${primaryFont} with tight tracking (${titles[0]?.letter_spacing || '-0.02em'}).`,
				`Body copy stabilizes at ${paragraphs[0]?.font_size || '16px'} in ${bodyFont} paired with ${monoFont} for technical labels.`,
			],
		},
		surfaces: {
			texture_style: hasBackdropBlur ? 'translucent-frosted-planes' : 'matte-layered-surfaces',
			solid_colors: [palette.ground, palette.surface],
			gradients: (sheets.gradients || []).slice(0, 8),
			highlights: [
				hasGradients ? 'Uses subtle atmospheric radial/linear gradients behind hero focus planes.' : 'Relies on clean stepped neutral planes for surface hierarchy.',
				hasBackdropBlur ? `Header and overlays apply ${(sheets.backdropFilters || [])[0]}.` : 'Surfaces remain crisp and opaque for maximum contrast.',
			],
		},
		layout: {
			classification: maxCols >= 3 ? 'multi-column-bento-and-editorial' : 'focused-vertical-narrative',
			grid: {
				max_columns: maxCols,
				container_max_width: '1280px',
				section_count: landmarks.length,
			},
			breakpoints: (sheets.mediaBreakpoints || ['640px', '768px', '1024px', '1280px']).slice(0, 8),
			section_separation: (sheets.borders || []).length > 0 ? 'hairline-borders-and-surface-steps' : 'whitespace-rhythm',
			layout_template: wireframe,
			visual_annotations: landmarks.slice(0, 6).map((lm, i) => ({
				step: i + 1,
				region: lm.role || lm.tag,
				note: `${lm.layoutMode || 'block'} (${lm.columns || 1} col)`,
			})),
			insights: [
				`Top-to-bottom rhythm organizes ${landmarks.length || 4} distinct bands peaking at ${maxCols} grid columns.`,
			],
		},
		elevation: {
			shadows: (sheets.shadows || []).slice(0, 10),
			borders: (sheets.borders || []).slice(0, 10),
		},
		interactions: {
			buttons: buttonProbes.map((b) => ({
				label: sanitizeBrandAndFonts(b.text),
				role: b.role,
				default: b.defaultStyle,
				hover: b.hoverStyle,
				hover_changes: Object.keys(b.delta || {}),
			})),
			button_group: {
				primary_radius: buttonProbes[0]?.defaultStyle?.borderRadius || '8px',
				primary_padding: buttonProbes[0]?.defaultStyle?.padding || '8px 14px',
				probe_count: buttonProbes.length,
			},
			links: {
				nav_link_count: nav.linkCount || 0,
				hover_feedback: buttonProbes.some((b) => b.delta?.color || b.delta?.backgroundColor)
					? 'Measured hover state shifts color/surface cleanly'
					: 'Subtle opacity/underline hover shift',
			},
		},
		structure: {
			dividers: (sheets.borders || []).slice(0, 6),
		},
		motion_design: {
			global_patterns: (sheets.transitions || []).slice(0, 10),
			animations: (sheets.keyframes || []).slice(0, 10),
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
		},
		icons: {
			count: icons.length,
			groups: icons.reduce((acc, ic) => {
				acc[ic.group || 'ui_icon'] = (acc[ic.group || 'ui_icon'] || 0) + 1;
				return acc;
			}, {}),
			inventory: icons.slice(0, 24),
		},
		page_sections: landmarks.map((lm, index) => ({
			index: index + 1,
			tag: lm.tag || 'section',
			role: lm.role || 'section',
			heading: sanitizeBrandAndFonts(lm.heading || ''),
			copy_summary: sanitizeBrandAndFonts(lm.copySnippet || ''),
			layout_mode: lm.layoutMode || 'block',
			columns: lm.columns || 1,
			bg_color: lm.bgColor || palette.ground,
		})),
		media: {
			website_assets: {
				og_image: rawDom.media?.ogImage || null,
				favicons: rawDom.media?.favicons || [],
				images: (rawDom.media?.images || []).slice(0, 12),
			},
			logos: {
				header_logotype_svg: rawDom.media?.headerLogotypeSvg || null,
			},
		},
	};
}

/**
 * Optionally enrich deterministic synthesis via an OpenAI-compatible endpoint, falling back cleanly on error.
 */
export async function enrichWithLlm(spec, rawDom = {}, screenshots = {}, llmUrl = '') {
	if (!llmUrl) {
		return { ...spec, llm_enriched: false };
	}

	const endpoint = `${String(llmUrl).replace(/\/$/, '')}/v1/chat/completions`;
	const compactSummary = {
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
				'Analyze this anonymized CSSOM summary and return JSON with keys:',
				'{ "executive_synthesis": string, "forensic_evidence": string, "key_differentiator": string, "section_roles": string[] }',
				'Never include brand names or proprietary font names.',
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

	try {
		const controller = new AbortController();
		const timer = setTimeout(() => controller.abort(), 30000);
		const res = await fetch(endpoint, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				model: 'default',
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
		clearTimeout(timer);

		if (!res.ok) {
			return { ...spec, llm_enriched: false };
		}
		const payload = await res.json();
		const rawContent = payload?.choices?.[0]?.message?.content;
		if (!rawContent || typeof rawContent !== 'string') {
			return { ...spec, llm_enriched: false };
		}
		const cleanedJson = rawContent.replace(/^```json\s*|\s*```$/g, '').trim();
		const parsed = JSON.parse(cleanedJson);

		const enriched = structuredClone(spec);
		enriched.llm_enriched = true;
		if (parsed.executive_synthesis) {
			enriched.brand_identity.executive_synthesis = sanitizeBrandAndFonts(parsed.executive_synthesis);
		}
		if (parsed.forensic_evidence) {
			enriched.brand_identity.style_classification.forensic_evidence = sanitizeBrandAndFonts(parsed.forensic_evidence);
		}
		if (parsed.key_differentiator) {
			enriched.brand_identity.style_classification.key_differentiator = sanitizeBrandAndFonts(parsed.key_differentiator);
		}
		if (Array.isArray(parsed.section_roles)) {
			enriched.page_sections = enriched.page_sections.map((sec, idx) => ({
				...sec,
				role: parsed.section_roles[idx] ? sanitizeBrandAndFonts(String(parsed.section_roles[idx])) : sec.role,
			}));
		}
		return enriched;
	} catch {
		return { ...spec, llm_enriched: false };
	}
}

/**
 * Render an anonymized open-font `# Taste Card:` markdown reference from a synthesized spec.
 */
export function renderTasteCardMarkdown(spec) {
	const ov = spec.overview || {};
	const base = spec.colours?.baseline || {};
	const typo = spec.typography?.highlights || {};
	const btn = spec.interactions?.button_group || {};
	const title = sanitizeBrandAndFonts(ov.title || titleFromSlug(ov.slug || 'reference'));
	const bestFor = sanitizeBrandAndFonts(ov.best_for || 'product interfaces');
	const synthesis = sanitizeBrandAndFonts(spec.brand_identity?.executive_synthesis || '');
	const forensic = sanitizeBrandAndFonts(spec.brand_identity?.style_classification?.forensic_evidence || '');
	const differentiator = sanitizeBrandAndFonts(spec.brand_identity?.style_classification?.key_differentiator || '');

	const fonts = [typo.display_font || 'Inter', typo.body_font || 'Inter', typo.mono_font || 'JetBrains Mono']
		.filter((v, i, arr) => arr.indexOf(v) === i);

	const borderStr = spec.elevation?.borders?.[0] || '1px solid rgba(128,128,128,0.14)';
	const shadowStr = spec.elevation?.shadows?.[0] || '0 1px 2px rgba(0,0,0,0.12)';
	const md = [
		`# Taste Card: ${title}`,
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
		`  --taste-sans: '${fonts[0]}', system-ui, -apple-system, sans-serif;`,
		`  --taste-mono: '${typo.mono_font || 'JetBrains Mono'}', monospace;`,
		`  --taste-radius: ${btn.primary_radius || '8px'};`,
		`  --taste-border: ${borderStr};`,
		`  --taste-shadow: ${shadowStr};`,
		'}',
		'```',
		'',
		'## Typography & Open-License Swaps',
		`- **Display:** \`${fonts[0]}\` (${spec.typography?.titles?.[0]?.font_size || '48px'}, weight ${spec.typography?.titles?.[0]?.font_weight || '500'})`,
		`- **Body:** \`${typo.body_font || fonts[0]}\` (${spec.typography?.paragraphs?.[0]?.font_size || '16px'})`,
		`- **Mono:** \`${typo.mono_font || 'JetBrains Mono'}\``,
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
		'- **Avoid:** Never hardcode third-party brand copy, logos, or unswapped proprietary font stacks.',
		'',
	].join('\n');

	// Run line-safe sanitization pass while keeping CSS/code blocks intact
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
		console.error('Usage: node scripts/taste_extract_synth.mjs --raw <raw-dom.json> --out <dir> [--slug <slug>] [--archetype <arch>] [--vertical <vert>] [--best-for <text>] [--llm-url <url>]');
		process.exit(1);
	}
	const rawDom = JSON.parse(fs.readFileSync(path.resolve(String(args.raw)), 'utf8'));
	const outDir = path.resolve(String(args.out));
	fs.mkdirSync(outDir, { recursive: true });

	let spec = synthesizeBrandSystem(rawDom, {
		slug: args.slug ? String(args.slug) : path.basename(outDir),
		archetype: args.archetype ? String(args.archetype) : undefined,
		vertical: args.vertical ? String(args.vertical) : undefined,
		best_for: args['best-for'] ? String(args['best-for']) : undefined,
	});
	if (args['llm-url']) {
		spec = await enrichWithLlm(
			spec,
			rawDom,
			{ hero: path.join(outDir, 'crawl', 'hero.png'), full: path.join(outDir, 'crawl', 'full.jpg') },
			String(args['llm-url']),
		);
	}
	const cardMd = renderTasteCardMarkdown(spec);
	fs.writeFileSync(path.join(outDir, 'brand-system.json'), JSON.stringify(spec, null, 2));
	fs.writeFileSync(path.join(outDir, 'taste-card.md'), cardMd);
	console.log(JSON.stringify({ ok: true, slug: spec.overview.slug, llm_enriched: spec.llm_enriched }));
}
