#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '..');

const SYNONYM_GROUPS = [
	['fun', 'playful', 'whimsical', 'friendly', 'bouncy', 'cheerful'],
	['dark', 'obsidian', 'noir', 'midnight', 'charcoal', 'low-light'],
	['light', 'bright', 'airy', 'paper', 'ivory', 'cream'],
	['minimal', 'quiet', 'clean', 'restrained', 'calm', 'simple', 'minimalist'],
	['editorial', 'serif', 'magazine', 'publishing', 'essay', 'journal', 'literary', 'press'],
	['terminal', 'cli', 'gpu', 'devtools', 'developer', 'console', 'infra', 'engineering', 'code'],
	['fintech', 'banking', 'finance', 'payments', 'neobank', 'crypto', 'treasury', 'wallet'],
	['ai', 'agent', 'agentic', 'llm', 'ml', 'inference', 'copilot', 'model'],
	['glass', 'frosted', 'translucent', 'blur', 'acrylic', 'glassmorphism'],
	['bento', 'grid', 'modular', 'tiles', 'dashboard', 'cards'],
	['luxury', 'premium', 'fashion', 'atelier', 'bespoke', 'monochrome'],
	['bold', 'brutalist', 'loud', 'punchy', 'vibrant', 'expressive'],
	['3d', 'webgl', 'canvas', 'shader', 'interactive', 'spatial'],
];

const SYNONYM_MAP = new Map();
for (const group of SYNONYM_GROUPS) {
	for (const word of group) {
		SYNONYM_MAP.set(word, group);
	}
}

const COLOR_WORDS = {
	green: '#22c55e',
	emerald: '#10b981',
	mint: '#4ade80',
	lime: '#84cc16',
	blue: '#3b82f6',
	indigo: '#6366f1',
	orange: '#f97316',
	coral: '#fb7185',
	purple: '#8b5cf6',
	violet: '#7c3aed',
	amber: '#f59e0b',
	yellow: '#eab308',
	red: '#ef4444',
	teal: '#14b8a6',
	cyan: '#06b6d4',
	cream: '#faf5eb',
	ivory: '#faf6f0',
	paper: '#f5f2eb',
	black: '#08090a',
	obsidian: '#08090a',
	white: '#ffffff',
};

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

	const vec = new Array(12).fill(0);
	for (const sw of weightedSwatches) {
		const lab = hexToOklab(sw.hex);
		const lBin = Math.min(3, Math.max(0, Math.floor(lab.L * 4)));
		vec[lBin] += sw.weight;

		const chroma = Math.sqrt(lab.a * lab.a + lab.b * lab.b);
		if (chroma > 0.02) {
			const angle = Math.atan2(lab.b, lab.a);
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

	const palette5 = [
		baseline.ground || '#ffffff',
		baseline.surface || '#f5f5f4',
		baseline.ink || '#111111',
		baseline.muted || '#6b7280',
		baseline.accent || '#2563eb',
	];

	return {
		palette_vec: l2Normalize(vec),
		palette_5: palette5,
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
		has_serif: /serif|newsreader|fraunces|lora|merriweather|playfair|garamond|georgia|editorial|tiempos/i.test(`${displayFont} ${bodyFont}`),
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

function resolveSoraLabRoot(resolvedDir, options = {}) {
	if (options.soraLabRoot) return path.resolve(options.soraLabRoot);
	const parent = path.dirname(resolvedDir);
	if (path.basename(parent) === '.sora-lab') return parent;
	return path.join(REPO_ROOT, '.sora-lab');
}

function loadGoldenMap(soraLabRoot) {
	const golden = new Map();
	const latestPath = path.join(soraLabRoot, 'tournaments', 'latest.json');
	if (!fs.existsSync(latestPath)) return golden;
	try {
		const data = JSON.parse(fs.readFileSync(latestPath, 'utf8'));
		const list = data.golden_winners || data.golden || data.golden_set || [];
		list.forEach((item, idx) => {
			const slug = typeof item === 'string' ? item : item?.slug;
			if (!slug) return;
			golden.set(slug, item?.rank ?? idx + 1);
		});
	} catch {
		// Ignore missing or unreadable tournament state
	}
	return golden;
}

function updateElo(map, winner, loser, k = 32) {
	const rw = map.get(winner) ?? 1500;
	const rl = map.get(loser) ?? 1500;
	const ew = 1 / (1 + 10 ** ((rl - rw) / 400));
	const el = 1 - ew;
	map.set(winner, rw + k * (1 - ew));
	map.set(loser, rl + k * (0 - el));
}

function loadVoteRatings(soraLabRoot) {
	const combined = new Map();
	const human = new Map();
	const ai = new Map();

	const leaderboardPath = path.join(soraLabRoot, 'portal-leaderboard.json');
	if (fs.existsSync(leaderboardPath)) {
		try {
			const lb = JSON.parse(fs.readFileSync(leaderboardPath, 'utf8'));
			for (const row of lb.entries || lb.rankings || []) {
				if (!row?.slug) continue;
				if (Number.isFinite(row.glicko_mu)) combined.set(row.slug, row.glicko_mu);
				if (Number.isFinite(row.human_mu)) human.set(row.slug, row.human_mu);
				if (Number.isFinite(row.ai_mu)) ai.set(row.slug, row.ai_mu);
			}
		} catch {
			// Fall back to jsonl replay
		}
	}

	const votesDir = path.join(soraLabRoot, 'votes');
	if (fs.existsSync(votesDir)) {
		const files = fs.readdirSync(votesDir).filter((f) => f.endsWith('.votes.jsonl')).sort();
		for (const file of files) {
			try {
				const lines = fs.readFileSync(path.join(votesDir, file), 'utf8').split('\n').filter(Boolean);
				for (const line of lines) {
					const evt = JSON.parse(line);
					if (evt.subject_type !== 'reference' || !evt.winner_id || !evt.loser_id) continue;
					const isAi = evt.expert_role === 'ai_judge' || String(evt.expert_id || '').startsWith('ai-judge');
					updateElo(combined, evt.winner_id, evt.loser_id, isAi ? 16 : 32);
					updateElo(isAi ? ai : human, evt.winner_id, evt.loser_id, 32);
				}
			} catch {
				// Ignore corrupt vote lines
			}
		}
	}

	return { combined, human, ai };
}

function collectComponentTypes(spec = {}) {
	const types = new Set();
	for (const sec of spec.page_sections || []) {
		for (const comp of sec.components || []) {
			if (comp?.type) types.add(String(comp.type).toLowerCase());
		}
	}
	if ((spec.structure?.accordion?.item_count || 0) > 0) types.add('accordion');
	if ((spec.navigation?.tabs || []).length > 0) types.add('tabs');
	if (spec.navigation?.announcement_bar) types.add('announcement_bar');
	if ((spec.data_display?.tiles || []).length > 0) types.add('data_tiles');
	if ((spec.media?.website_assets?.videos || []).length > 0) types.add('video');
	return Array.from(types);
}

function computeNeighborSimilarity(a, b) {
	const paletteSim = Math.max(0, cosineSimilarity(a.palette_vec || [], b.palette_vec || []));
	const modeBonus = a.mode === b.mode ? 0.22 : 0;
	const styleBonus = (a.style_primary && a.style_primary === b.style_primary ? 0.14 : 0)
		+ (a.archetype && a.archetype === b.archetype ? 0.08 : 0);
	const fontBonus = (a.display_font && a.display_font === b.display_font ? 0.10 : 0)
		+ (a.typography_ratios?.has_serif === b.typography_ratios?.has_serif ? 0.06 : 0);
	const verticalBonus = a.vertical === b.vertical ? 0.05 : 0;
	return paletteSim * 0.35 + modeBonus + styleBonus + fontBonus + verticalBonus;
}

function attachStyleGraph(entries) {
	for (const entry of entries) {
		const neighbors = entries
			.filter((other) => other.slug !== entry.slug)
			.map((other) => ({ slug: other.slug, sim: computeNeighborSimilarity(entry, other) }))
			.sort((x, y) => y.sim - x.sim || x.slug.localeCompare(y.slug))
			.slice(0, 6)
			.map((n) => n.slug);
		entry.similar_slugs = neighbors;
	}
}

/**
 * Scan a references output directory and build a v2 `<referencesDir>/index.json` with Style Graph neighbors and quality priors.
 */
export function buildReferenceIndex(referencesDir, options = {}) {
	const resolvedDir = path.resolve(referencesDir);
	const soraLabRoot = resolveSoraLabRoot(resolvedDir, options);
	const goldenMap = loadGoldenMap(soraLabRoot);
	const ratings = loadVoteRatings(soraLabRoot);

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
				const prof = spec.profile || {};
				const sc = spec.brand_identity?.style_classification || {};
				const slug = ov.slug || dir.name;
				const paletteDesc = computePaletteDescriptor(spec);
				const typoRatios = computeTypographyRatios(spec);
				const motionPatterns = Array.isArray(spec.motion_design?.pattern_tags) ? spec.motion_design.pattern_tags : [];
				const componentTypes = collectComponentTypes(spec);
				const keywords = Array.isArray(spec.brand_identity?.keywords) ? spec.brand_identity.keywords : [];
				const tags = Array.from(new Set([
					ov.mode || paletteDesc.mode,
					ov.archetype,
					ov.vertical,
					prof.industry,
					sc.primary,
					sc.secondary,
					...keywords,
					...motionPatterns,
					...componentTypes,
					typoRatios.has_serif ? 'serif' : 'sans',
				].filter(Boolean).map((t) => String(t).toLowerCase())));

				const goldenRank = goldenMap.get(slug) ?? null;
				const isGolden = goldenRank !== null;
				const glickoMu = Number((ratings.combined.get(slug) ?? 1500).toFixed(1));
				const humanMu = Number((ratings.human.get(slug) ?? 1500).toFixed(1));
				const aiMu = Number((ratings.ai.get(slug) ?? 1500).toFixed(1));

				entries.push({
					slug,
					brand_name: ov.brand_name || prof.brand_name || ov.title || slug,
					title: ov.title || slug,
					source_url: prof.source_url || null,
					vertical: ov.vertical || 'Productivity & SaaS',
					industry: prof.industry || ov.vertical || 'Productivity & SaaS',
					archetype: ov.archetype || 'dark-technical',
					mode: paletteDesc.mode,
					style_primary: sc.primary || ov.archetype || 'modern',
					style_secondary: sc.secondary || '',
					display_font: typoRatios.display_font,
					body_font: typoRatios.body_font,
					mono_font: typoRatios.mono_font,
					keywords,
					copy_tone: spec.brand_identity?.copy_tone || '',
					motion_patterns: motionPatterns,
					component_types: componentTypes,
					best_for: ov.best_for || '',
					tags,
					tier: isGolden ? 'S' : deriveTierFromVotes(slug, votes),
					...paletteDesc,
					typography_ratios: typoRatios,
					glicko_mu: glickoMu,
					human_mu: humanMu,
					ai_mu: aiMu,
					is_golden: isGolden,
					golden_rank: goldenRank,
					schema_version: spec.schema_version || 1,
					llm_enriched: Boolean(spec.llm_enriched),
					similar_slugs: [],
					brand_system_path: path.join(dir.name, 'brand-system.json'),
					taste_card_path: path.join(dir.name, 'taste-card.md'),
				});
			} catch {
				// Skip malformed brand-system.json
			}
		}
	}

	entries.sort((a, b) => a.slug.localeCompare(b.slug));
	attachStyleGraph(entries);

	const index = {
		version: 2,
		generatedAt: new Date().toISOString(),
		count: entries.length,
		entries,
	};
	fs.mkdirSync(resolvedDir, { recursive: true });
	fs.writeFileSync(path.join(resolvedDir, 'index.json'), JSON.stringify(index, null, 2));
	return index;
}

function classifyMatchTier(score) {
	if (score >= 0.70) return 'strong';
	if (score >= 0.48) return 'good';
	return 'related';
}

function detectQueryColors(tokens) {
	const found = [];
	for (const tok of tokens) {
		if (COLOR_WORDS[tok]) found.push({ word: tok, hex: COLOR_WORDS[tok] });
	}
	return found;
}

function computeQualityPrior(entry) {
	const humanNorm = Math.max(0, Math.min(1, ((entry.human_mu ?? 1500) - 1400) / 220));
	const glickoNorm = Math.max(0, Math.min(1, ((entry.glicko_mu ?? 1500) - 1400) / 250));
	const goldenBoost = entry.is_golden ? 0.35 : 0;
	return Math.min(1, humanNorm * 0.45 + glickoNorm * 0.3 + goldenBoost);
}

function computeV2Richness(entry) {
	let score = 0;
	if ((entry.schema_version || 1) >= 2) score += 0.45;
	if (entry.llm_enriched) score += 0.40;
	if ((entry.component_types || []).length > 0) score += 0.15;
	return Math.min(1, score);
}

function buildWhyItMatches(entry, matchedTokens, colorHits, opts) {
	const reasons = [];
	if (matchedTokens.length > 0) reasons.push(`matches ${matchedTokens.slice(0, 3).join(', ')}`);
	if (colorHits.length > 0) reasons.push(`${colorHits[0].word} palette affinity`);
	if (opts.mode && entry.mode === opts.mode) reasons.push(`${entry.mode} mode`);
	if (entry.is_golden) reasons.push(`golden #${entry.golden_rank}`);
	else if ((entry.human_mu ?? 1500) > 1510) reasons.push('high human vote rating');
	if (reasons.length === 0) reasons.push(`${entry.mode} ${entry.archetype} system`);
	return `${entry.brand_name || entry.title}: ${reasons.join(' · ')}`;
}

/**
 * Search the v2 reference index using synonym expansion, color-word detection, OKLab similarity, quality priors, and Style Graph discovery.
 */
export function searchReferenceIndex(index, query = '', opts = {}) {
	const entries = Array.isArray(index?.entries) ? index.entries : [];
	const bySlug = new Map(entries.map((e) => [e.slug, e]));
	const rawTokens = String(query || '')
		.toLowerCase()
		.split(/[\s,;:]+/)
		.map((t) => t.trim())
		.filter((t) => t.length >= 2);

	const detectedColors = detectQueryColors(rawTokens);
	const effectiveTargetLab = opts.targetColor
		? hexToOklab(opts.targetColor)
		: detectedColors.length > 0
			? hexToOklab(detectedColors[0].hex)
			: null;
	const targetVec = Array.isArray(opts.targetPaletteVec) ? opts.targetPaletteVec : null;

	const filtered = entries.filter((entry) => {
		if (opts.mode && entry.mode !== opts.mode) return false;
		if (opts.archetype && entry.archetype !== opts.archetype) return false;
		if (opts.vertical && String(entry.vertical || '').toLowerCase() !== String(opts.vertical).toLowerCase()) return false;
		if (opts.hasSerif !== undefined && entry.typography_ratios?.has_serif !== opts.hasSerif) return false;
		return true;
	});

	const scored = filtered.map((entry) => {
		const haystack = [
			entry.slug,
			entry.brand_name,
			entry.title,
			entry.vertical,
			entry.industry,
			entry.archetype,
			entry.style_primary,
			entry.style_secondary,
			entry.mode,
			entry.best_for,
			entry.copy_tone,
			...(entry.tags || []),
			...(entry.keywords || []),
			...(entry.motion_patterns || []),
			...(entry.component_types || []),
			entry.display_font,
			entry.body_font,
			entry.mono_font,
		].join(' ').toLowerCase();

		let semantic = 0.5;
		const matchedTokens = [];
		if (rawTokens.length > 0) {
			let hits = 0;
			for (const tok of rawTokens) {
				if (haystack.includes(tok)) {
					hits += 1;
					matchedTokens.push(tok);
				} else {
					const group = SYNONYM_MAP.get(tok);
					if (group && group.some((syn) => haystack.includes(syn))) {
						hits += 0.85;
						matchedTokens.push(tok);
					}
				}
			}
			semantic = Math.min(1, hits / rawTokens.length);
		}

		let visualSimilarity = opts.mode && entry.mode === opts.mode ? 0.75 : 0.45;
		if (targetVec && Array.isArray(entry.palette_vec)) {
			visualSimilarity = Math.max(0, cosineSimilarity(targetVec, entry.palette_vec));
		} else if (effectiveTargetLab && entry.oklab_ground) {
			const distGround = oklabDistance(effectiveTargetLab, entry.oklab_ground);
			const distAccent = entry.oklab_accent ? oklabDistance(effectiveTargetLab, entry.oklab_accent) : 1;
			const bestDist = Math.min(distGround, distAccent);
			visualSimilarity = Math.max(0, Math.min(1, 1 - bestDist / 0.65));
		}
		if (opts.mode && entry.mode === opts.mode) {
			visualSimilarity = Math.min(1, visualSimilarity + 0.12);
		}

		const qualityPrior = computeQualityPrior(entry);
		const v2Richness = computeV2Richness(entry);

		const score = Number(Math.min(1, (
			0.48 * semantic
			+ 0.22 * visualSimilarity
			+ 0.18 * qualityPrior
			+ 0.12 * v2Richness
		)).toFixed(4));

		return {
			...entry,
			textScore: Number(semantic.toFixed(4)),
			visualSimilarity: Number(visualSimilarity.toFixed(4)),
			qualityPrior: Number(qualityPrior.toFixed(4)),
			score,
			matchTier: classifyMatchTier(score),
			why_it_matches: buildWhyItMatches(entry, matchedTokens, detectedColors, opts),
		};
	});

	scored.sort((a, b) => b.score - a.score || a.slug.localeCompare(b.slug));

	const limit = opts.limit ? Number(opts.limit) : scored.length;
	const topResults = scored.slice(0, limit);

	if (opts.includeDiscovery !== false && topResults.length > 0) {
		const seen = new Set(topResults.map((r) => r.slug));
		const anchor = topResults[0];
		for (const candidateSlug of anchor.similar_slugs || []) {
			if (seen.has(candidateSlug)) continue;
			const neighbor = bySlug.get(candidateSlug);
			if (!neighbor) continue;
			topResults.push({
				...neighbor,
				textScore: 0,
				visualSimilarity: Number(computeNeighborSimilarity(anchor, neighbor).toFixed(4)),
				qualityPrior: Number(computeQualityPrior(neighbor).toFixed(4)),
				score: Number(Math.min(0.47, Math.max(0.25, computeNeighborSimilarity(anchor, neighbor) * 0.6)).toFixed(4)),
				matchTier: 'discovery',
				why_it_matches: `Style-Graph neighbor of ${anchor.brand_name || anchor.title} (${neighbor.mode}, ${neighbor.display_font})`,
			});
			break;
		}
	}

	return topResults;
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
			includeDiscovery: args['no-discovery'] ? false : true,
		});
		console.log(JSON.stringify(matches, null, 2));
	} else {
		console.log(JSON.stringify({ ok: true, version: index.version, count: index.count, indexPath: path.join(dir, 'index.json') }, null, 2));
	}
}
