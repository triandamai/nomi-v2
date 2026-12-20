#!/usr/bin/env node
import fs from 'node:fs';
import net from 'node:net';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '..');
const CHROME_MAC_PATH = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';

const PRIVATE_HOST_SUFFIXES = ['.local', '.internal', '.localhost', '.home', '.lan', '.corp'];
const BLOCKED_HOSTNAMES = new Set([
	'localhost',
	'localhost.localdomain',
	'ip6-localhost',
	'ip6-loopback',
	'metadata.google.internal',
	'metadata',
]);

function isPrivateIpv4(ip) {
	const parts = ip.split('.').map((n) => Number(n));
	if (parts.length !== 4 || parts.some((n) => !Number.isInteger(n) || n < 0 || n > 255)) {
		return true;
	}
	const [a, b] = parts;
	if (a === 0 || a === 10 || a === 127) return true;
	if (a === 169 && b === 254) return true;
	if (a === 172 && b >= 16 && b <= 31) return true;
	if (a === 192 && b === 168) return true;
	if (a === 100 && b >= 64 && b <= 127) return true;
	if (a >= 224) return true;
	return false;
}

function isPrivateIpv6(ip) {
	const normalized = ip.toLowerCase().replace(/^\[|\]$/g, '');
	if (normalized === '::1' || normalized === '::') return true;
	if (normalized.startsWith('::ffff:')) {
		return isPrivateIpv4(normalized.slice(7));
	}
	const firstHex = normalized.split(':')[0] || '0';
	const firstWord = Number.parseInt(firstHex, 16);
	if (Number.isNaN(firstWord)) return true;
	// fc00::/7 unique local, fe80::/10 link-local, ff00::/8 multicast
	if ((firstWord & 0xfe00) === 0xfc00) return true;
	if ((firstWord & 0xffc0) === 0xfe80) return true;
	if ((firstWord & 0xff00) === 0xff00) return true;
	return false;
}

const SOCIAL_HREF_RE = /discord|github|twitter|x\.com|linkedin|youtube|instagram|facebook|tiktok|mastodon/i;

export function safeInlineSvg(outerHtml, maxBytes = 4096) {
	if (typeof outerHtml !== 'string') return null;
	const trimmed = outerHtml.trim();
	if (!trimmed || trimmed.length > maxBytes) return null;
	if (!/<svg[\s>]/i.test(trimmed) || !/<\/svg>\s*$/i.test(trimmed)) return null;
	return trimmed;
}

export function isSocialHref(href) {
	if (typeof href !== 'string' || !href.trim()) return false;
	return SOCIAL_HREF_RE.test(href);
}

/**
 * Validate a crawl target URL and block SSRF targets unless `allowLocal` is true.
 */
export function validatePublicUrl(urlStr, { allowLocal = false } = {}) {
	if (typeof urlStr !== 'string' || !urlStr.trim()) {
		return { ok: false, reason: 'URL is empty' };
	}
	let parsed;
	try {
		parsed = new URL(urlStr.trim());
	} catch {
		return { ok: false, reason: `Malformed URL: ${urlStr}` };
	}
	if (parsed.protocol !== 'https:' && parsed.protocol !== 'http:') {
		return { ok: false, reason: `Disallowed protocol: ${parsed.protocol}` };
	}
	const host = parsed.hostname.toLowerCase().replace(/^\[|\]$/g, '');
	if (!host) {
		return { ok: false, reason: 'Missing hostname' };
	}
	if (allowLocal) {
		return { ok: true, url: parsed };
	}
	if (BLOCKED_HOSTNAMES.has(host) || PRIVATE_HOST_SUFFIXES.some((s) => host.endsWith(s))) {
		return { ok: false, reason: `Private or local hostname blocked: ${host}` };
	}
	const ipVersion = net.isIP(host);
	if (ipVersion === 4 && isPrivateIpv4(host)) {
		return { ok: false, reason: `Private IPv4 address blocked: ${host}` };
	}
	if (ipVersion === 6 && isPrivateIpv6(host)) {
		return { ok: false, reason: `Private IPv6 address blocked: ${host}` };
	}
	return { ok: true, url: parsed };
}

const CHALLENGE_SIGNATURES = [
	{ provider: 'cloudflare_turnstile', pattern: /cf-turnstile|challenges\.cloudflare\.com\/turnstile/i },
	{ provider: 'cloudflare_interstitial', pattern: /__cf_chl_|Attention Required!\s*\|\s*Cloudflare|Checking your browser before accessing/i },
	{ provider: 'recaptcha', pattern: /class=["'][^"']*g-recaptcha|www\.google\.com\/recaptcha\/api\.js/i },
	{ provider: 'hcaptcha', pattern: /class=["'][^"']*h-captcha|hcaptcha\.com\/1\/api\.js/i },
	{ provider: 'perimeterx', pattern: /id=["']px-captcha|_pxCaptcha/i },
	{ provider: 'datadome', pattern: /captcha-delivery\.com|geo\.captcha-delivery\.com/i },
];

const CHALLENGE_TITLES = [
	/^just a moment\.{0,3}$/i,
	/^attention required/i,
	/^verify you are human/i,
	/^access denied$/i,
	/^security check$/i,
];

/**
 * Detect bot-wall or CAPTCHA interstitials without ever attempting to solve or bypass them.
 */
export function detectBotChallenge(html = '', title = '') {
	const safeTitle = String(title || '').trim();
	const safeHtml = String(html || '');

	for (const sig of CHALLENGE_SIGNATURES) {
		if (sig.pattern.test(safeHtml)) {
			return {
				blocked: true,
				provider: sig.provider,
				reason: `Detected ${sig.provider} challenge interstitial`,
			};
		}
	}
	for (const titlePat of CHALLENGE_TITLES) {
		if (titlePat.test(safeTitle)) {
			return {
				blocked: true,
				provider: 'bot_interstitial_title',
				reason: `Detected challenge page title: ${safeTitle}`,
			};
		}
	}
	return { blocked: false, provider: null, reason: null };
}

function detectWorktreeMainRoot(repoRoot) {
	try {
		const dotGitPath = path.join(repoRoot, '.git');
		if (!fs.existsSync(dotGitPath) || fs.statSync(dotGitPath).isDirectory()) {
			return null;
		}
		const content = fs.readFileSync(dotGitPath, 'utf8');
		const match = content.match(/^gitdir:\s*(.+)$/im);
		if (!match) return null;
		const gitDir = path.resolve(repoRoot, match[1].trim());
		const marker = `${path.sep}.git${path.sep}worktrees${path.sep}`;
		const idx = gitDir.indexOf(marker);
		if (idx !== -1) {
			return gitDir.slice(0, idx);
		}
	} catch {
		// Ignore worktree inspection failure
	}
	return null;
}

/**
 * Locate Playwright across frontend-new, desk, eval, root, env override, or main checkout and detect Chrome.
 */
export function resolvePlaywright(repoRoot = REPO_ROOT) {
	const candidateBases = [
		path.join(repoRoot, 'frontend-new', 'package.json'),
		path.join(repoRoot, 'desk', 'package.json'),
		path.join(repoRoot, 'eval', 'package.json'),
		path.join(repoRoot, 'package.json'),
	];
	const mainRoot = detectWorktreeMainRoot(repoRoot);
	if (mainRoot) {
		candidateBases.push(
			path.join(mainRoot, 'frontend-new', 'package.json'),
			path.join(mainRoot, 'package.json'),
		);
	}
	const packageNames = ['@playwright/test', 'playwright', 'playwright-core'];
	const chromePath = fs.existsSync(CHROME_MAC_PATH) ? CHROME_MAC_PATH : null;

	const envPath = process.env.PLAYWRIGHT_PATH?.trim();
	if (envPath) {
		try {
			const req = createRequire(import.meta.url);
			const mod = req(envPath);
			const chromium = mod.chromium || mod.default?.chromium;
			if (chromium) {
				return {
					available: true,
					packageName: envPath,
					resolvedFrom: 'env:PLAYWRIGHT_PATH',
					chromium,
					chromePath,
				};
			}
		} catch {
			// Fall back to workspace search
		}
	}

	for (const pkgJsonPath of candidateBases) {
		if (!fs.existsSync(pkgJsonPath)) continue;
		const req = createRequire(pkgJsonPath);
		for (const pkgName of packageNames) {
			try {
				const resolved = req.resolve(pkgName);
				const mod = req(resolved);
				const chromium = mod.chromium || mod.default?.chromium;
				if (chromium) {
					return {
						available: true,
						packageName: pkgName,
						resolvedFrom: pkgJsonPath,
						chromium,
						chromePath,
					};
				}
			} catch {
				// Try next package location
			}
		}
	}

	return {
		available: false,
		packageName: null,
		resolvedFrom: null,
		chromium: null,
		chromePath,
	};
}

function stripCssComments(css) {
	return String(css || '').replace(/\/\*[\s\S]*?\*\//g, '');
}

function extractBalancedBlock(text, openBraceIdx) {
	let depth = 0;
	for (let i = openBraceIdx; i < text.length; i++) {
		const ch = text[i];
		if (ch === '{') depth += 1;
		else if (ch === '}') {
			depth -= 1;
			if (depth === 0) return { body: text.slice(openBraceIdx + 1, i), endIdx: i };
		}
	}
	return null;
}

function parseKeyframeRules(css, out, limit = 40) {
	const re = /@(?:-\w+-)?keyframes\s+([a-zA-Z0-9_-]+)\s*\{/gi;
	let match;
	while ((match = re.exec(css)) && out.size < limit) {
		const name = match[1];
		if (out.has(name)) continue;
		const block = extractBalancedBlock(css, match.index + match[0].length - 1);
		const body = block ? block.body.replace(/\s+/g, ' ').trim() : '';
		out.set(name, {
			name,
			summary: body.slice(0, 140),
			ruleCount: (body.match(/\{/g) || []).length,
		});
	}
}

function parseFontFaceRules(css, out, seen, limit = 40) {
	const re = /@font-face\s*\{([^}]*)\}/gi;
	let match;
	while ((match = re.exec(css)) && out.length < limit) {
		const body = match[1];
		const family = body.match(/font-family\s*:\s*['"]?([^'";}]+)['"]?/i)?.[1]?.trim();
		if (!family) continue;
		const weight = body.match(/font-weight\s*:\s*([^;}\n]+)/i)?.[1]?.trim() || '400';
		const style = body.match(/font-style\s*:\s*([^;}\n]+)/i)?.[1]?.trim() || 'normal';
		const src = body.match(/src\s*:\s*([^;}\n]+)/i)?.[1]?.trim()?.slice(0, 220) || '';
		const key = `${family}|${weight}|${style}`;
		if (seen.has(key)) continue;
		seen.add(key);
		out.push({ family, weight, style, src });
	}
}

function parseColorAliases(css, out, seen, limit = 120) {
	const re = /(\.(?:bg|text)-[a-zA-Z0-9_-]+)\s*\{([^}]*)\}/gi;
	let match;
	while ((match = re.exec(css)) && out.length < limit) {
		const selector = match[1];
		const body = match[2];
		const propMatch = body.match(/(background-color|background|color)\s*:\s*([^;}\n]+)/i);
		if (!propMatch) continue;
		const property = propMatch[1].toLowerCase();
		const value = propMatch[2].trim();
		const key = `${selector}|${property}`;
		if (seen.has(key) || value.length > 100) continue;
		seen.add(key);
		out.push({ selector, property, value });
	}
}

function parseCssValues(css, regex, out, limit) {
	let match;
	while ((match = regex.exec(css)) && out.size < limit) {
		const val = (match[1] || match[0]).trim();
		if (val && val !== 'none' && val.length <= 240) out.add(val);
	}
}

function parseGradientFunctions(css, out, limit = 24) {
	const re = /(?:repeating-)?(?:linear|radial|conic)-gradient\s*\(/gi;
	let match;
	while ((match = re.exec(css)) && out.size < limit) {
		let depth = 0;
		const start = match.index;
		let end = -1;
		for (let i = css.indexOf('(', start); i < css.length; i++) {
			if (css[i] === '(') depth += 1;
			else if (css[i] === ')') {
				depth -= 1;
				if (depth === 0) {
					end = i + 1;
					break;
				}
			}
		}
		if (end !== -1) {
			const val = css.slice(start, end).replace(/\s+/g, ' ').trim();
			if (val.length <= 280) out.add(val);
		}
	}
}

/**
 * Parse a stylesheet string into structured custom properties, aliases, fonts, keyframes, media queries, and effects.
 */
export function parseCssText(cssText = '') {
	const css = stripCssComments(cssText);
	const rootVarMap = new Map();
	const varRe = /(--[a-zA-Z0-9_-]+)\s*:\s*([^;}\n]+)/g;
	let m;
	while ((m = varRe.exec(css)) && rootVarMap.size < 240) {
		const name = m[1].trim();
		const value = m[2].trim();
		if (value && value.length <= 160 && !rootVarMap.has(name)) {
			rootVarMap.set(name, value);
		}
	}

	const colorAliases = [];
	parseColorAliases(css, colorAliases, new Set(), 120);

	const fontFaces = [];
	parseFontFaceRules(css, fontFaces, new Set(), 40);

	const keyframeMap = new Map();
	parseKeyframeRules(css, keyframeMap, 40);

	const mediaBreakpoints = new Set();
	const mediaRe = /@media[^{]+\{/gi;
	while ((m = mediaRe.exec(css)) && mediaBreakpoints.size < 24) {
		const matches = m[0].match(/(?:min|max)-width\s*:\s*(\d+(?:\.\d+)?(?:px|rem|em))/gi) || [];
		for (const raw of matches) {
			const val = raw.split(':')[1]?.trim();
			if (val) mediaBreakpoints.add(val);
		}
	}

	const gradients = new Set();
	parseGradientFunctions(css, gradients, 24);

	const shadows = new Set();
	parseCssValues(css, /box-shadow\s*:\s*([^;}\n]+)/gi, shadows, 24);

	const backdropFilters = new Set();
	parseCssValues(css, /(?:-webkit-)?backdrop-filter\s*:\s*([^;}\n]+)/gi, backdropFilters, 16);

	const borders = new Set();
	const borderRe = /(?:^|[;{\s])border(?:-(?:top|bottom|left|right))?\s*:\s*([^;}\n]+)/gi;
	while ((m = borderRe.exec(css)) && borders.size < 24) {
		const val = m[1].trim();
		if (val && val !== 'none' && !/^0(?:px)?\b/.test(val) && val.length <= 140) {
			borders.add(val);
		}
	}

	const transitions = [];
	const seenTrans = new Set();
	const transRe = /(?:^|[;{\s])(transition|animation)\s*:\s*([^;}\n]+)/gi;
	while ((m = transRe.exec(css)) && transitions.length < 40) {
		const kind = m[1].toLowerCase();
		const raw = m[2].replace(/\s+/g, ' ').trim();
		if (!raw || raw === 'none' || raw.length > 160) continue;
		const key = `${kind}|${raw}`;
		if (seenTrans.has(key)) continue;
		seenTrans.add(key);
		const duration = raw.match(/\d+(?:\.\d+)?(?:ms|s)\b/i)?.[0] || (kind === 'transition' ? '150ms' : '0s');
		const easing = raw.match(/cubic-bezier\([^)]+\)|\bease(?:-in(?:-out)?|-out)?\b|\blinear\b/i)?.[0] || 'ease';
		const property = kind === 'transition' ? raw.split(/\s+/)[0] : raw.split(/\s+/)[0];
		transitions.push({ kind, property, duration, easing, raw });
	}

	return {
		rootVars: Array.from(rootVarMap.entries()).map(([name, value]) => ({ name, value })),
		colorAliases,
		fontFaces,
		keyframes: Array.from(keyframeMap.values()),
		mediaBreakpoints: Array.from(mediaBreakpoints),
		gradients: Array.from(gradients),
		shadows: Array.from(shadows),
		backdropFilters: Array.from(backdropFilters),
		borders: Array.from(borders),
		transitions,
	};
}

function mergeNetworkCssIntoRawDom(rawDom, cssChunks) {
	const mergedVars = new Map();
	for (const v of rawDom.rootVars || []) {
		if (v?.name && v?.value) mergedVars.set(v.name, v.value);
	}
	const sheets = rawDom.stylesheetsSummary || {};
	const aliasMap = new Map((sheets.colorAliases || []).map((a) => [`${a.selector}|${a.property}`, a]));
	const fontFaceMap = new Map((sheets.fontFaces || []).map((f) => [`${f.family}|${f.weight}|${f.style}`, f]));
	const kfMap = new Map((sheets.keyframes || []).map((k) => [k.name, k]));
	const bpSet = new Set(sheets.mediaBreakpoints || []);
	const gradSet = new Set(sheets.gradients || []);
	const shadowSet = new Set(sheets.shadows || []);
	const backdropSet = new Set(sheets.backdropFilters || []);
	const borderSet = new Set(sheets.borders || []);
	const transList = [...(sheets.transitions || [])];
	const transSeen = new Set(transList.map((t) => `${t.kind || 'transition'}|${t.raw || `${t.property}|${t.duration}`}`));

	for (const chunk of cssChunks) {
		const parsed = parseCssText(chunk);
		for (const v of parsed.rootVars) {
			if (!mergedVars.has(v.name) && mergedVars.size < 240) mergedVars.set(v.name, v.value);
		}
		for (const a of parsed.colorAliases) {
			const k = `${a.selector}|${a.property}`;
			if (!aliasMap.has(k) && aliasMap.size < 120) aliasMap.set(k, a);
		}
		for (const f of parsed.fontFaces) {
			const k = `${f.family}|${f.weight}|${f.style}`;
			if (!fontFaceMap.has(k) && fontFaceMap.size < 40) fontFaceMap.set(k, f);
		}
		for (const kf of parsed.keyframes) {
			if (!kfMap.has(kf.name) && kfMap.size < 40) kfMap.set(kf.name, kf);
		}
		for (const bp of parsed.mediaBreakpoints) {
			if (bpSet.size < 24) bpSet.add(bp);
		}
		for (const g of parsed.gradients) {
			if (gradSet.size < 24) gradSet.add(g);
		}
		for (const s of parsed.shadows) {
			if (shadowSet.size < 24) shadowSet.add(s);
		}
		for (const b of parsed.backdropFilters) {
			if (backdropSet.size < 16) backdropSet.add(b);
		}
		for (const b of parsed.borders) {
			if (borderSet.size < 24) borderSet.add(b);
		}
		for (const t of parsed.transitions) {
			const k = `${t.kind}|${t.raw}`;
			if (!transSeen.has(k) && transList.length < 40) {
				transSeen.add(k);
				transList.push(t);
			}
		}
	}

	rawDom.rootVars = Array.from(mergedVars.entries()).map(([name, value]) => ({ name, value }));
	rawDom.stylesheetsSummary = {
		...sheets,
		keyframes: Array.from(kfMap.values()),
		transitions: transList,
		mediaBreakpoints: Array.from(bpSet),
		shadows: Array.from(shadowSet),
		backdropFilters: Array.from(backdropSet),
		gradients: Array.from(gradSet),
		borders: Array.from(borderSet),
		colorAliases: Array.from(aliasMap.values()),
		fontFaces: Array.from(fontFaceMap.values()),
		networkSheetCount: cssChunks.length,
	};
}

function browserExtractDomScript() {
	const rgbToHex = (colorStr) => {
		if (!colorStr) return null;
		const m = colorStr.match(/rgba?\(\s*(\d+)[,\s]+(\d+)[,\s]+(\d+)(?:[,\s/]+([\d.]+))?\s*\)/i);
		if (!m) return null;
		const a = m[4] === undefined ? 1 : Number(m[4]);
		if (a === 0) return null;
		const toHex = (v) => Number(v).toString(16).padStart(2, '0');
		return {
			hex: `#${toHex(m[1])}${toHex(m[2])}${toHex(m[3])}`,
			rgba: `rgba(${m[1]}, ${m[2]}, ${m[3]}, ${a})`,
			alpha: a,
			r: Number(m[1]),
			g: Number(m[2]),
			b: Number(m[3]),
		};
	};

	const rootStyle = getComputedStyle(document.documentElement);
	const rootVars = [];
	for (let i = 0; i < rootStyle.length && rootVars.length < 240; i++) {
		const prop = rootStyle[i];
		if (prop && prop.startsWith('--')) {
			const val = rootStyle.getPropertyValue(prop).trim();
			if (val) rootVars.push({ name: prop, value: val });
		}
	}

	const keyframes = [];
	const mediaBreakpoints = new Set();
	const sheetTransitions = [];
	const sheetShadows = new Set();
	const sheetBackdrops = new Set();
	const sheetGradients = new Set();
	const sheetBorders = new Set();
	const fontFaces = [];
	const fontFaceSeen = new Set();
	const colorAliases = [];
	const colorAliasSeen = new Set();

	for (const sheet of Array.from(document.styleSheets)) {
		let rules;
		try {
			rules = sheet.cssRules;
		} catch {
			continue;
		}
		if (!rules) continue;
		for (const rule of Array.from(rules)) {
			if (rule.type === CSSRule.KEYFRAMES_RULE && keyframes.length < 40) {
				keyframes.push({ name: rule.name, ruleCount: rule.cssRules?.length || 0, summary: (rule.cssText || '').replace(/\s+/g, ' ').slice(0, 140) });
			} else if (rule.type === CSSRule.FONT_FACE_RULE && fontFaces.length < 40) {
				const st = rule.style;
				const family = (st.fontFamily || '').replace(/['"]/g, '').trim();
				const weight = st.fontWeight || '400';
				const style = st.fontStyle || 'normal';
				const key = `${family}|${weight}|${style}`;
				if (family && !fontFaceSeen.has(key)) {
					fontFaceSeen.add(key);
					fontFaces.push({ family, weight, style, src: (st.src || '').slice(0, 220) });
				}
			} else if (rule.type === CSSRule.MEDIA_RULE && rule.conditionText) {
				const matches = rule.conditionText.match(/\d+(?:px|rem|em)/g) || [];
				for (const m of matches) mediaBreakpoints.add(m);
			} else if (rule.type === CSSRule.STYLE_RULE && rule.style) {
				const st = rule.style;
				if (rule.selectorText && /^\.(?:bg|text)-[a-zA-Z0-9_-]+$/.test(rule.selectorText.trim()) && colorAliases.length < 120) {
					const prop = st.backgroundColor ? 'background-color' : st.color ? 'color' : null;
					const val = prop ? st.getPropertyValue(prop).trim() : '';
					const key = `${rule.selectorText.trim()}|${prop}`;
					if (prop && val && !colorAliasSeen.has(key)) {
						colorAliasSeen.add(key);
						colorAliases.push({ selector: rule.selectorText.trim(), property: prop, value: val });
					}
				}
				if (st.transition && st.transition !== 'none' && sheetTransitions.length < 40) {
					sheetTransitions.push({
						kind: 'transition',
						property: st.transitionProperty || 'all',
						duration: st.transitionDuration || '0s',
						easing: st.transitionTimingFunction || 'ease',
						raw: st.transition.slice(0, 160),
					});
				}
				if (st.animation && st.animation !== 'none' && sheetTransitions.length < 40) {
					sheetTransitions.push({
						kind: 'animation',
						property: st.animationName || 'animation',
						duration: st.animationDuration || '0s',
						easing: st.animationTimingFunction || 'ease',
						raw: st.animation.slice(0, 160),
					});
				}
				if (st.boxShadow && st.boxShadow !== 'none' && sheetShadows.size < 24) sheetShadows.add(st.boxShadow);
				if (st.backdropFilter && st.backdropFilter !== 'none' && sheetBackdrops.size < 16) sheetBackdrops.add(st.backdropFilter);
				if (st.backgroundImage && /gradient\(/i.test(st.backgroundImage) && sheetGradients.size < 24) {
					sheetGradients.add(st.backgroundImage);
				}
				if (st.border && !st.border.startsWith('0px') && st.border !== 'none' && sheetBorders.size < 24) {
					sheetBorders.add(st.border);
				}
			}
		}
	}

	const colorStats = new Map();
	const recordColor = (parsed, area, roleHint) => {
		if (!parsed) return;
		const existing = colorStats.get(parsed.hex) || {
			hex: parsed.hex,
			rgba: parsed.rgba,
			count: 0,
			area: 0,
			roleHints: { ground: 0, surface: 0, ink: 0, accent: 0 },
		};
		existing.count += 1;
		existing.area += area;
		if (roleHint) existing.roleHints[roleHint] = (existing.roleHints[roleHint] || 0) + 1;
		colorStats.set(parsed.hex, existing);
	};

	const allEls = Array.from(document.querySelectorAll('body, header, nav, main, section, article, aside, footer, div, h1, h2, h3, p, a, button, span, code')).slice(0, 600);
	const bodyBg = rgbToHex(getComputedStyle(document.body).backgroundColor);
	if (bodyBg) recordColor(bodyBg, window.innerWidth * window.innerHeight, 'ground');

	const openTypeFeatures = new Set();
	const typoBuckets = { titles: [], paragraphs: [], labels: [], other: [] };
	const seenTypoKeys = new Set();

	for (const el of allEls) {
		const rect = el.getBoundingClientRect();
		if (rect.width <= 0 || rect.height <= 0) continue;
		const cs = getComputedStyle(el);
		const area = Math.min(rect.width * rect.height, window.innerWidth * window.innerHeight);

		const bg = rgbToHex(cs.backgroundColor);
		const fg = rgbToHex(cs.color);
		if (bg) {
			const hint = area > 200000 ? 'ground' : area > 8000 ? 'surface' : 'accent';
			recordColor(bg, area, hint);
		}
		if (fg) recordColor(fg, Math.min(area * 0.2, 10000), 'ink');
		if (cs.boxShadow && cs.boxShadow !== 'none' && sheetShadows.size < 25) sheetShadows.add(cs.boxShadow);
		if (cs.backdropFilter && cs.backdropFilter !== 'none' && sheetBackdrops.size < 15) sheetBackdrops.add(cs.backdropFilter);
		if (cs.backgroundImage && /gradient\(/i.test(cs.backgroundImage) && sheetGradients.size < 20) sheetGradients.add(cs.backgroundImage);
		if (cs.borderBottomWidth && cs.borderBottomWidth !== '0px' && cs.borderBottomStyle !== 'none' && sheetBorders.size < 25) {
			sheetBorders.add(`${cs.borderBottomWidth} ${cs.borderBottomStyle} ${cs.borderBottomColor}`);
		}
		if (cs.fontFeatureSettings && cs.fontFeatureSettings !== 'normal') {
			for (const tok of cs.fontFeatureSettings.split(',')) {
				const cleaned = tok.trim().replace(/['"]/g, '').split(/\s+/)[0];
				if (cleaned) openTypeFeatures.add(cleaned);
			}
		}

		const tag = el.tagName.toLowerCase();
		const text = (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 80);
		if (!text) continue;
		const sizePx = Number.parseFloat(cs.fontSize) || 16;
		const key = `${tag}|${cs.fontFamily}|${cs.fontSize}|${cs.fontWeight}`;
		if (seenTypoKeys.has(key)) continue;
		seenTypoKeys.add(key);

		const specimen = {
			tag,
			fontFamily: cs.fontFamily,
			fontSize: cs.fontSize,
			fontWeight: cs.fontWeight,
			lineHeight: cs.lineHeight,
			letterSpacing: cs.letterSpacing,
			color: fg ? fg.hex : cs.color,
			sample: text,
		};

		if (['h1', 'h2', 'h3', 'h4'].includes(tag) || sizePx >= 24) {
			if (typoBuckets.titles.length < 10) typoBuckets.titles.push(specimen);
		} else if (tag === 'p' || (sizePx >= 14 && text.length >= 25)) {
			if (typoBuckets.paragraphs.length < 8) typoBuckets.paragraphs.push(specimen);
		} else if (['button', 'label', 'a', 'span'].includes(tag) && sizePx <= 14) {
			if (typoBuckets.labels.length < 10) typoBuckets.labels.push(specimen);
		} else if (typoBuckets.other.length < 8) {
			typoBuckets.other.push(specimen);
		}
	}

	const totalArea = Array.from(colorStats.values()).reduce((sum, c) => sum + c.area, 0) || 1;
	const paletteClusters = Array.from(colorStats.values())
		.sort((a, b) => b.area + b.count * 2500 - (a.area + a.count * 2500))
		.slice(0, 12)
		.map((c, idx) => {
			let role = 'surface';
			if (idx === 0 || (bodyBg && c.hex === bodyBg.hex)) role = 'ground';
			else if (c.roleHints.ink >= c.roleHints.surface && c.roleHints.ink >= c.roleHints.accent) role = 'ink';
			else if (c.roleHints.accent > c.roleHints.surface) role = 'accent';
			return {
				hex: c.hex,
				rgba: c.rgba,
				count: c.count,
				role,
				areaRatio: Number((c.area / totalArea).toFixed(4)),
			};
		});

	const navEl = document.querySelector('header, nav');
	const navCs = navEl ? getComputedStyle(navEl) : null;
	const navRect = navEl ? navEl.getBoundingClientRect() : null;
	const topNavigation = {
		height: navRect ? Math.round(navRect.height) : 64,
		position: navCs ? navCs.position : 'static',
		background: navCs ? navCs.backgroundColor : 'transparent',
		blur: navCs && navCs.backdropFilter !== 'none' ? navCs.backdropFilter : 'none',
		border_bottom: navCs ? `${navCs.borderBottomWidth} ${navCs.borderBottomStyle} ${navCs.borderBottomColor}` : 'none',
		linkCount: navEl ? navEl.querySelectorAll('a').length : 0,
		hasSearch: Boolean(navEl && navEl.querySelector('input[type="search"], [role="search"]')),
		hasPrimaryCta: Boolean(navEl && navEl.querySelector('button, a[class*="btn"], a[class*="cta"]')),
	};

	const socialHrefRe = /discord|github|twitter|x\.com|linkedin|youtube|instagram|facebook|tiktok|mastodon/i;
	const keepCompleteSvg = (html, maxBytes) => {
		if (typeof html !== 'string') return null;
		const trimmed = html.trim();
		if (!trimmed || trimmed.length > maxBytes) return null;
		if (!/<svg[\s>]/i.test(trimmed) || !/<\/svg>\s*$/i.test(trimmed)) return null;
		return trimmed;
	};
	const svgSeen = new Set();
	const svgIcons = [];
	const illustrations = [];
	for (const svg of Array.from(document.querySelectorAll('svg'))) {
		const r = svg.getBoundingClientRect();
		if (r.width === 0 || r.height === 0) continue;
		const paths = svg.querySelectorAll('path, circle, rect, line, polygon, polyline').length;
		const vb = svg.getAttribute('viewBox') || `0 0 ${Math.round(r.width)} ${Math.round(r.height)}`;
		if (r.width > 160 || r.height > 160) {
			if (illustrations.length < 8) {
				illustrations.push({
					viewBox: vb,
					width: Math.round(r.width),
					height: Math.round(r.height),
					pathCount: paths,
					svg: keepCompleteSvg(svg.outerHTML, 4096),
				});
			}
			continue;
		}
		if (svgIcons.length >= 32) continue;
		const hash = `${vb}|${paths}|${(svg.innerHTML || '').slice(0, 64)}`;
		if (svgSeen.has(hash)) continue;
		svgSeen.add(hash);
		const inNav = Boolean(svg.closest('header, nav'));
		const inFooter = Boolean(svg.closest('footer'));
		const parentHref = svg.closest('a')?.getAttribute('href') || '';
		const isSocial = socialHrefRe.test(parentHref);
		const strokeAttr = svg.getAttribute('stroke') || svg.querySelector('[stroke]')?.getAttribute('stroke') || '';
		const fillAttr = svg.getAttribute('fill') || '';
		const filled = fillAttr && fillAttr !== 'none' ? true : !(strokeAttr && strokeAttr !== 'none');
		const group = isSocial ? 'social' : inNav ? 'navigation' : (r.width <= 28 || inFooter) ? 'ui_icon' : 'illustration_mark';
		svgIcons.push({
			id: `svg-${svgIcons.length + 1}`,
			group,
			viewBox: vb,
			width: Math.round(r.width),
			height: Math.round(r.height),
			pathCount: paths,
			filled,
			svg: keepCompleteSvg(svg.outerHTML, 4096),
			hash,
		});
	}

	const announcementEl = (() => {
		const navTop = navRect ? navRect.top : 0;
		const candidates = Array.from(document.querySelectorAll('body > div, body > aside, body > a, header > div'));
		for (const el of candidates) {
			if (el === navEl) continue;
			const r = el.getBoundingClientRect();
			if (r.height < 20 || r.height > 56 || r.width < window.innerWidth * 0.6) continue;
			if (r.top > Math.max(navTop, 40)) continue;
			const text = (el.textContent || '').trim().replace(/\s+/g, ' ');
			if (!text || text.length > 140) continue;
			const cs = getComputedStyle(el);
			const bg = rgbToHex(cs.backgroundColor);
			const fg = rgbToHex(cs.color);
			if (bg && bodyBg && bg.hex === bodyBg.hex && !el.getAttribute('role')) continue;
			return {
				text,
				backgroundColor: bg ? bg.hex : cs.backgroundColor,
				color: fg ? fg.hex : cs.color,
				height: Math.round(r.height),
			};
		}
		return null;
	})();

	const accordionEls = Array.from(document.querySelectorAll('details, [aria-expanded]'));
	const accordions = {
		count: accordionEls.length,
		items: accordionEls.slice(0, 8).map((el) => ({
			trigger: (el.querySelector('summary')?.textContent || el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 80),
			expanded: el.tagName.toLowerCase() === 'details' ? el.hasAttribute('open') : el.getAttribute('aria-expanded') === 'true',
		})),
	};

	const dataDisplayClusters = [];
	const seenClusterNodes = new Set();
	for (const parent of Array.from(document.querySelectorAll('main div, main section, section ul, section div')).slice(0, 260)) {
		if (dataDisplayClusters.length >= 8) break;
		const children = Array.from(parent.children).filter((c) => {
			const r = c.getBoundingClientRect();
			return r.width >= 140 && r.height >= 80;
		});
		if (children.length < 3) continue;
		const firstTag = children[0].tagName;
		if (children.filter((c) => c.tagName === firstTag).length < 3) continue;
		const parentKey = children.map((c) => c.tagName).join(',');
		if (seenClusterNodes.has(parent) || seenClusterNodes.has(parentKey + children.length)) continue;
		const sample = children[0];
		const heading = sample.querySelector('h2, h3, h4, strong')?.textContent?.trim()?.replace(/\s+/g, ' ')?.slice(0, 60) || '';
		const hasImage = Boolean(sample.querySelector('img, video, picture'));
		const sampleCs = getComputedStyle(sample);
		const hasBorder = sampleCs.borderWidth !== '0px' && sampleCs.borderStyle !== 'none';
		if (!heading && !hasImage && !hasBorder) continue;
		seenClusterNodes.add(parent);
		seenClusterNodes.add(parentKey + children.length);
		const parentCs = getComputedStyle(parent);
		const cols = parentCs.display.includes('grid') && parentCs.gridTemplateColumns !== 'none'
			? parentCs.gridTemplateColumns.trim().split(/\s+/).length
			: Math.min(children.length, 4);
		const bgParsed = rgbToHex(sampleCs.backgroundColor);
		dataDisplayClusters.push({
			title: parent.closest('section')?.querySelector('h2, h3')?.textContent?.trim()?.slice(0, 60) || heading || 'Card cluster',
			count: children.length,
			columns: cols,
			hasImage,
			hasBorder,
			hasBadge: Boolean(sample.querySelector('[class*="badge"], [class*="tag"], [class*="pill"]')),
			sampleHeading: heading,
			bgColor: bgParsed ? bgParsed.hex : sampleCs.backgroundColor,
			borderRadius: sampleCs.borderRadius || '0px',
		});
	}

	const landmarks = [];
	const landmarkEls = document.querySelectorAll('header, main > section, section, footer');
	for (const el of Array.from(landmarkEls).slice(0, 18)) {
		const r = el.getBoundingClientRect();
		if (r.height < 24) continue;
		const cs = getComputedStyle(el);
		const headingEl = el.querySelector('h1, h2, h3');
		const heading = headingEl ? headingEl.textContent.trim().replace(/\s+/g, ' ').slice(0, 80) : '';
		const subEl = el.querySelector('p');
		const subheadline = subEl ? subEl.textContent.trim().replace(/\s+/g, ' ').slice(0, 140) : '';
		const copySnippet = (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 160);
		let columns = 1;
		if (cs.display.includes('grid') && cs.gridTemplateColumns && cs.gridTemplateColumns !== 'none') {
			columns = cs.gridTemplateColumns.trim().split(/\s+/).length;
		} else if (cs.display.includes('flex')) {
			columns = Math.min(Math.max(el.children.length, 1), 6);
		}
		const tag = el.tagName.toLowerCase();
		const role = tag === 'header' ? 'navigation' : tag === 'footer' ? 'footer' : landmarks.length <= 1 ? 'hero' : 'section';
		const bgParsed = rgbToHex(cs.backgroundColor);
		const childComponentHints = [];
		if (el.querySelector('video')) childComponentHints.push('video');
		if (el.querySelector('article, [class*="card"]')) childComponentHints.push('card');
		if (el.querySelector('details, [aria-expanded]')) childComponentHints.push('accordion');
		if (el.querySelector('[class*="carousel"], [class*="slider"], [class*="swiper"]')) childComponentHints.push('carousel');
		const smallMediaCount = el.querySelectorAll('img, svg').length;
		if (smallMediaCount >= 4 && !el.querySelector('h1')) childComponentHints.push('logo_strip');
		if (el.querySelector('button, a[class*="btn"], a[class*="cta"]')) childComponentHints.push('button');
		if (el.querySelector('img, picture')) childComponentHints.push('image');
		if (Array.from(el.querySelectorAll('svg')).some((s) => s.getBoundingClientRect().width > 120)) childComponentHints.push('illustration');
		if (el.querySelector('hr')) childComponentHints.push('divider');
		if (el.querySelector('svg')) childComponentHints.push('icon');
		landmarks.push({
			tag,
			role,
			heading,
			subheadline,
			copySnippet,
			rect: { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) },
			layoutMode: cs.display,
			columns,
			bgColor: bgParsed ? bgParsed.hex : cs.backgroundColor,
			childComponentHints,
		});
	}

	const favicons = Array.from(document.querySelectorAll('link[rel*="icon"]'))
		.map((l) => l.href)
		.filter(Boolean)
		.slice(0, 6);
	const ogMeta = document.querySelector('meta[property="og:image"]');
	const ogSiteMeta = document.querySelector('meta[property="og:site_name"]');
	const pickBrandSvg = (container) => {
		if (!container) return null;
		const svgs = Array.from(container.querySelectorAll('svg')).filter((svg) => {
			const r = svg.getBoundingClientRect();
			if (r.width < 12 || r.height < 12) return false;
			const href = svg.closest('a')?.getAttribute('href') || '';
			return !socialHrefRe.test(href);
		});
		const preferred = svgs.find((svg) => {
			const anchor = svg.closest('a');
			const href = anchor?.getAttribute('href') || '';
			const meta = [
				svg.getAttribute('class') || '',
				svg.getAttribute('aria-label') || '',
				anchor?.getAttribute('class') || '',
				anchor?.getAttribute('aria-label') || '',
			].join(' ');
			return href === '/' || /logo|home|brand/i.test(meta);
		});
		return preferred || svgs[0] || null;
	};
	const headerSvgEl = pickBrandSvg(navEl);
	const footerEl = document.querySelector('footer');
	const footerSvgEl = pickBrandSvg(footerEl);
	const images = Array.from(document.querySelectorAll('img'))
		.slice(0, 24)
		.map((img) => ({
			src: img.currentSrc || img.src,
			alt: img.alt || '',
			width: img.naturalWidth || Math.round(img.getBoundingClientRect().width),
			height: img.naturalHeight || Math.round(img.getBoundingClientRect().height),
		}))
		.filter((im) => im.src);

	const videos = Array.from(document.querySelectorAll('video'))
		.slice(0, 12)
		.map((v) => ({
			src: v.currentSrc || v.src || v.querySelector('source')?.src || '',
			poster: v.poster || null,
		}))
		.filter((v) => v.src || v.poster);

	const partnerLogos = [];
	const partnerSeen = new Set();
	for (const sec of Array.from(document.querySelectorAll('section, div')).slice(0, 220)) {
		if (partnerLogos.length >= 16) break;
		const imgs = Array.from(sec.querySelectorAll(':scope > img, :scope > a > img, :scope > div > img, :scope > span > img'));
		if (imgs.length < 4) continue;
		const smallLogos = imgs.filter((img) => {
			const r = img.getBoundingClientRect();
			return r.width > 0 && r.width <= 180 && r.height > 0 && r.height <= 80;
		});
		if (smallLogos.length < 4) continue;
		for (const img of smallLogos) {
			const src = img.currentSrc || img.src;
			if (!src || partnerSeen.has(src)) continue;
			partnerSeen.add(src);
			partnerLogos.push({ alt: img.alt || '', src });
			if (partnerLogos.length >= 16) break;
		}
	}

	const motionPatterns = [];
	if (keyframes.some((k) => /marquee|scroll|ticker/i.test(k.name)) || document.querySelector('[class*="marquee"]')) motionPatterns.push('marquee');
	if (navCs && (navCs.position === 'sticky' || navCs.position === 'fixed')) motionPatterns.push('sticky header');
	if (accordions.count > 0) motionPatterns.push('accordion');
	if (document.querySelector('[class*="carousel"], [class*="slider"], [class*="swiper"]')) motionPatterns.push('carousel');
	if (videos.length > 0) motionPatterns.push('video background');
	if (document.querySelector('[role="tab"]')) motionPatterns.push('tab switching');

	return {
		meta: {
			url: window.location.href,
			finalUrl: window.location.href,
			ogSiteName: ogSiteMeta ? ogSiteMeta.getAttribute('content') : null,
			title: document.title || '',
			description: document.querySelector('meta[name="description"]')?.getAttribute('content') || '',
			lang: document.documentElement.lang || 'en',
			capturedAt: new Date().toISOString(),
			viewport: { width: window.innerWidth, height: window.innerHeight },
		},
		rootVars,
		stylesheetsSummary: {
			keyframes,
			transitions: sheetTransitions,
			mediaBreakpoints: Array.from(mediaBreakpoints),
			shadows: Array.from(sheetShadows),
			backdropFilters: Array.from(sheetBackdrops),
			gradients: Array.from(sheetGradients),
			borders: Array.from(sheetBorders),
			colorAliases,
			fontFaces,
			networkSheetCount: 0,
		},
		paletteClusters,
		typography: {
			...typoBuckets,
			openTypeFeatures: Array.from(openTypeFeatures),
		},
		topNavigation,
		announcementBar: announcementEl,
		accordions,
		dataDisplayClusters,
		motionPatterns,
		svgIcons,
		landmarks,
		media: {
			favicons,
			ogImage: ogMeta ? ogMeta.getAttribute('content') : null,
			headerLogotypeSvg: headerSvgEl ? keepCompleteSvg(headerSvgEl.outerHTML, 8192) : null,
			footerLogotypeSvg: footerSvgEl ? keepCompleteSvg(footerSvgEl.outerHTML, 8192) : null,
			images,
			videos,
			illustrations,
			partnerLogos,
		},
	};
}

async function dismissCookieBanners(page) {
	const bannerSelectors = '[id*="cookie" i], [class*="cookie" i], [id*="onetrust" i], [id*="CybotCookiebot" i], [class*="consent" i], [role="dialog"]';
	const buttonPattern = /^(?:accept all|accept|reject all|got it|dismiss|i understand|allow all)$/i;
	try {
		const containers = page.locator(bannerSelectors);
		const containerCount = Math.min(await containers.count(), 8);
		for (let i = 0; i < containerCount; i++) {
			const container = containers.nth(i);
			if (!(await container.isVisible().catch(() => false))) continue;
			const buttons = container.locator('button, a[role="button"]');
			const btnCount = Math.min(await buttons.count(), 8);
			for (let j = 0; j < btnCount; j++) {
				const btn = buttons.nth(j);
				const label = (await btn.innerText().catch(() => '')).trim().replace(/\s+/g, ' ');
				if (buttonPattern.test(label)) {
					await btn.click({ timeout: 1200 }).catch(() => {});
					await page.waitForTimeout(250);
					break;
				}
			}
		}
		await page.evaluate(() => {
			const nodes = document.querySelectorAll('[id*="cookie" i], [class*="cookie" i], [id*="onetrust" i], [id*="CybotCookiebot" i], [class*="consent-banner" i], [class*="cookie-banner" i]');
			for (const el of Array.from(nodes)) {
				const cs = getComputedStyle(el);
				if (cs.position !== 'fixed' && cs.position !== 'sticky') continue;
				const r = el.getBoundingClientRect();
				if (r.height > 0 && r.height < window.innerHeight * 0.55) {
					el.style.setProperty('display', 'none', 'important');
				}
			}
		});
	} catch {
		// Non-destructive dismissal is best-effort
	}
}

function classifyButtonVariant(info) {
	const { inHeader, isChip, isSelected, hasBg, hasBorder, isIconOnly, text } = info;
	if (isIconOnly) return 'icon_button';
	if (isChip) return isSelected ? 'filter_chip_selected' : 'filter_chip_unselected';
	if (inHeader && (hasBg || /sign|get started|start|try|book|demo|contact|login/i.test(text))) return 'nav_cta';
	if (!hasBg && !hasBorder) return 'tertiary_link';
	if (!hasBg && hasBorder) return 'secondary_outlined';
	if (hasBg && info.bgLuminance > 0.75) return 'light_secondary';
	return 'primary_cta';
}

function parseColorLuminance(colorStr = '') {
	const m = String(colorStr).match(/rgba?\(\s*(\d+)[,\s]+(\d+)[,\s]+(\d+)(?:[,\s/]+([\d.]+))?\s*\)/i);
	if (!m) return { opaque: false, lum: 0.5 };
	const alpha = m[4] === undefined ? 1 : Number(m[4]);
	if (alpha < 0.08) return { opaque: false, lum: 0.5 };
	const r = Number(m[1]) / 255;
	const g = Number(m[2]) / 255;
	const b = Number(m[3]) / 255;
	return { opaque: true, lum: 0.2126 * r + 0.7152 * g + 0.0722 * b };
}

async function probeInteractiveButtons(page) {
	const probes = [];
	const seenKeys = new Set();
	const candidates = page.locator('header a, header button, main a, main button, [role="button"]');
	const count = Math.min(await candidates.count(), 48);

	for (let i = 0; i < count && probes.length < 16; i++) {
		const loc = candidates.nth(i);
		try {
			const visible = await loc.isVisible();
			if (!visible) continue;
			const box = await loc.boundingBox();
			if (!box || box.width < 20 || box.height < 20) continue;
			const text = (await loc.innerText()).trim().replace(/\s+/g, ' ').slice(0, 48);
			const meta = await loc.evaluate((el) => {
				const cls = String(el.className || '');
				const ariaPressed = el.getAttribute('aria-pressed');
				const ariaSelected = el.getAttribute('aria-selected');
				return {
					inHeader: Boolean(el.closest('header, nav')),
					hasSvg: Boolean(el.querySelector('svg')),
					isChip: /chip|pill|filter|badge/i.test(cls) || el.hasAttribute('aria-pressed'),
					isSelected: ariaPressed === 'true' || ariaSelected === 'true' || /active|selected/i.test(cls),
				};
			});
			const isIconOnly = !text && meta.hasSvg;
			if (!text && !isIconOnly) continue;

			const readStyle = () =>
				loc.evaluate((el) => {
					const cs = getComputedStyle(el);
					return {
						backgroundColor: cs.backgroundColor,
						color: cs.color,
						borderRadius: cs.borderRadius,
						border: cs.border,
						padding: cs.padding,
						fontSize: cs.fontSize,
						fontWeight: cs.fontWeight,
						boxShadow: cs.boxShadow,
						transform: cs.transform,
					};
				});

			const defaultStyle = await readStyle();
			const bgInfo = parseColorLuminance(defaultStyle.backgroundColor);
			const hasBorder = Boolean(defaultStyle.border && !/^0px\b/.test(defaultStyle.border) && !/none/i.test(defaultStyle.border));
			const variant = classifyButtonVariant({
				inHeader: meta.inHeader,
				isChip: meta.isChip,
				isSelected: meta.isSelected,
				hasBg: bgInfo.opaque,
				bgLuminance: bgInfo.lum,
				hasBorder,
				isIconOnly,
				text,
			});
			const dedupeKey = `${variant}|${defaultStyle.backgroundColor}|${defaultStyle.borderRadius}|${text.slice(0, 16)}`;
			if (seenKeys.has(dedupeKey)) continue;
			seenKeys.add(dedupeKey);

			await loc.hover({ timeout: 1500 });
			await page.waitForTimeout(80);
			const hoverStyle = await readStyle();

			const delta = {};
			for (const k of Object.keys(defaultStyle)) {
				if (defaultStyle[k] !== hoverStyle[k]) delta[k] = true;
			}
			probes.push({
				text: text || 'Icon button',
				variant,
				role: variant,
				selector: `${meta.inHeader ? 'header' : 'main'} button/link#${i}`,
				defaultStyle,
				hoverStyle,
				delta,
			});
		} catch {
			// Skip detached or obscured interactive element
		}
	}
	return probes;
}

async function probeTabs(page) {
	const tabs = [];
	const candidates = page.locator('[role="tab"]');
	const count = Math.min(await candidates.count(), 10);
	for (let i = 0; i < count; i++) {
		const loc = candidates.nth(i);
		try {
			if (!(await loc.isVisible())) continue;
			const label = (await loc.innerText()).trim().replace(/\s+/g, ' ').slice(0, 40);
			if (!label) continue;
			const readStyle = () =>
				loc.evaluate((el) => {
					const cs = getComputedStyle(el);
					return {
						color: cs.color,
						backgroundColor: cs.backgroundColor,
						borderBottom: cs.borderBottom,
						borderRadius: cs.borderRadius,
						fontWeight: cs.fontWeight,
					};
				});
			const active = (await loc.getAttribute('aria-selected')) === 'true';
			const defaultStyle = await readStyle();
			await loc.hover({ timeout: 1200 }).catch(() => {});
			await page.waitForTimeout(60);
			const hoverStyle = await readStyle();
			tabs.push({ label, active, defaultStyle, hoverStyle });
		} catch {
			// Skip detached tab
		}
	}
	return tabs;
}

/**
 * Crawl a single URL via Playwright/Chrome, capture network CSS + screenshots, and write `raw-dom.json`.
 */
export async function crawlUrl(url, outDir, options = {}) {
	const { allowLocal = false, timeoutMs = 25000 } = options;
	const valid = validatePublicUrl(url, { allowLocal });
	if (!valid.ok) {
		return { ok: false, status: 'invalid_url', reason: valid.reason };
	}

	const pw = resolvePlaywright();
	if (!pw.available || !pw.chromium) {
		return { ok: false, status: 'playwright_unavailable', reason: 'Playwright runtime not found in workspace node_modules' };
	}

	const crawlDir = path.join(outDir, 'crawl');
	fs.mkdirSync(crawlDir, { recursive: true });

	const launchOpts = { headless: true, args: ['--use-mock-keychain', '--password-store=basic'] };
	if (pw.chromePath && process.env.TASTE_USE_CHROME !== '0') {
		launchOpts.executablePath = pw.chromePath;
	}

	let browser;
	try {
		try {
			browser = await pw.chromium.launch(launchOpts);
		} catch {
			if (launchOpts.executablePath) {
				delete launchOpts.executablePath;
				browser = await pw.chromium.launch(launchOpts);
			} else {
				throw new Error('Failed to launch Playwright Chromium');
			}
		}

		const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
		const page = await context.newPage();
		page.setDefaultTimeout(timeoutMs);

		const cssChunks = [];
		const pendingCss = [];
		let cssBytes = 0;
		const MAX_CSS_SHEETS = 25;
		const MAX_CSS_BYTES = 3 * 1024 * 1024;
		page.on('response', (res) => {
			if (cssChunks.length + pendingCss.length >= MAX_CSS_SHEETS || cssBytes >= MAX_CSS_BYTES) return;
			const ct = (res.headers()?.['content-type'] || '').toLowerCase();
			const resUrl = res.url().split('?')[0].toLowerCase();
			if (!ct.includes('text/css') && !resUrl.endsWith('.css')) return;
			const job = res.text()
				.then((text) => {
					if (!text || cssBytes >= MAX_CSS_BYTES) return;
					const remaining = MAX_CSS_BYTES - cssBytes;
					const slice = text.length > remaining ? text.slice(0, remaining) : text;
					cssBytes += Buffer.byteLength(slice, 'utf8');
					cssChunks.push(slice);
				})
				.catch(() => {});
			pendingCss.push(job);
		});

		await page.goto(valid.url.toString(), { waitUntil: 'domcontentloaded', timeout: timeoutMs });
		await page.waitForLoadState('networkidle', { timeout: Math.min(timeoutMs, 6000) }).catch(() => {});
		await page.evaluate(() => document.fonts?.ready?.catch(() => {}));
		await Promise.allSettled(pendingCss);

		const html = await page.content();
		const title = await page.title();
		const challenge = detectBotChallenge(html, title);
		if (challenge.blocked) {
			return {
				ok: false,
				status: 'blocked_challenge',
				provider: challenge.provider,
				reason: challenge.reason,
			};
		}

		await dismissCookieBanners(page);

		const heroPath = path.join(crawlDir, 'hero.png');
		const fullPath = path.join(crawlDir, 'full.jpg');
		const mobilePath = path.join(crawlDir, 'mobile.png');

		await page.screenshot({ path: heroPath, fullPage: false });
		await page.screenshot({ path: fullPath, type: 'jpeg', quality: 85, fullPage: true });

		const rawDom = await page.evaluate(browserExtractDomScript);
		rawDom.meta.url = valid.url.toString();
		mergeNetworkCssIntoRawDom(rawDom, cssChunks);
		rawDom.buttonProbes = await probeInteractiveButtons(page);
		rawDom.tabProbes = await probeTabs(page);

		if (rawDom.buttonProbes.some((b) => b.delta?.transform)) {
			if (!rawDom.motionPatterns.includes('hover transform')) rawDom.motionPatterns.push('hover transform');
			if (!rawDom.motionPatterns.includes('hover lift')) rawDom.motionPatterns.push('hover lift');
		}

		await page.setViewportSize({ width: 390, height: 844 });
		await page.waitForTimeout(200);
		await page.screenshot({ path: mobilePath, fullPage: false });

		const rawDomPath = path.join(outDir, 'raw-dom.json');
		fs.writeFileSync(rawDomPath, JSON.stringify(rawDom, null, 2));

		return {
			ok: true,
			status: 'ok',
			outDir,
			crawlDir,
			rawDomPath,
			screenshots: { hero: heroPath, full: fullPath, mobile: mobilePath },
			rawDom,
		};
	} catch (err) {
		return {
			ok: false,
			status: 'crawl_error',
			reason: err?.message || String(err),
		};
	} finally {
		if (browser) await browser.close().catch(() => {});
	}
}

function parseCliArgs(argv) {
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
	if (!args.url || !args.out) {
		console.error('Usage: node scripts/taste_extract_crawl.mjs --url <url> --out <dir> [--allow-local] [--timeout-ms 25000]');
		process.exit(1);
	}
	const result = await crawlUrl(String(args.url), path.resolve(String(args.out)), {
		allowLocal: Boolean(args['allow-local']),
		timeoutMs: args['timeout-ms'] ? Number(args['timeout-ms']) : 25000,
	});
	console.log(JSON.stringify({ ok: result.ok, status: result.status, reason: result.reason, rawDomPath: result.rawDomPath }, null, 2));
	if (!result.ok) process.exit(1);
}
