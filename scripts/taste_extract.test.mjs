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
} from './taste_extract_crawl.mjs';
import {
	CANONICAL_MODULES,
	synthesizeBrandSystem,
	enrichWithLlm,
	renderTasteCardMarkdown,
	sanitizeBrandAndFonts,
} from './taste_extract_synth.mjs';
import {
	hexToOklab,
	computePaletteDescriptor,
	buildReferenceIndex,
	searchReferenceIndex,
} from './taste_index.mjs';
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
			{ id: 'icon-1', group: 'navigation', viewBox: '0 0 16 16', width: 16, height: 16, pathCount: 2, hash: 'h1' },
			{ id: 'icon-2', group: 'feature', viewBox: '0 0 24 24', width: 24, height: 24, pathCount: 3, hash: 'h2' },
		],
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
			images: [{ src: 'https://linear.app/hero-ui.webp', alt: 'Product roadmap board', width: 1200, height: 760 }],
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

describe('taste_extract_synth 13-module synthesis & anonymization', () => {
	it('synthesizes all 13 canonical modules + media, ASCII wireframe, and zero-leak taste-card.md', () => {
		const rawDom = buildLinearLikeRawDom();
		const spec = synthesizeBrandSystem(rawDom, {
			slug: 'obsidian-issue-tracker',
			archetype: 'dark-technical',
			vertical: 'Productivity & SaaS',
			best_for: 'engineering issue trackers, dark SaaS dashboards',
		});

		assert.equal(CANONICAL_MODULES.length, 13);
		for (const mod of CANONICAL_MODULES) {
			assert.ok(spec[mod] !== undefined && spec[mod] !== null, `missing module: ${mod}`);
		}
		assert.ok(spec.media && spec.media.website_assets && spec.media.logos, 'missing media module');

		// Brand identity forensic structure
		assert.ok(spec.brand_identity.style_classification.primary);
		assert.ok(spec.brand_identity.style_classification.forensic_evidence);
		assert.ok(spec.brand_identity.style_classification.key_differentiator);

		// Layout ASCII wireframe
		assert.ok(typeof spec.layout.layout_template === 'string' && spec.layout.layout_template.includes('+--'));

		// No proprietary font or brand leaks in synthesized spec text or taste-card.md
		const cardMd = renderTasteCardMarkdown(spec);
		assert.ok(cardMd.startsWith('# Taste Card:'));
		assert.ok(cardMd.includes('```css'));
		assert.ok(cardMd.includes('Inter'), 'expected Linear Display/Text to swap to Inter');
		assert.ok(cardMd.includes('JetBrains Mono'), 'expected SF Mono / Berkeley Mono to swap to JetBrains Mono');

		const leakedTerms = ['Linear Display', 'Linear Text', 'SF Mono', 'Berkeley Mono', 'linear.app'];
		for (const leak of leakedTerms) {
			assert.equal(cardMd.toLowerCase().includes(leak.toLowerCase()), false, `taste-card leaked ${leak}`);
		}
		assert.equal(/\bLinear\b/i.test(cardMd), false, 'taste-card leaked brand name Linear');
		assert.equal(/\bLinear\b/i.test(JSON.stringify(spec.brand_identity)), false, 'brand_identity leaked Linear');
	});

	it('enrichWithLlm parses OpenAI-compatible response and falls back cleanly on error', async () => {
		const rawDom = buildLinearLikeRawDom();
		const baseSpec = synthesizeBrandSystem(rawDom, { slug: 'obsidian-issue-tracker' });

		// Start tiny mock OpenAI-compatible endpoint
		const server = http.createServer((req, res) => {
			if (req.url === '/v1/chat/completions' && req.method === 'POST') {
				res.writeHead(200, { 'content-type': 'application/json' });
				res.end(JSON.stringify({
					choices: [{
						message: {
							content: JSON.stringify({
								executive_synthesis: 'Precision dark workspace inspired by Linear using SF Mono.',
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
			const enriched = await enrichWithLlm(baseSpec, rawDom, {}, `http://127.0.0.1:${port}`);
			assert.equal(enriched.llm_enriched, true);
			// Must scrub leaked brand/font names from LLM response!
			assert.equal(/\bLinear\b/i.test(enriched.brand_identity.executive_synthesis), false);
			assert.equal(/SF Mono/i.test(enriched.brand_identity.executive_synthesis), false);
			assert.ok(enriched.brand_identity.executive_synthesis.includes('JetBrains Mono'));
		} finally {
			server.closeAllConnections?.();
			server.close();
		}

		// Fallback on unreachable URL
		const fallback = await enrichWithLlm(baseSpec, rawDom, {}, 'http://127.0.0.1:1');
		assert.equal(fallback.llm_enriched, false);
		assert.equal(fallback.overview.slug, baseSpec.overview.slug);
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

describe('taste_index OKLab descriptor & searchReferenceIndex ranking', () => {
	it('computes OKLab descriptors, builds index.json, and ranks visual + text matches cleanly', () => {
		const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'taste-idx-'));
		try {
			const darkSpec = synthesizeBrandSystem(buildLinearLikeRawDom(), {
				slug: 'obsidian-issue-tracker',
				archetype: 'dark-technical',
				vertical: 'Productivity & SaaS',
				best_for: 'engineering issue trackers, dark SaaS dashboards',
			});

			const warmRaw = buildLinearLikeRawDom();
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

			for (const spec of [darkSpec, lightSpec]) {
				const dir = path.join(tmpDir, spec.overview.slug);
				fs.mkdirSync(dir, { recursive: true });
				fs.writeFileSync(path.join(dir, 'brand-system.json'), JSON.stringify(spec, null, 2));
				fs.writeFileSync(path.join(dir, 'taste-card.md'), renderTasteCardMarkdown(spec));
			}

			const labDark = hexToOklab('#08090a');
			const labLight = hexToOklab('#faf6f0');
			assert.ok(labDark.L < 0.2 && labLight.L > 0.9);

			const desc = computePaletteDescriptor(darkSpec);
			assert.ok(Array.isArray(desc.palette_vec) && desc.palette_vec.length >= 8);

			const index = buildReferenceIndex(tmpDir);
			assert.equal(index.count, 2);
			assert.ok(fs.existsSync(path.join(tmpDir, 'index.json')));

			const darkResults = searchReferenceIndex(index, 'dark issue dashboard', {
				mode: 'dark',
				targetColor: '#0a0b0d',
			});
			assert.equal(darkResults[0].slug, 'obsidian-issue-tracker');
			assert.ok(['strong', 'good', 'related', 'discovery'].includes(darkResults[0].matchTier));

			const serifResults = searchReferenceIndex(index, 'ivory editorial serif', {
				mode: 'light',
				targetColor: '#faf6f0',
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
