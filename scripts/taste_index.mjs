#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

function srgbChannelToLinear(c) {
	const v = c / 255;
	return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
}

/**
 * Convert 8-bit sRGB channels to OKLab `{ L, a, b }`.
 */
export function rgbToOklab(r, g, b) {
	const lr = srgbChannelToLinear(r);
	const lg = srgbChannelToLinear(g);
	const lb = srgbChannelToLinear(b);

	const l = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb);
	const m = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb);
	const s = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb);

	return {
		L: 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
		a: 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
		b: 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
	};
}

/**
 * Parse a `#RRGGBB` or `#RGB` hex string and convert to OKLab `{ L, a, b }`.
 */
export function hexToOklab(hex = '#808080') {
	let clean = String(hex || '').trim().replace(/^#/, '');
	if (clean.length === 3) {
		clean = clean.split('').map((ch) => ch + ch).join('');
	}
	if (!/^[0-9a-f]{6}$/i.test(clean)) {
		return rgbToOklab(128, 128, 128);
	}
	const r = Number.parseInt(clean.slice(0, 2), 16);
	const g = Number.parseInt(clean.slice(2, 4), 16);
	const b = Number.parseInt(clean.slice(4, 6), 16);
	return rgbToOklab(r, g, b);
}

function oklabDistance(c1, c2) {
	const dL = c1.L - c2.L;
	const da = c1.a - c2.a;
	const db = c1.b - c2.b;
	return Math.sqrt(dL * dL + da * da + db * db);
}

function l2Normalize(vec) {
	const norm = Math.sqrt(vec.reduce((sum, x) => sum + x * x, 0)) || 1;
	return vec.map((x) => Number((x / norm).toFixed(4)));
}

function cosineSimilarity(v1, v2) {
	const len = Math.min(v1.length, v2.length);
	let dot = 0;
	let n1 = 0;
	let n2 = 0;
	for (let i = 0; i < len; i++) {
		dot += v1[i] * v2[i];
		n1 += v1[i] * v1[i];
		n2 += v2[i] * v2[i];
	}
	const denom = Math.sqrt(n1) * Math.sqrt(n2);
	return denom > 0 ? dot / denom : 0;
}

/**
 * Compute a compact 12-dim OKLab palette histogram descriptor from a BrandSystemSpec.
 * Bins: [4 lightness quartiles, 4 hue quadrants weighted by chroma, ground L/a/b, accent L/a/b-chroma] -> normalized 12-dim vector.
 */
export function computePaletteDescriptor(brandSystem = {}) {
	const baseline = brandSystem.colours?.baseline || {};
	const secondary = brandSystem.colours?.secondary || [];
	const weightedSwatches = [
		{ hex: baseline.ground || '#ffffff', weight: 0.48 },
		{ hex: baseline.surface || '#f5f5f4', weight: 0.22 },
		{ hex: baseline.ink || '#111111', weight: 0.14 },
		{ hex: baseline.accent || '#2563eb', weight: 0.10 },
		...secondary.slice(0, 4).map((s) => ({ hex: s.hex, weight: Math.max(0.02, Number(s.area_ratio) || 0.03) })),
	];

	// 4 lightness bins + 4 hue-angle bins + 4 Lab summary features = 12 dims
	const vec = new Array(12).fill(0);
	for (const sw of weightedSwatches) {
		const lab = hexToOklab(sw.hex);
		const lBin = Math.min(3, Math.max(0, Math.floor(lab.L * 4)));
		vec[lBin] += sw.weight;

		const chroma = Math.sqrt(lab.a * lab.a + lab.b * lab.b);
		if (chroma > 0.02) {
			const angle = Math.atan2(lab.b, lab.a); // [-pi, pi]
			const hBin = Math.min(3, Math.max(0, Math.floor(((angle + Math.PI) / (2 * Math.PI)) * 4)));
			vec[4 + hBin] += sw.weight * Math.min(1, chroma * 4);
		}
	}

	const gLab = hexToOklab(baseline.ground || '#ffffff');
	const aLab = hexToOklab(baseline.accent || '#2563eb');
	vec[8] = gLab.L;
	vec[9] = aLab.L;
	vec[10] = aLab.a + 0.4;
	vec[11] = aLab.b + 0.4;

	return {
		palette_vec: l2Normalize(vec),
		oklab_ground: { L: Number(gLab.L.toFixed(4)), a: Number(gLab.a.toFixed(4)), b: Number(gLab.b.toFixed(4)) },
		oklab_accent: { L: Number(aLab.L.toFixed(4)), a: Number(aLab.a.toFixed(4)), b: Number(aLab.b.toFixed(4)) },
		ground_hex: baseline.ground || '#ffffff',
		accent_hex: baseline.accent || '#2563eb',
		mode: baseline.mode || (gLab.L < 0.5 ? 'dark' : 'light'),
	};
}

/**
 * Compute headline-to-body and label-to-body typography ratios plus font flags.
 */
export function computeTypographyRatios(brandSystem = {}) {
	const typo = brandSystem.typography || {};
	const parsePx = (v, fallback) => {
		const num = Number.parseFloat(String(v || ''));
		return Number.isFinite(num) && num > 0 ? num : fallback;
	};
	const titlePx = parsePx(typo.titles?.[0]?.font_size, 48);
	const bodyPx = parsePx(typo.paragraphs?.[0]?.font_size, 16);
	const labelPx = parsePx(typo.labels?.[0]?.font_size, 12);
	const displayFont = typo.highlights?.display_font || 'Inter';
	const bodyFont = typo.highlights?.body_font || 'Inter';
	const monoFont = typo.highlights?.mono_font || 'JetBrains Mono';

	return {
		title_to_body_ratio: Number((titlePx / bodyPx).toFixed(2)),
		label_to_body_ratio: Number((labelPx / bodyPx).toFixed(2)),
		has_serif: /serif|newsreader|fraunces|lora|merriweather|playfair/i.test(`${displayFont} ${bodyFont}`),
		has_mono: Boolean(monoFont),
		display_font: displayFont,
		body_font: bodyFont,
		mono_font: monoFont,
	};
}

function deriveTierFromVotes(slug, votes = {}) {
	const voteInfo = votes[slug];
	if (voteInfo && typeof voteInfo === 'object') {
		if (voteInfo.tier) return voteInfo.tier;
		if (Number(voteInfo.score) >= 4.5) return 'S';
		if (Number(voteInfo.score) >= 4.0) return 'A';
		if (Number(voteInfo.score) >= 3.2) return 'B';
		return 'C';
	}
	return 'A';
}

/**
 * Scan a references output directory and build `<referencesDir>/index.json`.
 */
export function buildReferenceIndex(referencesDir, options = {}) {
	const resolvedDir = path.resolve(referencesDir);
	const votesPath = options.votesPath || path.join(resolvedDir, 'votes.json');
	let votes = options.votes || {};
	if (!options.votes && fs.existsSync(votesPath)) {
		try {
			votes = JSON.parse(fs.readFileSync(votesPath, 'utf8'));
		} catch {
			votes = {};
		}
	}

	const entries = [];
	if (fs.existsSync(resolvedDir)) {
		const subdirs = fs.readdirSync(resolvedDir, { withFileTypes: true }).filter((d) => d.isDirectory());
		for (const dir of subdirs) {
			const specPath = path.join(resolvedDir, dir.name, 'brand-system.json');
			if (!fs.existsSync(specPath)) continue;
			try {
				const spec = JSON.parse(fs.readFileSync(specPath, 'utf8'));
				const ov = spec.overview || {};
				const slug = ov.slug || dir.name;
				const paletteDesc = computePaletteDescriptor(spec);
				const typoRatios = computeTypographyRatios(spec);
				const tags = Array.from(new Set([
					ov.mode || paletteDesc.mode,
					ov.archetype,
					ov.vertical,
					...(spec.brand_identity?.keywords || []),
					typoRatios.has_serif ? 'serif' : 'sans',
				].filter(Boolean).map((t) => String(t).toLowerCase())));

				entries.push({
					slug,
					title: ov.title || slug,
					vertical: ov.vertical || 'Productivity & SaaS',
					archetype: ov.archetype || 'dark-technical',
					mode: paletteDesc.mode,
					best_for: ov.best_for || '',
					tags,
					tier: deriveTierFromVotes(slug, votes),
					...paletteDesc,
					typography_ratios: typoRatios,
					brand_system_path: path.join(dir.name, 'brand-system.json'),
					taste_card_path: path.join(dir.name, 'taste-card.md'),
				});
			} catch {
				// Skip malformed brand-system.json
			}
		}
	}

	entries.sort((a, b) => a.slug.localeCompare(b.slug));
	const index = {
		version: 1,
		generatedAt: new Date().toISOString(),
		count: entries.length,
		entries,
	};
	fs.mkdirSync(resolvedDir, { recursive: true });
	fs.writeFileSync(path.join(resolvedDir, 'index.json'), JSON.stringify(index, null, 2));
	return index;
}

function classifyMatchTier(score) {
	if (score >= 0.72) return 'strong';
	if (score >= 0.50) return 'good';
	if (score >= 0.30) return 'related';
	return 'discovery';
}

const TIER_BONUS = { S: 0.08, A: 0.04, B: 0.01, C: 0 };

/**
 * Search the reference index by text query, style filters, and OKLab color/palette similarity.
 */
export function searchReferenceIndex(index, query = '', opts = {}) {
	const entries = Array.isArray(index?.entries) ? index.entries : [];
	const tokens = String(query || '')
		.toLowerCase()
		.split(/[\s,;:]+/)
		.map((t) => t.trim())
		.filter((t) => t.length >= 2);

	const filtered = entries.filter((entry) => {
		if (opts.mode && entry.mode !== opts.mode) return false;
		if (opts.archetype && entry.archetype !== opts.archetype) return false;
		if (opts.vertical && entry.vertical.toLowerCase() !== String(opts.vertical).toLowerCase()) return false;
		if (opts.hasSerif !== undefined && entry.typography_ratios?.has_serif !== opts.hasSerif) return false;
		return true;
	});

	const targetLab = opts.targetColor ? hexToOklab(opts.targetColor) : null;
	const targetVec = Array.isArray(opts.targetPaletteVec) ? opts.targetPaletteVec : null;

	const scored = filtered.map((entry) => {
		const haystack = [
			entry.slug,
			entry.title,
			entry.vertical,
			entry.archetype,
			entry.mode,
			entry.best_for,
			...(entry.tags || []),
			entry.typography_ratios?.display_font,
			entry.typography_ratios?.body_font,
		].join(' ').toLowerCase();

		let textScore = 0;
		if (tokens.length > 0) {
			let hits = 0;
			for (const tok of tokens) {
				if (haystack.includes(tok)) hits += 1;
			}
			textScore = hits / tokens.length;
		} else {
			textScore = 0.5;
		}

		let visualSimilarity = 0.5;
		if (targetVec && Array.isArray(entry.palette_vec)) {
			visualSimilarity = Math.max(0, cosineSimilarity(targetVec, entry.palette_vec));
		} else if (targetLab && entry.oklab_ground) {
			const distGround = oklabDistance(targetLab, entry.oklab_ground);
			const distAccent = entry.oklab_accent ? oklabDistance(targetLab, entry.oklab_accent) : 1;
			const bestDist = Math.min(distGround, distAccent);
			visualSimilarity = Math.max(0, Math.min(1, 1 - bestDist / 0.7));
		}

		const hasVisual = Boolean(targetVec || targetLab);
		const rawScore = hasVisual ? textScore * 0.55 + visualSimilarity * 0.45 : textScore;
		const score = Number(Math.min(1, rawScore + (TIER_BONUS[entry.tier] || 0)).toFixed(4));

		return {
			...entry,
			textScore: Number(textScore.toFixed(4)),
			visualSimilarity: Number(visualSimilarity.toFixed(4)),
			score,
			matchTier: classifyMatchTier(score),
		};
	});

	scored.sort((a, b) => b.score - a.score || a.slug.localeCompare(b.slug));
	return opts.limit ? scored.slice(0, Number(opts.limit)) : scored;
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
	const dir = path.resolve(String(args.dir || '.sora-lab/references'));
	const index = buildReferenceIndex(dir);
	if (args.query || args.mode || args.archetype || args.color) {
		const matches = searchReferenceIndex(index, String(args.query || ''), {
			mode: args.mode ? String(args.mode) : undefined,
			archetype: args.archetype ? String(args.archetype) : undefined,
			targetColor: args.color ? String(args.color) : undefined,
			limit: args.limit ? Number(args.limit) : 10,
		});
		console.log(JSON.stringify(matches, null, 2));
	} else {
		console.log(JSON.stringify({ ok: true, count: index.count, indexPath: path.join(dir, 'index.json') }, null, 2));
	}
}
