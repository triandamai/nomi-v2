import { describe, it } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import {
	validatePublicUrl,
	detectBotChallenge,
	resolvePlaywright,
	crawlUrl,
	parseCssText,
	safeInlineSvg,
	isSocialHref,
} from './taste_extract_crawl.mjs';
import {
	CANONICAL_MODULES,
	CANONICAL_MODULES_V2,
	synthesizeBrandSystem,
	enrichWithLlm,
	enrichWithVisionAgy,
	renderTasteCardMarkdown,
	sanitizeBrandAndFonts,
	normalizeGoogleFont,
} from './taste_extract_synth.mjs';
import {
	hexToOklab,
	computePaletteDescriptor,
	buildReferenceIndex,
	searchReferenceIndex,
} from './taste_index.mjs';
import { runVisionReextract } from './taste_vision_reextract.mjs';
import { runBatchExtract } from './taste_batch_extract.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '..');
const SEEDS_PATH = path.join(REPO_ROOT, 'eval', 'sora-lab', 'reference-seeds-100.json');
const GLOBAL_SEEDS_PATH = path.join(REPO_ROOT, 'eval', 'sora-lab', 'reference-seeds-300-global.json');
const REFERENCES_DIR = path.join(REPO_ROOT, '.sora-lab', 'references');

function buildLinearLikeRawDom() {
	return {
		meta: {
			url: 'https://linear.app',
			finalUrl: 'https://linear.app/',
			ogSiteName: 'Linear',
			title: 'Linear – Plan and build products',
			description: 'Linear streamlines issues, sprints, and product roadmaps for modern software teams.',
			lang: 'en',
			capturedAt: '2026-12-18T19:00:00.000Z',
			viewport: { width: 1440, height: 900 },
		},
		rootVars: [
			{ name: '--bg-primary', value: '#08090a' },
			{ name: '--bg-surface', value: '#121316' },
			{ name: '--text-primary', value: '#f7f8f8' },
			{ name: '--text-muted', value: '#8a8f98' },
			{ name: '--accent-indigo', value: '#5e6ad2' },
			{ name: '--border-hairline', value: 'rgba(255, 255, 255, 0.08)' },
		],
		stylesheetsSummary: {
			keyframes: [
				{ name: 'pulse-glow', duration: '2400ms', summary: 'opacity 0.6 -> 1' },
				{ name: 'fade-up', duration: '320ms', summary: 'translateY(8px) -> 0' },
			],
			transitions: [
				{ property: 'background-color, border-color', duration: '150ms', easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
				{ property: 'transform, opacity', duration: '200ms', easing: 'ease-out' },
			],
			mediaBreakpoints: ['640px', '768px', '1024px', '1280px'],
			shadows: [
				'0px 1px 2px rgba(0, 0, 0, 0.4), 0px 8px 24px rgba(0, 0, 0, 0.55)',
				'inset 0px 1px 0px rgba(255, 255, 255, 0.06)',
			],
			backdropFilters: ['blur(12px) saturate(160%)'],
			gradients: ['radial-gradient(ellipse 80% 50% at 50% -20%, rgba(120, 119, 198, 0.28), transparent)'],
			borders: ['1px solid rgba(255, 255, 255, 0.08)', '1px solid rgba(255, 255, 255, 0.14)'],
			colorAliases: [
				{ selector: '.bg-indigo', property: 'background-color', value: '#5e6ad2' },
				{ selector: '.text-muted', property: 'color', value: '#8a8f98' },
			],
			fontFaces: [
				{ family: 'Linear Display', weight: '500', style: 'normal', src: 'url(/fonts/linear-display.woff2) format("woff2")' },
			],
			networkSheetCount: 2,
		},
		paletteClusters: [
			{ hex: '#08090a', rgba: 'rgba(8, 9, 10, 1)', count: 42, role: 'ground', areaRatio: 0.68 },
			{ hex: '#121316', rgba: 'rgba(18, 19, 22, 1)', count: 25, role: 'surface', areaRatio: 0.18 },
			{ hex: '#f7f8f8', rgba: 'rgba(247, 248, 248, 1)', count: 38, role: 'ink', areaRatio: 0.08 },
			{ hex: '#8a8f98', rgba: 'rgba(138, 143, 152, 1)', count: 22, role: 'muted', areaRatio: 0.04 },
			{ hex: '#5e6ad2', rgba: 'rgba(94, 106, 210, 1)', count: 9, role: 'accent', areaRatio: 0.02 },
		],
		typography: {
			titles: [
				{
					tag: 'h1',
					fontFamily: 'Linear Display, Inter, -apple-system, sans-serif',
					fontSize: '56px',
					fontWeight: '500',
					lineHeight: '61.6px',
					letterSpacing: '-0.03em',
					color: '#f7f8f8',
					sample: 'Plan and build products',
				},
				{
					tag: 'h2',
					fontFamily: 'Linear Display, Inter, sans-serif',
					fontSize: '36px',
					fontWeight: '500',
					lineHeight: '41px',
					letterSpacing: '-0.022em',
					color: '#f7f8f8',
					sample: 'Made for modern product teams',
				},
			],
			paragraphs: [
				{
					tag: 'p',
					fontFamily: 'Linear Text, Inter, sans-serif',
					fontSize: '16px',
					fontWeight: '400',
					lineHeight: '24px',
					letterSpacing: '-0.01em',
					color: '#8a8f98',
					sample: 'Meet the system for modern software development.',
				},
			],
			labels: [
				{
					tag: 'span',
					fontFamily: 'SF Mono, JetBrains Mono, monospace',
					fontSize: '12px',
					fontWeight: '500',
					lineHeight: '16px',
					letterSpacing: '0.02em',
					color: '#8a8f98',
					sample: 'ENG-204',
				},
			],
			other: [
				{
					tag: 'code',
					fontFamily: 'Berkeley Mono, monospace',
					fontSize: '13px',
					fontWeight: '400',
					lineHeight: '20px',
					letterSpacing: '0em',
					color: '#f7f8f8',
					sample: 'git checkout feat/issue-sync',
				},
			],
			openTypeFeatures: ['cv01', 'ss03', 'tnum'],
		},
		buttonProbes: [
			{
				text: 'Start building',
				role: 'primary_cta',
				selector: 'header a.cta',
				defaultStyle: {
					backgroundColor: '#f7f8f8',
					color: '#08090a',
					borderRadius: '8px',
					border: '1px solid rgba(255,255,255,0.1)',
					padding: '8px 14px',
					boxShadow: '0 1px 2px rgba(0,0,0,0.2)',
				},
				hoverStyle: {
					backgroundColor: '#ffffff',
					color: '#08090a',
					borderRadius: '8px',
					border: '1px solid rgba(255,255,255,0.2)',
					padding: '8px 14px',
					boxShadow: '0 2px 8px rgba(255,255,255,0.12)',
				},
				delta: { backgroundColor: true, boxShadow: true },
			},
			{
				text: 'Log in',
				role: 'nav_secondary',
				selector: 'header a.login',
				defaultStyle: {
					backgroundColor: 'transparent',
					color: '#8a8f98',
					borderRadius: '6px',
					border: '0px none',
					padding: '6px 10px',
					boxShadow: 'none',
				},
				hoverStyle: {
					backgroundColor: 'rgba(255,255,255,0.06)',
					color: '#f7f8f8',
					borderRadius: '6px',
					border: '0px none',
					padding: '6px 10px',
					boxShadow: 'none',
				},
				delta: { backgroundColor: true, color: true },
			},
		],
		topNavigation: {
			height: 64,
			position: 'sticky',
			background: 'rgba(8, 9, 10, 0.8)',
			blur: 'blur(12px)',
			border_bottom: '1px solid rgba(255, 255, 255, 0.08)',
			linkCount: 6,
			hasSearch: false,
			hasPrimaryCta: true,
		},
		svgIcons: [
			{ id: 'icon-1', group: 'navigation', viewBox: '0 0 16 16', width: 16, height: 16, pathCount: 2, filled: false, svg: '<svg viewBox="0 0 16 16"><path d="M2 8h12" stroke="currentColor"/></svg>', hash: 'h1' },
			{ id: 'icon-2', group: 'ui_icon', viewBox: '0 0 24 24', width: 24, height: 24, pathCount: 3, filled: true, svg: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/></svg>', hash: 'h2' },
		],
		announcementBar: {
			text: 'Introducing Cycles 2.0',
			backgroundColor: '#121316',
			color: '#f7f8f8',
			height: 36,
		},
		tabProbes: [
			{ label: 'Issues', active: true, defaultStyle: { color: '#f7f8f8', backgroundColor: 'rgba(255,255,255,0.08)' } },
			{ label: 'Roadmaps', active: false, defaultStyle: { color: '#8a8f98', backgroundColor: 'transparent' } },
		],
		accordions: {
			count: 4,
			items: [{ trigger: 'How does sync work?', expanded: false }],
		},
		dataDisplayClusters: [
			{
				title: 'Issue cards',
				count: 6,
				columns: 3,
				hasImage: true,
				hasBorder: true,
				hasBadge: true,
				sampleHeading: 'ENG-204',
				bgColor: '#121316',
				borderRadius: '12px',
			},
		],
		motionPatterns: ['sticky header', 'hover lift', 'tab switching', 'accordion'],
		landmarks: [
			{
				tag: 'header',
				role: 'navigation',
				heading: 'Top Navigation',
				copySnippet: 'Product Resources Pricing Customers Now Log in Sign up',
				rect: { x: 0, y: 0, width: 1440, height: 64 },
				layoutMode: 'flex',
				columns: 3,
				bgColor: '#08090a',
			},
			{
				tag: 'section',
				role: 'hero',
				heading: 'Plan and build products',
				copySnippet: 'Linear is a purpose-built tool for planning and building products.',
				rect: { x: 0, y: 64, width: 1440, height: 720 },
				layoutMode: 'flex',
				columns: 1,
				bgColor: '#08090a',
			},
			{
				tag: 'section',
				role: 'bento_features',
				heading: 'Made for modern product teams',
				copySnippet: 'Purpose-built for modern product development with Linear cycles and roadmaps.',
				rect: { x: 0, y: 784, width: 1440, height: 640 },
				layoutMode: 'grid',
				columns: 3,
				bgColor: '#121316',
			},
			{
				tag: 'footer',
				role: 'footer',
				heading: 'Footer',
				copySnippet: 'Product Company Developers Connect',
				rect: { x: 0, y: 1424, width: 1440, height: 320 },
				layoutMode: 'grid',
				columns: 5,
				bgColor: '#08090a',
			},
		],
		media: {
			favicons: ['https://linear.app/favicon.ico'],
			ogImage: 'https://linear.app/og.png',
			headerLogotypeSvg: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/></svg>',
			footerLogotypeSvg: '<svg viewBox="0 0 24 24"><rect width="20" height="20" x="2" y="2"/></svg>',
			images: [{ src: 'https://linear.app/hero-ui.webp', alt: 'Product roadmap board', width: 1200, height: 760 }],
			videos: [{ src: 'https://linear.app/demo.mp4', poster: 'https://linear.app/demo-poster.jpg' }],
			illustrations: [{ viewBox: '0 0 400 240', width: 400, height: 240, pathCount: 12 }],
			partnerLogos: [{ alt: 'Vercel', src: 'https://linear.app/logos/vercel.svg' }],
		},
	};
}

describe('reference-seeds-100.json', () => {
	it('contains exactly 100 unique primary HTTPS seeds, 30 unique reserve seeds, and 5 calibrate5 flags', () => {
		const raw = fs.readFileSync(SEEDS_PATH, 'utf8');
		const manifest = JSON.parse(raw);

		assert.equal(manifest.version, 1);
		assert.equal(manifest.primary.length, 100, 'primary must have exactly 100 entries');
		assert.equal(manifest.reserve.length, 30, 'reserve must have exactly 30 entries');

		const allEntries = [...manifest.primary, ...manifest.reserve];
		const slugs = new Set(allEntries.map((e) => e.slug));
		const urls = new Set(allEntries.map((e) => e.url));
		assert.equal(slugs.size, 130, 'all 130 slugs must be unique');
		assert.equal(urls.size, 130, 'all 130 URLs must be unique');

		for (const entry of allEntries) {
			assert.ok(entry.url.startsWith('https://'), `URL must be HTTPS: ${entry.url}`);
			assert.ok(entry.slug && entry.vertical && entry.archetype && entry.best_for, `Missing metadata on ${entry.slug}`);
			assert.equal(typeof entry.calibrate5, 'boolean');
		}

		const catalog75 = manifest.primary.filter((e) => e.source === 'catalog_75');
		const nomi25 = manifest.primary.filter((e) => e.source === 'nomi_25');
		assert.equal(catalog75.length, 75, 'primary must include 75 catalog_75 seeds');
		assert.equal(nomi25.length, 25, 'primary must include 25 nomi_25 seeds');

		const verticals = new Set(catalog75.map((e) => e.vertical));
		assert.ok(verticals.size >= 8, `catalog_75 must span all 8 verticals, got ${verticals.size}`);

		const calibrated = manifest.primary.filter((e) => e.calibrate5 === true);
		assert.equal(calibrated.length, 5, 'must have exactly 5 calibrate5 entries');
		const calibratedHosts = new Set(calibrated.map((e) => new URL(e.url).hostname.replace(/^www\./, '')));
		for (const expected of ['linear.app', 'stripe.com', 'anthropic.com', 'airbnb.com', 'pickle.com']) {
			assert.ok(calibratedHosts.has(expected), `calibrate5 missing ${expected}`);
		}
	});
});

describe('reference-seeds-300-global.json', () => {
	it('contains 300 unique primary and 80 unique reserve HTTPS seeds with zero overlap against reference-seeds-100.json', () => {
		const baseManifest = JSON.parse(fs.readFileSync(SEEDS_PATH, 'utf8'));
		const baseEntries = [...baseManifest.primary, ...baseManifest.reserve];
		const baseSlugs = new Set(baseEntries.map((e) => e.slug));
		const baseHosts = new Set(
			baseEntries.map((e) => new URL(e.url).hostname.replace(/^www\./, '').toLowerCase()),
		);
		const existingRefDirs = fs.existsSync(REFERENCES_DIR)
			? new Set(
				fs.readdirSync(REFERENCES_DIR).filter((name) => {
					const full = path.join(REFERENCES_DIR, name);
					return fs.statSync(full).isDirectory();
				}),
			)
			: new Set();

		const manifest = JSON.parse(fs.readFileSync(GLOBAL_SEEDS_PATH, 'utf8'));
		assert.equal(manifest.version, 1);
		assert.equal(manifest.primary.length, 300, 'primary must have exactly 300 entries');
		assert.equal(manifest.reserve.length, 80, 'reserve must have exactly 80 entries');

		const allEntries = [...manifest.primary, ...manifest.reserve];
		const seenSlugs = new Set();
		const seenHosts = new Set();
		const validArchetypes = new Set([
			'bento-product',
			'bold-color',
			'dark-technical',
			'light-editorial',
			'soft-consumer',
			'swiss-grid',
		]);
		const slugPattern = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

		for (const entry of allEntries) {
			assert.match(entry.slug, slugPattern, `invalid slug format: ${entry.slug}`);
			assert.ok(entry.url.startsWith('https://'), `URL must be HTTPS: ${entry.url}`);
			const host = new URL(entry.url).hostname.replace(/^www\./, '').toLowerCase();

			assert.equal(seenSlugs.has(entry.slug), false, `duplicate slug in 300 manifest: ${entry.slug}`);
			assert.equal(seenHosts.has(host), false, `duplicate host in 300 manifest: ${host}`);
			assert.equal(baseSlugs.has(entry.slug), false, `slug overlaps reference-seeds-100: ${entry.slug}`);
			assert.equal(baseHosts.has(host), false, `host overlaps reference-seeds-100: ${host}`);
			if (existingRefDirs.has(entry.slug)) {
				const rawDomPath = path.join(REFERENCES_DIR, entry.slug, 'raw-dom.json');
				const rawDom = fs.existsSync(rawDomPath) ? JSON.parse(fs.readFileSync(rawDomPath, 'utf8')) : null;
				if (rawDom?.meta?.url) {
					const extractedHost = new URL(rawDom.meta.url).hostname.replace(/^www\./, '').toLowerCase();
					assert.equal(
						extractedHost,
						host,
						`slug overlaps unrelated .sora-lab/references entry: ${entry.slug} (expected ${host}, got ${extractedHost})`,
					);
				}
			}

			seenSlugs.add(entry.slug);
			seenHosts.add(host);

			assert.ok(entry.vertical && entry.vertical.trim().length > 0, `missing vertical on ${entry.slug}`);
			assert.ok(validArchetypes.has(entry.archetype), `invalid archetype ${entry.archetype} on ${entry.slug}`);
			assert.ok(entry.best_for && entry.best_for.trim().length > 0, `missing best_for on ${entry.slug}`);
			assert.equal(entry.source, 'awwwards_global_300', `invalid source on ${entry.slug}`);
		}

		assert.equal(seenSlugs.size, 380, 'all 380 slugs must be unique');
		assert.equal(seenHosts.size, 380, 'all 380 hostnames must be unique');

		const verticalCounts = new Map();
		for (const entry of manifest.primary) {
			verticalCounts.set(entry.vertical, (verticalCounts.get(entry.vertical) || 0) + 1);
		}
		assert.equal(verticalCounts.size, 10, `expected 10 verticals, got ${verticalCounts.size}`);
		for (const [vertical, count] of verticalCounts.entries()) {
			assert.ok(count >= 25 && count <= 35, `vertical ${vertical} has unbalanced primary count ${count}`);
		}
	});
});

describe('taste_extract_crawl SSRF & bot challenge guards', () => {
	it('validatePublicUrl blocks private/RFC1918/metadata/localhost URLs unless allowLocal=true', () => {
		const blocked = [
			'http://127.0.0.1:8080/test',
			'http://localhost:3000',
			'http://10.0.0.5/admin',
			'http://172.16.4.2/internal',
			'http://192.168.1.1/',
			'http://169.254.169.254/latest/meta-data/',
			'http://[::1]:8080/',
			'file:///etc/passwd',
			'ftp://example.com/file',
		];
		for (const u of blocked) {
			const res = validatePublicUrl(u);
			assert.equal(res.ok, false, `expected ${u} to be blocked`);
		}

		assert.equal(validatePublicUrl('http://127.0.0.1:4321/', { allowLocal: true }).ok, true);
		assert.equal(validatePublicUrl('https://linear.app/features').ok, true);
		assert.equal(validatePublicUrl('https://stripe.com').ok, true);
	});

	it('detectBotChallenge catches Cloudflare Turnstile, reCAPTCHA, and hCaptcha interstitials', () => {
		const cf = detectBotChallenge(
			'<html><head><title>Just a moment...</title></head><body><div class="cf-turnstile" data-sitekey="0x4AAA"></div><script src="https://challenges.cloudflare.com/turnstile/v0/api.js"></script></body></html>',
			'Just a moment...',
		);
		assert.equal(cf.blocked, true);

		const recaptcha = detectBotChallenge(
			'<html><body><form><div class="g-recaptcha" data-sitekey="abc"></div><script src="https://www.google.com/recaptcha/api.js"></script></form></body></html>',
			'Verify you are human',
		);
		assert.equal(recaptcha.blocked, true);

		const clean = detectBotChallenge(
			'<html><head><title>Acme Product</title></head><body><main><h1>Build faster</h1></main></body></html>',
			'Acme Product',
		);
		assert.equal(clean.blocked, false);
	});

	it('resolvePlaywright returns a descriptor without throwing', () => {
		const info = resolvePlaywright();
		assert.equal(typeof info, 'object');
		assert.ok('available' in info);
	});
});

describe('taste_extract_crawl v2 network CSS parser', () => {
	it('parses custom properties, color aliases, @font-face, @keyframes, @media, gradients, shadows, backdrop-filter, borders, and transitions', () => {
		const css = `
			:root { --brand-accent: #7bee6b; --bg-obsidian: #08090a; }
			.bg-accent { background-color: #7bee6b; }
			.text-ink { color: #f7f8f8; }
			@font-face { font-family: 'Goga'; font-weight: 500; font-style: normal; src: url('/fonts/goga.woff2') format('woff2'); }
			@keyframes marquee { from { transform: translateX(0); } to { transform: translateX(-50%); } }
			@media (min-width: 768px) and (max-width: 1280px) { .grid { display: grid; } }
			.hero {
				background-image: linear-gradient(135deg, #08090a, #121316);
				box-shadow: 0 8px 32px rgba(0,0,0,0.45);
				backdrop-filter: blur(12px);
				border: 1px solid rgba(255,255,255,0.08);
				transition: transform 200ms cubic-bezier(0.22, 1, 0.36, 1);
				animation: marquee 20s linear infinite;
			}
		`;
		const parsed = parseCssText(css);
		assert.ok(parsed.rootVars.some((v) => v.name === '--brand-accent' && v.value === '#7bee6b'));
		assert.ok(parsed.colorAliases.some((a) => a.selector === '.bg-accent' && a.value === '#7bee6b'));
		assert.ok(parsed.colorAliases.some((a) => a.selector === '.text-ink' && a.value === '#f7f8f8'));
		assert.ok(parsed.fontFaces.some((f) => f.family === 'Goga' && f.weight === '500'));
		assert.ok(parsed.keyframes.some((k) => k.name === 'marquee'));
		assert.ok(parsed.mediaBreakpoints.includes('768px'));
		assert.ok(parsed.mediaBreakpoints.includes('1280px'));
		assert.ok(parsed.gradients.some((g) => g.includes('linear-gradient')));
		assert.ok(parsed.shadows.some((s) => s.includes('0 8px 32px')));
		assert.ok(parsed.backdropFilters.some((b) => b.includes('blur(12px)')));
		assert.ok(parsed.borders.some((b) => b.includes('1px solid')));
		assert.ok(parsed.transitions.some((t) => t.duration === '200ms' || String(t.raw || '').includes('200ms')));
	});
});

describe('taste_extract_synth v2 16-module synthesis, real brand/font defaults & opt-in anonymization', () => {
	it('preserves real brand name and exact raw font stacks across all 16 canonical modules by default', () => {
		const rawDom = buildLinearLikeRawDom();
		const spec = synthesizeBrandSystem(rawDom, {
			slug: 'obsidian-issue-tracker',
			archetype: 'dark-technical',
			vertical: 'Productivity & SaaS',
			best_for: 'engineering issue trackers, dark SaaS dashboards',
		});

		assert.equal(spec.schema_version, 2);
		assert.equal(spec.llm_enriched, false);
		assert.equal(spec.vision_model, null);
		assert.equal(CANONICAL_MODULES.length, 16);
		assert.deepEqual(CANONICAL_MODULES, CANONICAL_MODULES_V2);
		for (const mod of CANONICAL_MODULES) {
			assert.ok(spec[mod] !== undefined && spec[mod] !== null, `missing module: ${mod}`);
		}

		// Real brand name preserved by default
		assert.equal(spec.overview.brand_name, 'Linear');
		assert.equal(spec.profile.brand_name, 'Linear');

		// Exact raw font families and full CSS stacks preserved
		assert.equal(spec.typography.highlights.display_font, 'Linear Display');
		assert.equal(spec.typography.highlights.display_stack, 'Linear Display, Inter, -apple-system, sans-serif');
		assert.equal(spec.typography.highlights.body_font, 'Linear Text');
		assert.equal(spec.typography.highlights.body_stack, 'Linear Text, Inter, sans-serif');
		assert.equal(spec.typography.highlights.mono_font, 'Berkeley Mono');
		assert.equal(spec.typography.highlights.mono_stack, 'Berkeley Mono, monospace');
		assert.equal(spec.typography.labels[0].font_family, 'SF Mono');
		assert.equal(spec.typography.labels[0].font_stack, 'SF Mono, JetBrains Mono, monospace');
		assert.equal(spec.typography.titles[0].font_family, 'Linear Display');
		assert.equal(spec.typography.titles[0].font_stack, 'Linear Display, Inter, -apple-system, sans-serif');
		assert.ok(Array.isArray(spec.typography.font_faces) && spec.typography.font_faces.length >= 1);

		// 5-axis style classification rationales
		const sc = spec.brand_identity.style_classification;
		assert.ok(sc.primary && sc.secondary);
		assert.ok(sc.primary_rationale && sc.primary_rationale.color && sc.primary_rationale.typography && sc.primary_rationale.shape && sc.primary_rationale.texture && sc.primary_rationale.layout);
		assert.ok(sc.secondary_rationale && sc.secondary_rationale.color && sc.secondary_rationale.layout);
		assert.ok(sc.forensic_evidence && sc.key_differentiator && sc.contemporary_aesthetic);

		// Colours hue families + CSS aliases
		assert.ok(Array.isArray(spec.colours.baseline_families) && spec.colours.baseline_families.length >= 1);
		assert.ok(Array.isArray(spec.colours.secondary_families));

		// Surfaces, layout, elevation, interactions, structure, data_display, motion, nav, icons, page_sections, media
		assert.ok(Array.isArray(spec.surfaces.texture_tags) && Array.isArray(spec.surfaces.solid_cards) && Array.isArray(spec.surfaces.gradient_cards));
		assert.ok(Array.isArray(spec.layout.breakpoints) && typeof spec.layout.breakpoints[0] === 'object' && spec.layout.breakpoints[0].name);
		assert.ok(Array.isArray(spec.layout.raw_breakpoints));
		assert.ok(typeof spec.layout.layout_template === 'string' && spec.layout.layout_template.includes('+--'));
		assert.ok(Array.isArray(spec.elevation.shadow_cards) && Array.isArray(spec.elevation.border_cards));
		assert.ok(spec.interactions.buttons.length >= 2 && spec.interactions.buttons[0].name);
		assert.ok(spec.structure.accordion && spec.structure.accordion.present === true);
		assert.ok(Array.isArray(spec.data_display.tiles) && spec.data_display.tiles.length >= 1);
		assert.ok(Array.isArray(spec.motion_design.pattern_tags) && spec.motion_design.pattern_tags.includes('sticky header'));
		assert.ok(spec.navigation.announcement_bar && spec.navigation.announcement_bar.text.includes('Cycles 2.0'));
		assert.ok(Array.isArray(spec.navigation.tabs) && spec.navigation.tabs.length === 2);
		assert.ok(Array.isArray(spec.icons.families) && spec.icons.inventory[0].svg.includes('<svg'));
		assert.ok(spec.page_sections[0].name && Array.isArray(spec.page_sections[0].components));
		assert.ok(spec.media.website_assets.videos.length >= 1 && spec.media.website_assets.illustrations.length >= 1);
		assert.ok(spec.media.logos.footer_logotype_svg && spec.media.logos.secondary.length >= 1);

		// Default taste-card.md preserves REAL brand name & exact fonts
		const cardMd = renderTasteCardMarkdown(spec);
		assert.ok(cardMd.startsWith('# Taste Card:'));
		assert.ok(cardMd.includes('Linear'), 'default taste-card should keep real brand name Linear');
		assert.ok(cardMd.includes('Linear Display'), 'default taste-card should keep exact font Linear Display');
		assert.ok(cardMd.includes('Berkeley Mono'), 'default taste-card should keep exact mono font Berkeley Mono');
	});

	it('derives real brand names cleanly from hostname when ogSiteName/title prefix are absent', () => {
		const raw = buildLinearLikeRawDom();
		raw.meta.ogSiteName = undefined;
		raw.meta.url = 'https://playcanvas.com/';
		raw.meta.title = '';
		const spec = synthesizeBrandSystem(raw, { slug: 'browser-webgl-engine-hub' });
		assert.equal(spec.overview.brand_name, 'Playcanvas');

		const modalRaw = buildLinearLikeRawDom();
		modalRaw.meta.ogSiteName = 'Modal';
		modalRaw.meta.url = 'https://modal.com/';
		modalRaw.meta.title = 'Modal: High-performance AI infrastructure';
		assert.equal(synthesizeBrandSystem(modalRaw, { slug: 'gpu-cloud' }).overview.brand_name, 'Modal');
	});

	it('anonymizes brands and swaps fonts to open Google Fonts only when { anonymize: true }', () => {
		const rawDom = buildLinearLikeRawDom();
		const spec = synthesizeBrandSystem(rawDom, {
			slug: 'obsidian-issue-tracker',
			archetype: 'dark-technical',
			vertical: 'Productivity & SaaS',
			best_for: 'engineering issue trackers, dark SaaS dashboards',
			anonymize: true,
		});

		const cardMd = renderTasteCardMarkdown(spec, { anonymize: true });
		assert.ok(cardMd.includes('Inter'), 'expected Linear Display/Text to swap to Inter');
		assert.ok(cardMd.includes('JetBrains Mono'), 'expected SF Mono / Berkeley Mono to swap to JetBrains Mono');

		const leakedTerms = ['Linear Display', 'Linear Text', 'SF Mono', 'Berkeley Mono', 'linear.app'];
		for (const leak of leakedTerms) {
			assert.equal(cardMd.toLowerCase().includes(leak.toLowerCase()), false, `anonymized taste-card leaked ${leak}`);
		}
		assert.equal(/\bLinear\b/i.test(cardMd), false, 'anonymized taste-card leaked brand name Linear');
		assert.equal(/\bLinear\b/i.test(JSON.stringify(spec.brand_identity)), false, 'anonymized brand_identity leaked Linear');
		assert.equal(normalizeGoogleFont('Linear Display, sans-serif'), 'Inter');
		assert.equal(sanitizeBrandAndFonts('Inspired by Linear using SF Mono'), 'Inspired by this system using JetBrains Mono');
	});

	it('enrichWithLlm preserves real brand/fonts by default and anonymizes only with { anonymize: true }', async () => {
		const rawDom = buildLinearLikeRawDom();
		const baseSpec = synthesizeBrandSystem(rawDom, { slug: 'obsidian-issue-tracker' });

		const server = http.createServer((req, res) => {
			if (req.url === '/v1/chat/completions' && req.method === 'POST') {
				res.writeHead(200, { 'content-type': 'application/json' });
				res.end(JSON.stringify({
					choices: [{
						message: {
							content: JSON.stringify({
								executive_synthesis: 'Precision dark workspace by Linear using SF Mono.',
								forensic_evidence: '1px hairline dividers on #08090a ground with crisp focus ring.',
								key_differentiator: 'Ultra-low-glare obsidian layering.',
								section_roles: ['header_nav', 'hero_stage', 'bento_grid', 'footer_directory'],
							}),
						},
					}],
				}));
				return;
			}
			res.writeHead(404).end();
		});
		await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
		const port = server.address().port;

		try {
			const preserved = await enrichWithLlm(baseSpec, rawDom, {}, `http://127.0.0.1:${port}`);
			assert.equal(preserved.llm_enriched, true);
			assert.ok(preserved.brand_identity.executive_synthesis.includes('Linear'));
			assert.ok(preserved.brand_identity.executive_synthesis.includes('SF Mono'));

			const anonymized = await enrichWithLlm(baseSpec, rawDom, {}, `http://127.0.0.1:${port}`, { anonymize: true });
			assert.equal(anonymized.llm_enriched, true);
			assert.equal(/\bLinear\b/i.test(anonymized.brand_identity.executive_synthesis), false);
			assert.equal(/SF Mono/i.test(anonymized.brand_identity.executive_synthesis), false);
			assert.ok(anonymized.brand_identity.executive_synthesis.includes('JetBrains Mono'));
		} finally {
			server.closeAllConnections?.();
			server.close();
		}

		const fallback = await enrichWithLlm(baseSpec, rawDom, {}, 'http://127.0.0.1:1');
		assert.equal(fallback.llm_enriched, false);
		assert.equal(fallback.overview.slug, baseSpec.overview.slug);
	});

	it('enrichWithVisionAgy merges structured vision JSON without overwriting measured hexes/URLs and handles errors gracefully', async () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-agy-'));
		try {
			const mockAgy = path.join(tmpDir, 'mock-agy.mjs');
			const visionPayload = {
				brand_name: 'Linear',
				tagline: 'Plan and build products',
				page_type_category: 'Product Marketing',
				page_type: 'Landing Page',
				industry: 'Developer Tools',
				primary_purpose: 'Convert software teams into trial signups',
				main_cta: 'Start building',
				keywords: ['obsidian', 'precision', 'issue-tracker'],
				copy_tone: 'Crisp, restrained, engineering-first',
				visual_highlights: ['Hairline grid frames', 'Subtle indigo rim glow'],
				accent_strategy: 'Restrained indigo signal reserved for focus and status.',
				target_audience: 'Engineering leaders and product teams',
				executive_synthesis: 'Linear pairs obsidian planes with razor-sharp Linear Display headlines and SF Mono metadata.',
				style_classification: {
					primary: 'Dark Technical Minimalism',
					primary_rationale: {
						color: 'Deep #08090a ground with low-glare neutral tiers',
						typography: 'Tightly tracked Linear Display with tabular SF Mono',
						shape: 'Crisp 8px-12px radii',
						texture: 'Matte planes with subtle frosted chrome',
						layout: 'Structured modular bento sections',
					},
					secondary: 'Swiss Modular Grid',
					secondary_rationale: {
						color: 'Achromatic dominance',
						typography: 'Strict modular scale',
						shape: 'Aligned hairline frames',
						texture: 'Zero skeuomorphism',
						layout: '3-column feature rhythm',
					},
					contemporary_aesthetic: 'Precision developer craft',
					forensic_evidence: 'Measured 1px borders and tight -0.03em hero tracking.',
					key_differentiator: 'Quiet obsidian depth without neon overload.',
				},
				colour_insights: ['Grounded obsidian canvas elevates luminous white headlines.'],
				typography_insights: ['Linear Display anchors hero scale at 56px.'],
				surface_highlights: ['Frosted top bar separates scrolling bands cleanly.'],
				motion_insights: ['Subtle 150ms hover transitions preserve tool-like speed.'],
				data_display_tiles: [{ title: 'Issue Queue Card', description: 'Compact row with status icon and mono key', layout: 'row' }],
				page_sections: [
					{
						name: 'Top Navigation',
						layout_summary: 'Sticky single-row bar with logo, 6 links, and CTA',
						heading: 'Top Navigation',
						subheadline: '',
						components: [{ type: 'navigation_bar', title: 'Global Header', notes: 'Translucent blur' }],
					},
					{
						name: 'Hero Stage',
						layout_summary: 'Centered headline above product preview',
						heading: 'Plan and build products',
						subheadline: 'Purpose-built for modern teams',
						components: [{ type: 'hero_cta', title: 'Primary CTA', notes: 'High-contrast white button' }],
					},
				],
				ascii_wireframe: '+------------------+\n| [LINEAR]   [CTA] |\n+------------------+\n|   HERO STAGE     |\n+------------------+',
				// Attempted hallucinated fields that must NOT overwrite measured ground hex or URL
				ground_hex: '#ff00ff',
				source_url: 'https://hallucinated.example.com',
			};
			fs.writeFileSync(
				mockAgy,
				`#!/usr/bin/env node\nconsole.log(JSON.stringify({ result: JSON.stringify(${JSON.stringify(visionPayload)}) }));\n`,
				{ mode: 0o755 },
			);

			const heroPath = path.join(tmpDir, 'hero.png');
			fs.writeFileSync(heroPath, Buffer.from('fake-png'));
			const rawDom = buildLinearLikeRawDom();
			const baseSpec = synthesizeBrandSystem(rawDom, { slug: 'linear-v2' });

			const enriched = await enrichWithVisionAgy(baseSpec, rawDom, { hero: heroPath }, {
				agyBin: mockAgy,
				model: 'gemini-4-hydrogen-low',
			});

			assert.equal(enriched.llm_enriched, true);
			assert.equal(enriched.vision_model, 'gemini-4-hydrogen-low');
			assert.equal(enriched.overview.brand_name, 'Linear');
			assert.equal(enriched.brand_identity.style_classification.primary, 'Dark Technical Minimalism');
			assert.equal(enriched.colours.baseline.ground, '#08090a', 'must preserve measured ground hex');
			assert.equal(enriched.profile.source_url, 'https://linear.app', 'must preserve measured source URL');
			assert.equal(enriched.page_sections[0].name, 'Top Navigation');
			assert.equal(enriched.data_display.tiles[0].title, 'Issue Queue Card');
			assert.ok(enriched.layout.layout_template.includes('[LINEAR]'));

			const missing = await enrichWithVisionAgy(baseSpec, rawDom, { hero: heroPath }, {
				agyBin: path.join(tmpDir, 'nonexistent-agy'),
			});
			assert.equal(missing.llm_enriched, false);
			assert.ok(missing.vision_error);
			assert.equal(missing.colours.baseline.ground, '#08090a');
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});

	it('crawlUrl rejects SSRF URLs cleanly before launching browser', async () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-ssrf-'));
		try {
			const res = await crawlUrl('http://169.254.169.254/latest/meta-data/', tmpDir);
			assert.equal(res.ok, false);
			assert.equal(res.status, 'invalid_url');
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});

describe('taste_vision_reextract resumable runner', () => {
	it('skips resumed v2 llm_enriched slugs and keeps existing capture when live crawl fails', async () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-reextract-'));
		try {
			const refsDir = path.join(tmpDir, 'references');
			const progressPath = path.join(tmpDir, 'progress.json');

			// Slug 1: already v2 + llm_enriched -> skipped on --resume
			const doneDir = path.join(refsDir, 'already-v2');
			fs.mkdirSync(path.join(doneDir, 'crawl'), { recursive: true });
			const doneSpec = { ...synthesizeBrandSystem(buildLinearLikeRawDom(), { slug: 'already-v2' }), llm_enriched: true, vision_model: 'gemini-4-hydrogen-low' };
			fs.writeFileSync(path.join(doneDir, 'brand-system.json'), JSON.stringify(doneSpec));

			// Slug 2: v1 with existing raw-dom.json + hero.png; crawl will fail -> zero data loss, still runs vision!
			const keepDir = path.join(refsDir, 'keep-on-crawl-fail');
			fs.mkdirSync(path.join(keepDir, 'crawl'), { recursive: true });
			const keepRaw = buildLinearLikeRawDom();
			keepRaw.meta.url = 'https://linear.app';
			fs.writeFileSync(path.join(keepDir, 'raw-dom.json'), JSON.stringify(keepRaw));
			fs.writeFileSync(path.join(keepDir, 'crawl', 'hero.png'), Buffer.from('existing-hero'));

			const mockCrawl = async () => ({ ok: false, status: 'blocked_challenge', reason: 'cf-turnstile' });
			const mockVision = async (spec) => ({ ...spec, llm_enriched: true, vision_model: 'mock-vision' });

			const report = await runVisionReextract({
				referencesDir: refsDir,
				stage: 'all',
				resume: true,
				concurrency: 2,
				progressPath,
				rebuildIndex: true,
			}, { crawlFn: mockCrawl, visionFn: mockVision });

			assert.equal(report.skipped, 1);
			assert.equal(report.succeeded, 1);
			assert.equal(report.crawl_fallbacks, 1);
			assert.ok(fs.existsSync(progressPath));
			assert.ok(fs.existsSync(path.join(refsDir, 'index.json')));
			assert.equal(fs.readFileSync(path.join(keepDir, 'crawl', 'hero.png'), 'utf8'), 'existing-hero');
			const upgraded = JSON.parse(fs.readFileSync(path.join(keepDir, 'brand-system.json'), 'utf8'));
			assert.equal(upgraded.schema_version, 2);
			assert.equal(upgraded.llm_enriched, true);
			assert.equal(upgraded.vision_model, 'mock-vision');
			assert.equal(upgraded.overview.brand_name, 'Linear');
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});

describe('taste_index v2 Style Graph, quality priors & synonym search', () => {
	it('builds v2 index with similar_slugs, tournament golden flags, votes, synonym/color search, and discovery pick', () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-idx-'));
		try {
			const refsDir = path.join(tmpDir, 'references');
			const soraRoot = tmpDir;
			fs.mkdirSync(path.join(soraRoot, 'tournaments'), { recursive: true });
			fs.mkdirSync(path.join(soraRoot, 'votes'), { recursive: true });

			const darkSpec = synthesizeBrandSystem(buildLinearLikeRawDom(), {
				slug: 'obsidian-issue-tracker',
				archetype: 'dark-technical',
				vertical: 'Productivity & SaaS',
				best_for: 'engineering issue trackers, dark SaaS dashboards',
			});

			const gpuRaw = buildLinearLikeRawDom();
			gpuRaw.meta.ogSiteName = 'Modal';
			gpuRaw.meta.url = 'https://modal.com';
			gpuRaw.meta.title = 'Modal – High-performance AI infrastructure';
			gpuRaw.paletteClusters = [
				{ hex: '#090a0b', rgba: 'rgba(9,10,11,1)', count: 40, role: 'ground', areaRatio: 0.68 },
				{ hex: '#141715', rgba: 'rgba(20,23,21,1)', count: 22, role: 'surface', areaRatio: 0.18 },
				{ hex: '#f4f7f5', rgba: 'rgba(244,247,245,1)', count: 30, role: 'ink', areaRatio: 0.08 },
				{ hex: '#7bee6b', rgba: 'rgba(123,238,107,1)', count: 14, role: 'accent', areaRatio: 0.06 },
			];
			gpuRaw.typography.titles[0].fontFamily = 'Goga, Inter, sans-serif';
			const gpuSpec = {
				...synthesizeBrandSystem(gpuRaw, {
					slug: 'serverless-gpu-console',
					archetype: 'dark-technical',
					vertical: 'Developer Tools',
					best_for: 'terminal CLI and GPU inference cloud',
				}),
				llm_enriched: true,
			};

			const warmRaw = buildLinearLikeRawDom();
			warmRaw.meta.ogSiteName = 'Atelier';
			warmRaw.meta.title = 'Warm Paper Atelier';
			warmRaw.paletteClusters = [
				{ hex: '#faf6f0', rgba: 'rgba(250,246,240,1)', count: 50, role: 'ground', areaRatio: 0.72 },
				{ hex: '#f2ece2', rgba: 'rgba(242,236,226,1)', count: 20, role: 'surface', areaRatio: 0.16 },
				{ hex: '#1c1917', rgba: 'rgba(28,25,23,1)', count: 30, role: 'ink', areaRatio: 0.08 },
				{ hex: '#d97757', rgba: 'rgba(217,119,87,1)', count: 12, role: 'accent', areaRatio: 0.04 },
			];
			warmRaw.typography.titles[0].fontFamily = 'Newsreader, Georgia, serif';
			const lightSpec = synthesizeBrandSystem(warmRaw, {
				slug: 'ivory-serif-research',
				archetype: 'light-editorial',
				vertical: 'AI & Agents',
				best_for: 'editorial essays, warm ivory reading apps',
			});

			for (const spec of [darkSpec, gpuSpec, lightSpec]) {
				const dir = path.join(refsDir, spec.overview.slug);
				fs.mkdirSync(dir, { recursive: true });
				fs.writeFileSync(path.join(dir, 'brand-system.json'), JSON.stringify(spec, null, 2));
				fs.writeFileSync(path.join(dir, 'taste-card.md'), renderTasteCardMarkdown(spec));
			}

			fs.writeFileSync(path.join(soraRoot, 'tournaments', 'latest.json'), JSON.stringify({
				golden_winners: [{ slug: 'serverless-gpu-console', rank: 1 }],
			}));
			fs.writeFileSync(
				path.join(soraRoot, 'votes', 'human-lead.votes.jsonl'),
				[
					JSON.stringify({ subject_type: 'reference', expert_role: 'design_lead', winner_id: 'serverless-gpu-console', loser_id: 'obsidian-issue-tracker' }),
				].join('\n') + '\n',
			);

			const labDark = hexToOklab('#08090a');
			const labLight = hexToOklab('#faf6f0');
			assert.ok(labDark.L < 0.2 && labLight.L > 0.9);

			const desc = computePaletteDescriptor(darkSpec);
			assert.ok(Array.isArray(desc.palette_vec) && desc.palette_vec.length === 12);

			const index = buildReferenceIndex(refsDir, { soraLabRoot: soraRoot });
			assert.equal(index.version, 2);
			assert.equal(index.count, 3);
			assert.ok(fs.existsSync(path.join(refsDir, 'index.json')));

			const gpuEntry = index.entries.find((e) => e.slug === 'serverless-gpu-console');
			assert.equal(gpuEntry.brand_name, 'Modal');
			assert.equal(gpuEntry.display_font, 'Goga');
			assert.equal(gpuEntry.is_golden, true);
			assert.equal(gpuEntry.golden_rank, 1);
			assert.ok(gpuEntry.human_mu > 1500);
			assert.ok(Array.isArray(gpuEntry.palette_5) && gpuEntry.palette_5.length >= 4);
			assert.ok(Array.isArray(gpuEntry.similar_slugs) && gpuEntry.similar_slugs.includes('obsidian-issue-tracker'));

			const cliGreenResults = searchReferenceIndex(index, 'cli green obsidian', { limit: 2 });
			assert.equal(cliGreenResults[0].slug, 'serverless-gpu-console');
			assert.ok(cliGreenResults[0].why_it_matches && cliGreenResults[0].why_it_matches.length > 5);
			assert.ok(['strong', 'good', 'related'].includes(cliGreenResults[0].matchTier));

			const withDiscovery = searchReferenceIndex(index, 'obsidian tracker', { limit: 2, includeDiscovery: true });
			assert.ok(withDiscovery.some((r) => r.matchTier === 'discovery'), 'expected discovery neighbor from similar_slugs');

			const serifResults = searchReferenceIndex(index, 'editorial serif warm', {
				mode: 'light',
				targetColor: '#faf6f0',
				includeDiscovery: false,
			});
			assert.equal(serifResults[0].slug, 'ivory-serif-research');
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});

describe('taste_batch_extract resume and reserve swap', () => {
	it('skips resumed slugs and swaps blocked primary seeds with reserve entries', async () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-batch-'));
		try {
			const seedsPath = path.join(tmpDir, 'seeds.json');
			const outDir = path.join(tmpDir, 'out');
			fs.mkdirSync(path.join(outDir, 'already-done'), { recursive: true });
			const preSpec = synthesizeBrandSystem(buildLinearLikeRawDom(), { slug: 'already-done' });
			fs.writeFileSync(path.join(outDir, 'already-done', 'brand-system.json'), JSON.stringify(preSpec));
			fs.writeFileSync(path.join(outDir, 'already-done', 'taste-card.md'), renderTasteCardMarkdown(preSpec));

			fs.writeFileSync(seedsPath, JSON.stringify({
				version: 1,
				primary: [
					{ slug: 'already-done', url: 'https://done.example.com', vertical: 'AI & Agents', archetype: 'dark-technical', best_for: 'done', source: 'catalog_75', calibrate5: false },
					{ slug: 'blocked-site', url: 'https://blocked.example.com', vertical: 'AI & Agents', archetype: 'dark-technical', best_for: 'blocked', source: 'catalog_75', calibrate5: true },
				],
				reserve: [
					{ slug: 'reserve-good', url: 'https://reserve.example.com', vertical: 'AI & Agents', archetype: 'dark-technical', best_for: 'reserve', source: 'reserve', calibrate5: false },
				],
			}));

			const fakeCrawl = async (url, targetDir) => {
				if (url.includes('blocked.example.com')) {
					return { ok: false, status: 'blocked_challenge', reason: 'cf-turnstile' };
				}
				fs.mkdirSync(path.join(targetDir, 'crawl'), { recursive: true });
				const rawDom = buildLinearLikeRawDom();
				rawDom.meta.url = url;
				fs.writeFileSync(path.join(targetDir, 'raw-dom.json'), JSON.stringify(rawDom));
				return { ok: true, status: 'ok', rawDom, rawDomPath: path.join(targetDir, 'raw-dom.json') };
			};

			const report = await runBatchExtract({
				seeds: seedsPath,
				out: outDir,
				resume: true,
				offlineSynth: true,
				concurrency: 2,
			}, { crawlFn: fakeCrawl });

			assert.equal(report.resumed, 1);
			assert.equal(report.blocked, 1);
			assert.equal(report.swapped_from_reserve, 1);
			assert.equal(report.succeeded, 1);
			assert.ok(fs.existsSync(path.join(outDir, 'reserve-good', 'brand-system.json')));
			assert.ok(fs.existsSync(path.join(outDir, 'index.json')));
			assert.ok(fs.existsSync(path.join(outDir, 'batch-report.json')));

			const calOnly = await runBatchExtract({
				seeds: seedsPath,
				out: outDir,
				calibrate5: true,
				offlineSynth: true,
				concurrency: 1,
			}, { crawlFn: fakeCrawl });
			assert.equal(calOnly.requested, 1);
			assert.equal(calOnly.blocked, 1);
		} finally {
			fs.rmSync(tmpDir, { recursive: true, force: true });
		}
	});
});

describe('SVG integrity and social href helpers', () => {
	it('keeps complete SVGs within size limit and drops truncated or oversized XML', () => {
		const small = '<svg viewBox="0 0 24 24"><path d="M0 0h24"/></svg>';
		assert.equal(safeInlineSvg(small, 4096), small);
		assert.equal(safeInlineSvg('<svg viewBox="0 0 24 24"><path d="M0 0', 4096), null);
		const huge = `<svg viewBox="0 0 24 24">${'a'.repeat(5000)}</svg>`;
		assert.equal(safeInlineSvg(huge, 4096), null);
		assert.equal(safeInlineSvg('', 4096), null);
		assert.equal(safeInlineSvg(null, 4096), null);
	});

	it('detects social profile hrefs so header logo picker skips Discord/GitHub icons', () => {
		assert.equal(isSocialHref('https://discord.gg/playcanvas'), true);
		assert.equal(isSocialHref('https://github.com/playcanvas/engine'), true);
		assert.equal(isSocialHref('https://x.com/playcanvas'), true);
		assert.equal(isSocialHref('https://twitter.com/playcanvas'), true);
		assert.equal(isSocialHref('https://www.linkedin.com/company/playcanvas'), true);
		assert.equal(isSocialHref('https://youtube.com/@playcanvas'), true);
		assert.equal(isSocialHref('/'), false);
		assert.equal(isSocialHref('https://playcanvas.com/'), false);
		assert.equal(isSocialHref(''), false);
	});
});
