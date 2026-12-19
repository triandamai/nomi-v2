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
	for (let i = 0; i < rootStyle.length && rootVars.length < 120; i++) {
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

	for (const sheet of Array.from(document.styleSheets)) {
		let rules;
		try {
			rules = sheet.cssRules;
		} catch {
			continue;
		}
		if (!rules) continue;
		for (const rule of Array.from(rules)) {
			if (rule.type === CSSRule.KEYFRAMES_RULE && keyframes.length < 30) {
				keyframes.push({ name: rule.name, ruleCount: rule.cssRules?.length || 0 });
			} else if (rule.type === CSSRule.MEDIA_RULE && rule.conditionText) {
				const matches = rule.conditionText.match(/\d+(?:px|rem|em)/g) || [];
				for (const m of matches) mediaBreakpoints.add(m);
			} else if (rule.type === CSSRule.STYLE_RULE && rule.style) {
				const st = rule.style;
				if (st.transition && st.transition !== 'none' && sheetTransitions.length < 40) {
					sheetTransitions.push({
						property: st.transitionProperty || 'all',
						duration: st.transitionDuration || '0s',
						easing: st.transitionTimingFunction || 'ease',
					});
				}
				if (st.boxShadow && st.boxShadow !== 'none' && sheetShadows.size < 25) sheetShadows.add(st.boxShadow);
				if (st.backdropFilter && st.backdropFilter !== 'none' && sheetBackdrops.size < 15) sheetBackdrops.add(st.backdropFilter);
				if (st.backgroundImage && /gradient\(/i.test(st.backgroundImage) && sheetGradients.size < 20) {
					sheetGradients.add(st.backgroundImage);
				}
				if (st.border && !st.border.startsWith('0px') && st.border !== 'none' && sheetBorders.size < 25) {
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

	const svgSeen = new Set();
	const svgIcons = [];
	for (const svg of Array.from(document.querySelectorAll('svg'))) {
		if (svgIcons.length >= 24) break;
		const r = svg.getBoundingClientRect();
		if (r.width === 0 || r.height === 0 || r.width > 160) continue;
		const paths = svg.querySelectorAll('path, circle, rect, line, polygon, polyline').length;
		const vb = svg.getAttribute('viewBox') || `0 0 ${Math.round(r.width)} ${Math.round(r.height)}`;
		const hash = `${vb}|${paths}|${(svg.innerHTML || '').slice(0, 64)}`;
		if (svgSeen.has(hash)) continue;
		svgSeen.add(hash);
		const inNav = Boolean(svg.closest('header, nav'));
		svgIcons.push({
			id: `svg-${svgIcons.length + 1}`,
			group: inNav ? 'navigation' : r.width <= 24 ? 'ui_icon' : 'illustration_mark',
			viewBox: vb,
			width: Math.round(r.width),
			height: Math.round(r.height),
			pathCount: paths,
			hash,
		});
	}

	const landmarks = [];
	const landmarkEls = document.querySelectorAll('header, main > section, section, footer');
	for (const el of Array.from(landmarkEls).slice(0, 16)) {
		const r = el.getBoundingClientRect();
		if (r.height < 24) continue;
		const cs = getComputedStyle(el);
		const headingEl = el.querySelector('h1, h2, h3');
		const heading = headingEl ? headingEl.textContent.trim().replace(/\s+/g, ' ').slice(0, 80) : '';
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
		landmarks.push({
			tag,
			role,
			heading,
			copySnippet,
			rect: { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) },
			layoutMode: cs.display,
			columns,
			bgColor: bgParsed ? bgParsed.hex : cs.backgroundColor,
		});
	}

	const favicons = Array.from(document.querySelectorAll('link[rel*="icon"]'))
		.map((l) => l.href)
		.filter(Boolean)
		.slice(0, 6);
	const ogMeta = document.querySelector('meta[property="og:image"]');
	const headerSvgEl = navEl ? navEl.querySelector('svg') : null;
	const images = Array.from(document.querySelectorAll('img'))
		.slice(0, 20)
		.map((img) => ({
			src: img.currentSrc || img.src,
			alt: img.alt || '',
			width: img.naturalWidth || Math.round(img.getBoundingClientRect().width),
			height: img.naturalHeight || Math.round(img.getBoundingClientRect().height),
		}))
		.filter((im) => im.src);

	return {
		meta: {
			url: window.location.href,
			finalUrl: window.location.href,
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
		},
		paletteClusters,
		typography: {
			...typoBuckets,
			openTypeFeatures: Array.from(openTypeFeatures),
		},
		topNavigation,
		svgIcons,
		landmarks,
		media: {
			favicons,
			ogImage: ogMeta ? ogMeta.getAttribute('content') : null,
			headerLogotypeSvg: headerSvgEl ? headerSvgEl.outerHTML.slice(0, 4000) : null,
			images,
		},
	};
}

async function probeInteractiveButtons(page) {
	const probes = [];
	const candidates = page.locator('header a, header button, main a, main button');
	const count = Math.min(await candidates.count(), 25);

	for (let i = 0; i < count && probes.length < 10; i++) {
		const loc = candidates.nth(i);
		try {
			const visible = await loc.isVisible();
			if (!visible) continue;
			const box = await loc.boundingBox();
			if (!box || box.width < 24 || box.height < 20) continue;
			const text = (await loc.innerText()).trim().replace(/\s+/g, ' ').slice(0, 48);
			if (!text) continue;

			const readStyle = () =>
				loc.evaluate((el) => {
					const cs = getComputedStyle(el);
					return {
						backgroundColor: cs.backgroundColor,
						color: cs.color,
						borderRadius: cs.borderRadius,
						border: cs.border,
						padding: cs.padding,
						boxShadow: cs.boxShadow,
						transform: cs.transform,
					};
				});

			const defaultStyle = await readStyle();
			await loc.hover({ timeout: 1500 });
			await page.waitForTimeout(80);
			const hoverStyle = await readStyle();

			const delta = {};
			for (const k of Object.keys(defaultStyle)) {
				if (defaultStyle[k] !== hoverStyle[k]) delta[k] = true;
			}
			const inHeader = await loc.evaluate((el) => Boolean(el.closest('header, nav')));
			probes.push({
				text,
				role: inHeader ? 'nav_action' : 'primary_cta',
				selector: `${inHeader ? 'header' : 'main'} button/link#${i}`,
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

/**
 * Crawl a single URL via Playwright/Chrome, capture screenshots, and write `raw-dom.json`.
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

		await page.goto(valid.url.toString(), { waitUntil: 'domcontentloaded', timeout: timeoutMs });
		await page.waitForLoadState('networkidle', { timeout: Math.min(timeoutMs, 6000) }).catch(() => {});
		await page.evaluate(() => document.fonts?.ready?.catch(() => {}));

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

		const heroPath = path.join(crawlDir, 'hero.png');
		const fullPath = path.join(crawlDir, 'full.jpg');
		const mobilePath = path.join(crawlDir, 'mobile.png');

		await page.screenshot({ path: heroPath, fullPage: false });
		await page.screenshot({ path: fullPath, type: 'jpeg', quality: 85, fullPage: true });

		const rawDom = await page.evaluate(browserExtractDomScript);
		rawDom.meta.url = valid.url.toString();
		rawDom.buttonProbes = await probeInteractiveButtons(page);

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
