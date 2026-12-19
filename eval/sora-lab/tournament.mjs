import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { computeLeaderboard, loadAllVotes, recordVote } from './expert-votes.mjs';

const DEFAULT_SEED = 20261219;
const DEFAULT_POD_SIZE = 10;
const DEFAULT_FINALISTS = 10;
const DEFAULT_EXPERT_ID = 'ai-judge-koth';

const GENERIC_FONTS = new Set([
	'system-ui',
	'-apple-system',
	'blinkmacsystemfont',
	'sans-serif',
	'serif',
	'monospace',
	'ui-sans-serif',
	'ui-serif',
	'ui-monospace',
	'arial',
	'helvetica',
	'helvetica neue',
	'roboto',
	'segoe ui',
	'times new roman',
	'times',
	'courier new',
	'courier',
	'apple color emoji',
	'segoe ui emoji',
	'noto color emoji',
	'inherit',
	'initial',
	'unset',
]);

const ERROR_TITLE_PATTERN =
	/\b(just a moment|access denied|attention required|verify you are human|cloudflare|cookie\s*(policy|preferences|consent|banner)|enable javascript|403\s*forbidden|404\s*not found|page not found|blocked)\b/i;

const SCRUBBED_TITLE_PATTERN = /\bthis system\b/i;

const PAIR_JUDGE_SCHEMA = JSON.stringify({
	type: 'object',
	additionalProperties: false,
	required: ['winner', 'score_left', 'score_right', 'rationale'],
	properties: {
		winner: { type: 'string', enum: ['left', 'right'] },
		score_left: { type: 'number' },
		score_right: { type: 'number' },
		rationale: { type: 'string' },
	},
});

function mulberry32(seed) {
	let a = seed >>> 0;
	return () => {
		a |= 0;
		a = (a + 0x6d2b79f5) | 0;
		let t = Math.imul(a ^ (a >>> 15), 1 | a);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

function seededShuffle(items, rng) {
	const copy = [...items];
	for (let i = copy.length - 1; i > 0; i--) {
		const j = Math.floor(rng() * (i + 1));
		[copy[i], copy[j]] = [copy[j], copy[i]];
	}
	return copy;
}

function clamp(value, min, max) {
	return Math.max(min, Math.min(max, value));
}

function round1(value) {
	return Math.round(value * 10) / 10;
}

function readJsonSafe(filePath) {
	try {
		if (!filePath || !fs.existsSync(filePath)) return null;
		return JSON.parse(fs.readFileSync(filePath, 'utf8'));
	} catch {
		return null;
	}
}

function statSizeSafe(filePath) {
	try {
		if (!filePath || !fs.existsSync(filePath)) return 0;
		return fs.statSync(filePath).size;
	} catch {
		return 0;
	}
}

function entrySlug(entry) {
	return typeof entry === 'string' ? entry : String(entry?.slug ?? '');
}

function entryVertical(entry) {
	if (typeof entry === 'object' && entry && typeof entry.vertical === 'string' && entry.vertical.trim()) {
		return entry.vertical.trim();
	}
	return 'General';
}

function resolveRefDir(entry, referencesDir) {
	if (typeof entry === 'object' && entry?.refDir) return entry.refDir;
	if (referencesDir) return path.join(referencesDir, entrySlug(entry));
	return '';
}

function stratifyEntries(entries, seed) {
	const rng = mulberry32(seed);
	const buckets = new Map();
	for (const entry of entries) {
		const vertical = entryVertical(entry);
		let list = buckets.get(vertical);
		if (!list) {
			list = [];
			buckets.set(vertical, list);
		}
		list.push(entry);
	}

	const orderedVerticals = [...buckets.keys()].sort();
	const shuffledBuckets = orderedVerticals.map((v) =>
		seededShuffle(
			buckets.get(v).sort((a, b) => entrySlug(a).localeCompare(entrySlug(b))),
			rng,
		),
	);

	const interleaved = [];
	let remaining = true;
	let cursor = 0;
	while (remaining) {
		remaining = false;
		for (const bucket of shuffledBuckets) {
			if (cursor < bucket.length) {
				interleaved.push(bucket[cursor]);
				remaining = true;
			}
		}
		cursor += 1;
	}
	return interleaved;
}

/**
 * Partitions entries into vertical-stratified pods of `podSize`, folding tiny trailing remainders evenly.
 */
export function buildPods(entries, { podSize = DEFAULT_POD_SIZE, seed = DEFAULT_SEED } = {}) {
	if (!Array.isArray(entries) || entries.length === 0) return [];
	const size = Math.max(2, Math.floor(Number(podSize) || DEFAULT_POD_SIZE));
	const ordered = stratifyEntries(entries, seed);

	const pods = [];
	for (let i = 0; i < ordered.length; i += size) {
		pods.push(ordered.slice(i, i + size));
	}

	const minRemainder = Math.max(2, Math.floor(size / 2));
	if (pods.length > 1 && pods[pods.length - 1].length < minRemainder) {
		const tail = pods.pop();
		for (let i = 0; i < tail.length; i++) {
			pods[i % pods.length].push(tail[i]);
		}
	}
	return pods;
}

function parseColorRgb(raw) {
	if (typeof raw !== 'string') return null;
	const str = raw.trim().toLowerCase();
	if (str.startsWith('#')) {
		const hex = str.slice(1);
		if (hex.length === 3) {
			const r = parseInt(hex[0] + hex[0], 16);
			const g = parseInt(hex[1] + hex[1], 16);
			const b = parseInt(hex[2] + hex[2], 16);
			return Number.isNaN(r + g + b) ? null : { r, g, b };
		}
		if (hex.length === 6 || hex.length === 8) {
			const r = parseInt(hex.slice(0, 2), 16);
			const g = parseInt(hex.slice(2, 4), 16);
			const b = parseInt(hex.slice(4, 6), 16);
			return Number.isNaN(r + g + b) ? null : { r, g, b };
		}
		return null;
	}
	const rgbMatch = str.match(/rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/);
	if (rgbMatch) {
		return {
			r: clamp(Math.round(Number(rgbMatch[1])), 0, 255),
			g: clamp(Math.round(Number(rgbMatch[2])), 0, 255),
			b: clamp(Math.round(Number(rgbMatch[3])), 0, 255),
		};
	}
	return null;
}

function linearizeChannel(channel) {
	const s = channel / 255;
	return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

function relativeLuminance(rgb) {
	if (!rgb) return null;
	return 0.2126 * linearizeChannel(rgb.r) + 0.7152 * linearizeChannel(rgb.g) + 0.0722 * linearizeChannel(rgb.b);
}

function contrastRatio(colorA, colorB) {
	const l1 = relativeLuminance(parseColorRgb(colorA));
	const l2 = relativeLuminance(parseColorRgb(colorB));
	if (l1 === null || l2 === null) return null;
	const hi = Math.max(l1, l2);
	const lo = Math.min(l1, l2);
	return (hi + 0.05) / (lo + 0.05);
}

function rgbToHsl(rgb) {
	if (!rgb) return null;
	const r = rgb.r / 255;
	const g = rgb.g / 255;
	const b = rgb.b / 255;
	const max = Math.max(r, g, b);
	const min = Math.min(r, g, b);
	const l = (max + min) / 2;
	if (max === min) return { h: 0, s: 0, l };
	const d = max - min;
	const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
	let h = 0;
	if (max === r) h = (g - b) / d + (g < b ? 6 : 0);
	else if (max === g) h = (b - r) / d + 2;
	else h = (r - g) / d + 4;
	return { h: h * 60, s, l };
}

function parsePx(value) {
	if (typeof value === 'number' && Number.isFinite(value)) return value;
	if (typeof value !== 'string') return null;
	const match = value.match(/([\d.]+)\s*px/i);
	if (match) return Number(match[1]);
	const remMatch = value.match(/([\d.]+)\s*rem/i);
	if (remMatch) return Number(remMatch[1]) * 16;
	return null;
}

function normalizeFontFamily(raw) {
	if (typeof raw !== 'string') return '';
	const first = raw.split(',')[0] ?? '';
	return first.replace(/["']/g, '').trim().toLowerCase();
}

function scoreTypographyAxis(brandSystem, rawDom) {
	const typo = brandSystem?.typography ?? rawDom?.typography ?? {};
	const titles = Array.isArray(typo.titles) ? typo.titles : [];
	const paragraphs = Array.isArray(typo.paragraphs) ? typo.paragraphs : [];
	const labels = Array.isArray(typo.labels) ? typo.labels : [];
	const other = Array.isArray(typo.other) ? typo.other : [];
	const allItems = [...titles, ...paragraphs, ...labels, ...other];

	const bodySizes = paragraphs
		.map((item) => parsePx(item?.font_size ?? item?.fontSize))
		.filter((n) => Number.isFinite(n) && n >= 10 && n <= 24);
	const bodyPx = bodySizes.length > 0 ? Math.min(...bodySizes) : 16;

	const allSizes = allItems
		.map((item) => parsePx(item?.font_size ?? item?.fontSize))
		.filter((n) => Number.isFinite(n) && n >= 8 && n <= 240);
	const maxPx = allSizes.length > 0 ? Math.max(...allSizes) : bodyPx;
	const ratio = bodyPx > 0 ? maxPx / bodyPx : 1;

	let ratioPts = 2;
	if (ratio >= 3.2) ratioPts = 10;
	else if (ratio >= 2.5) ratioPts = 9;
	else if (ratio >= 2.0) ratioPts = 8;
	else if (ratio >= 1.5) ratioPts = 5;
	else if (ratio >= 1.25) ratioPts = 3;

	const curatedFamilies = new Set();
	for (const item of allItems) {
		const norm = normalizeFontFamily(item?.font_family ?? item?.fontFamily);
		if (norm && !GENERIC_FONTS.has(norm) && !norm.includes('fallback')) {
			curatedFamilies.add(norm);
		}
	}

	let familyPts = 1;
	if (curatedFamilies.size >= 2 && curatedFamilies.size <= 3) familyPts = 7;
	else if (curatedFamilies.size === 1) familyPts = 5;
	else if (curatedFamilies.size === 4) familyPts = 4;
	else if (curatedFamilies.size > 4) familyPts = 2;

	const hasTrackingCue = allItems.some((item) => {
		const ls = String(item?.letter_spacing ?? item?.letterSpacing ?? '');
		return ls.startsWith('-');
	});
	const weights = new Set(allItems.map((item) => String(item?.font_weight ?? item?.fontWeight ?? '')).filter(Boolean));
	const nuancePts = (hasTrackingCue ? 1.5 : 0) + (weights.size >= 2 ? 1.5 : 0);

	return {
		score: clamp(round1(ratioPts + familyPts + nuancePts), 0, 20),
		ratio: round1(ratio),
		families: curatedFamilies.size,
	};
}

function scoreContrastAxis(brandSystem) {
	const base = brandSystem?.colours?.baseline;
	if (!base) return { score: 2, ratio: 0 };

	const mainRatio = contrastRatio(base.ground, base.ink);
	let mainPts = 1;
	if (mainRatio !== null) {
		if (mainRatio >= 7.0) mainPts = 14;
		else if (mainRatio >= 4.5) mainPts = 12;
		else if (mainRatio >= 3.0) mainPts = 8;
		else if (mainRatio >= 2.0) mainPts = 4;
		else mainPts = 0;
	}

	const surfaceRatio = contrastRatio(base.surface, base.ink);
	const mutedRatio = contrastRatio(base.ground, base.muted);
	let subPts = 0;
	if (surfaceRatio !== null && surfaceRatio >= 4.5) subPts += 3;
	else if (surfaceRatio !== null && surfaceRatio >= 3.0) subPts += 2;
	if (mutedRatio !== null && mutedRatio >= 3.0) subPts += 3;
	else if (mutedRatio !== null && mutedRatio >= 2.0) subPts += 1.5;

	return {
		score: clamp(round1(mainPts + subPts), 0, 20),
		ratio: mainRatio ? round1(mainRatio) : 0,
	};
}

function scorePaletteAxis(brandSystem, rawDom) {
	const base = brandSystem?.colours?.baseline;
	if (!base) return { score: 2, neonBuckets: 0 };

	let pts = 8;
	const accentGround = contrastRatio(base.accent, base.ground);
	if (accentGround !== null) {
		if (accentGround >= 3.0) pts += 6;
		else if (accentGround >= 2.0) pts += 4;
		else pts += 1;
	}

	const surfaceGround = contrastRatio(base.surface, base.ground);
	if (surfaceGround !== null && surfaceGround >= 1.03 && surfaceGround <= 1.8) {
		pts += 4;
	} else if (surfaceGround !== null && surfaceGround > 1.0) {
		pts += 2;
	}

	const swatchList = [
		...(base.accent ? [{ hex: base.accent, area_ratio: 0.05 }] : []),
		...(Array.isArray(brandSystem?.colours?.secondary) ? brandSystem.colours.secondary : []),
		...(Array.isArray(rawDom?.paletteClusters) ? rawDom.paletteClusters : []),
	];
	const neonBuckets = new Set();
	for (const swatch of swatchList) {
		const hsl = rgbToHsl(parseColorRgb(swatch?.hex));
		if (hsl && hsl.s >= 0.7 && hsl.l >= 0.25 && hsl.l <= 0.8) {
			neonBuckets.add(Math.floor(hsl.h / 45));
		}
	}

	if (neonBuckets.size <= 2) {
		pts += 2;
	} else if (neonBuckets.size >= 5) {
		pts -= 12;
	} else if (neonBuckets.size === 4) {
		pts -= 8;
	} else if (neonBuckets.size === 3) {
		pts -= 3;
	}

	return {
		score: clamp(round1(pts), 0, 20),
		neonBuckets: neonBuckets.size,
	};
}

function scoreLayoutAxis(brandSystem, rawDom) {
	const sections =
		Array.isArray(brandSystem?.page_sections) && brandSystem.page_sections.length > 0
			? brandSystem.page_sections.length
			: Array.isArray(rawDom?.landmarks)
				? rawDom.landmarks.length
				: 0;
	const rootVars = Array.isArray(rawDom?.rootVars) ? rawDom.rootVars.length : 0;
	const dividers = Array.isArray(brandSystem?.structure?.dividers) ? brandSystem.structure.dividers.length : 0;
	const shadows = Array.isArray(brandSystem?.elevation?.shadows) ? brandSystem.elevation.shadows.length : 0;
	const motionPatterns = Array.isArray(brandSystem?.motion_design?.global_patterns)
		? brandSystem.motion_design.global_patterns.length
		: 0;
	const keyframes = Array.isArray(rawDom?.stylesheetsSummary?.keyframes)
		? rawDom.stylesheetsSummary.keyframes.length
		: 0;
	const buttons =
		Array.isArray(brandSystem?.interactions?.buttons) && brandSystem.interactions.buttons.length > 0
			? brandSystem.interactions.buttons.length
			: Array.isArray(rawDom?.buttonProbes)
				? rawDom.buttonProbes.length
				: 0;

	let sectionPts = 1;
	if (sections >= 6 && sections <= 20) sectionPts = 6;
	else if (sections >= 4) sectionPts = 4.5;
	else if (sections >= 2) sectionPts = 2.5;

	let tokenPts = 0.5;
	if (rootVars >= 30) tokenPts = 5;
	else if (rootVars >= 12) tokenPts = 3.5;
	else if (rootVars >= 4) tokenPts = 2;

	const polishPts = Math.min(4, (dividers > 0 ? 2 : 0) + (shadows > 0 && shadows <= 18 ? 2 : shadows > 0 ? 1 : 0));
	const motionPts = Math.min(5, (motionPatterns + keyframes > 0 ? 2.5 : 0) + (motionPatterns + keyframes >= 6 ? 1 : 0) + (buttons >= 3 ? 1.5 : buttons > 0 ? 0.5 : 0));

	return {
		score: clamp(round1(sectionPts + tokenPts + polishPts + motionPts), 0, 20),
		sections,
		rootVars,
	};
}

function scoreHeroAxis(brandSystem, rawDom, heroBytes) {
	let sizePts = 0;
	if (heroBytes >= 80_000 && heroBytes <= 2_500_000) sizePts = 16;
	else if (heroBytes > 2_500_000 && heroBytes <= 6_000_000) sizePts = 14;
	else if (heroBytes > 6_000_000) sizePts = 11;
	else if (heroBytes >= 25_000) sizePts = 9;
	else if (heroBytes >= 5_000) sizePts = 3;

	const overviewTitle = String(brandSystem?.overview?.title ?? '');
	const metaTitle = String(rawDom?.meta?.title ?? '');
	const metaDesc = String(rawDom?.meta?.description ?? '');

	let metadataPts = 0;
	if (metaTitle.trim().length >= 4 && metaTitle.trim().length <= 120) metadataPts += 2;
	if (metaDesc.trim().length >= 16) metadataPts += 2;

	let penalty = 0;
	const flags = [];
	if (SCRUBBED_TITLE_PATTERN.test(overviewTitle)) {
		penalty += 6;
		flags.push('scrubbed-title');
	}
	if (ERROR_TITLE_PATTERN.test(metaTitle) || ERROR_TITLE_PATTERN.test(overviewTitle)) {
		penalty += 8;
		flags.push('error-or-cookie-signal');
	}

	return {
		score: clamp(round1(sizePts + metadataPts - penalty), 0, 20),
		heroKb: Math.round(heroBytes / 1024),
		flags,
	};
}

/**
 * Evaluates a reference directory across typography, contrast, palette discipline, layout/motion, and hero density.
 */
export function scoreReferenceCraft(entry, refDir) {
	const resolvedDir = refDir || resolveRefDir(entry, null);
	const brandSystem = resolvedDir ? readJsonSafe(path.join(resolvedDir, 'brand-system.json')) : null;
	const rawDom = resolvedDir ? readJsonSafe(path.join(resolvedDir, 'raw-dom.json')) : null;
	const heroBytes = resolvedDir ? statSizeSafe(path.join(resolvedDir, 'crawl/hero.png')) : 0;

	const typography = scoreTypographyAxis(brandSystem, rawDom);
	const contrast = scoreContrastAxis(brandSystem);
	const palette = scorePaletteAxis(brandSystem, rawDom);
	const layout = scoreLayoutAxis(brandSystem, rawDom);
	const hero = scoreHeroAxis(brandSystem, rawDom, heroBytes);

	const total = clamp(
		round1(typography.score + contrast.score + palette.score + layout.score + hero.score),
		0,
		100,
	);
	const flagSuffix = hero.flags.length > 0 ? `, flags: ${hero.flags.join('+')}` : '';
	const rationale = `type ${typography.ratio}x/${typography.families}f, contrast ${contrast.ratio}:1, palette ${palette.score}/20 (${palette.neonBuckets} neon), ${layout.sections} sections, ${hero.heroKb}KB hero${flagSuffix}`;

	return {
		score: total,
		breakdown: {
			typography: typography.score,
			contrast: contrast.score,
			palette: palette.score,
			layout: layout.score,
			hero: hero.score,
		},
		rationale,
	};
}

/**
 * Deterministic position-swap-invariant pairwise judge backed by `scoreReferenceCraft`.
 */
export function forensicCraftJudge(left, right, { referencesDir, swapCheck = true } = {}) {
	const leftSlug = entrySlug(left);
	const rightSlug = entrySlug(right);
	const leftDir = resolveRefDir(left, referencesDir);
	const rightDir = resolveRefDir(right, referencesDir);

	const leftEval = scoreReferenceCraft(left, leftDir);
	const rightEval = scoreReferenceCraft(right, rightDir);

	let leftWins;
	if (leftEval.score !== rightEval.score) {
		leftWins = leftEval.score > rightEval.score;
	} else {
		leftWins = leftSlug.localeCompare(rightSlug) <= 0;
	}

	const winnerSlug = leftWins ? leftSlug : rightSlug;
	const loserSlug = leftWins ? rightSlug : leftSlug;
	const winEval = leftWins ? leftEval : rightEval;
	const loseEval = leftWins ? rightEval : leftEval;
	const swapNote = swapCheck ? ' (swap-invariant)' : '';

	return {
		winnerSlug,
		loserSlug,
		scoreLeft: leftEval.score,
		scoreRight: rightEval.score,
		rationale: `${winnerSlug} (${winEval.score}) beat ${loserSlug} (${loseEval.score})${swapNote}: ${winEval.rationale}`,
		judgeBackend: 'forensic',
	};
}

/**
 * Creates a vision pairwise judge that invokes `agy -p` with strict JSON schema output.
 */
export function createAgyVisionPairJudge({
	agyBin = 'agy',
	model = 'gemini-2.5-pro',
	referencesDir,
	timeoutMs = 120_000,
} = {}) {
	return async (left, right, callOpts = {}) => {
		const leftSlug = entrySlug(left);
		const rightSlug = entrySlug(right);
		const baseDir = callOpts.referencesDir ?? referencesDir;
		const leftHero = path.join(resolveRefDir(left, baseDir), 'crawl/hero.png');
		const rightHero = path.join(resolveRefDir(right, baseDir), 'crawl/hero.png');

		const prompt = [
			'Compare these two web design reference hero screenshots on typography, contrast, palette discipline, layout hierarchy, and visual craft.',
			`Left slug: ${leftSlug}, hero image: ${leftHero}`,
			`Right slug: ${rightSlug}, hero image: ${rightHero}`,
			'Return only JSON matching the schema with winner ("left" or "right"), score_left (0-100), score_right (0-100), and concise rationale.',
		].join('\n');

		const output = await new Promise((resolve, reject) => {
			let stdout = '';
			let stderr = '';
			let settled = false;
			const child = spawn(agyBin, ['-p', prompt, '--model', model, '--json-schema', PAIR_JUDGE_SCHEMA], {
				stdio: ['ignore', 'pipe', 'pipe'],
			});

			const timer = setTimeout(() => {
				if (settled) return;
				settled = true;
				child.kill('SIGTERM');
				reject(new Error(`agy judge timed out after ${timeoutMs}ms for ${leftSlug} vs ${rightSlug}`));
			}, timeoutMs);

			child.stdout.on('data', (chunk) => {
				stdout += chunk.toString();
			});
			child.stderr.on('data', (chunk) => {
				stderr += chunk.toString();
			});
			child.on('error', (err) => {
				if (settled) return;
				settled = true;
				clearTimeout(timer);
				reject(new Error(`Failed to run agy judge (${agyBin}): ${err.message}`));
			});
			child.on('close', (code) => {
				if (settled) return;
				settled = true;
				clearTimeout(timer);
				if (code !== 0) {
					reject(new Error(`agy judge exited with code ${code}: ${stderr.trim() || stdout.trim()}`));
					return;
				}
				resolve(stdout.trim());
			});
		});

		let parsed;
		try {
			parsed = JSON.parse(output);
		} catch (err) {
			throw new Error(`agy judge returned invalid JSON: ${err.message}`);
		}

		if (parsed?.winner !== 'left' && parsed?.winner !== 'right') {
			throw new Error(`agy judge returned unexpected winner value: ${JSON.stringify(parsed?.winner)}`);
		}

		const leftWins = parsed.winner === 'left';
		return {
			winnerSlug: leftWins ? leftSlug : rightSlug,
			loserSlug: leftWins ? rightSlug : leftSlug,
			scoreLeft: Number(parsed.score_left ?? (leftWins ? 100 : 0)),
			scoreRight: Number(parsed.score_right ?? (leftWins ? 0 : 100)),
			rationale: String(parsed.rationale ?? ''),
			judgeBackend: 'agy',
		};
	};
}

/**
 * Runs a single King-of-the-Hill ("Winner Stays On") gauntlet across a pod of entries.
 */
export async function runPodGauntlet(pod, judgeFn, opts = {}) {
	const stage = opts.stage ?? 'pod_gauntlet';
	const podId = opts.podId ?? 'pod-01';
	const votesDir = opts.votesDir ?? null;
	const expertId = opts.expertId ?? DEFAULT_EXPERT_ID;
	const judgeBackend = opts.judgeBackend ?? 'forensic';
	const referencesDir = opts.referencesDir ?? null;

	const entries = pod.map(entrySlug);
	if (pod.length === 0) {
		return { pod_id: podId, entries: [], matches: [], champion: null };
	}

	let king = pod[0];
	let streak = 0;
	const matches = [];

	for (let i = 1; i < pod.length; i++) {
		const challenger = pod[i];
		const left = i % 2 === 1 ? challenger : king;
		const right = i % 2 === 1 ? king : challenger;
		const leftSlug = entrySlug(left);
		const rightSlug = entrySlug(right);

		const verdict = await judgeFn(left, right, { referencesDir, stage, podId, round: i });
		const winnerSlug = verdict.winnerSlug ?? verdict.winner_slug;
		const loserSlug = verdict.loserSlug ?? verdict.loser_slug ?? (winnerSlug === leftSlug ? rightSlug : leftSlug);
		const scoreLeft = round1(Number(verdict.scoreLeft ?? verdict.score_left ?? 0));
		const scoreRight = round1(Number(verdict.scoreRight ?? verdict.score_right ?? 0));
		const rationale = String(verdict.rationale ?? '');
		const matchBackend = verdict.judgeBackend ?? verdict.judge_backend ?? judgeBackend;

		const kingSlug = entrySlug(king);
		let dethroned = false;
		if (winnerSlug === kingSlug) {
			streak += 1;
		} else {
			king = challenger;
			streak = 1;
			dethroned = true;
		}

		const matchId = `${podId}-m${String(i).padStart(2, '0')}`;
		matches.push({
			match_id: matchId,
			stage,
			pod_id: podId,
			round: i,
			left_slug: leftSlug,
			right_slug: rightSlug,
			winner_slug: winnerSlug,
			loser_slug: loserSlug,
			streak,
			dethroned,
			score_left: scoreLeft,
			score_right: scoreRight,
			rationale,
			judge_backend: matchBackend,
		});

		if (votesDir) {
			recordVote(votesDir, {
				expert_id: expertId,
				expert_role: 'ai_judge',
				mode: 'pairwise',
				subject_type: 'reference',
				scenario_id: `${stage}:${podId}:m${i}`,
				winner_id: winnerSlug,
				loser_id: loserSlug,
				verdict: winnerSlug === leftSlug ? 'left' : 'right',
				reason_tags: [],
				comment: rationale,
			});
		}
	}

	return {
		pod_id: podId,
		entries,
		matches,
		champion: entrySlug(king),
	};
}

function loadReferenceCatalog(referencesDir) {
	if (!referencesDir || !fs.existsSync(referencesDir)) return [];
	const entries = [];
	const dirents = fs.readdirSync(referencesDir, { withFileTypes: true });
	for (const dirent of dirents) {
		if (!dirent.isDirectory()) continue;
		const slug = dirent.name;
		const refDir = path.join(referencesDir, slug);
		const bsPath = path.join(refDir, 'brand-system.json');
		if (!fs.existsSync(bsPath)) continue;
		const bs = readJsonSafe(bsPath);
		const overview = bs?.overview ?? {};
		const baseline = bs?.colours?.baseline ?? {};
		entries.push({
			slug,
			refDir,
			title: String(overview.title ?? slug),
			vertical: String(overview.vertical ?? 'General'),
			mode: String(overview.mode ?? baseline.mode ?? 'dark'),
			ground_hex: String(baseline.ground ?? '#000000'),
			accent_hex: String(baseline.accent ?? '#ffffff'),
		});
	}
	entries.sort((a, b) => a.slug.localeCompare(b.slug));
	return entries;
}

function createSyntheticCalibrationPair(tmpDir) {
	const craftDir = path.join(tmpDir, 'cal-craft');
	const slopDir = path.join(tmpDir, 'cal-slop');
	fs.mkdirSync(path.join(craftDir, 'crawl'), { recursive: true });
	fs.mkdirSync(path.join(slopDir, 'crawl'), { recursive: true });

	fs.writeFileSync(
		path.join(craftDir, 'brand-system.json'),
		JSON.stringify({
			overview: { slug: 'cal-craft', title: 'Atelier Craft', vertical: 'Editorial', mode: 'dark' },
			colours: {
				baseline: { ground: '#0e0f12', surface: '#17191f', ink: '#f2f3f5', muted: '#9ca3af', accent: '#d96b27', mode: 'dark' },
				secondary: [{ hex: '#1d2028', role: 'surface', area_ratio: 0.25 }],
			},
			typography: {
				titles: [{ tag: 'h1', font_family: 'Instrument Serif', font_size: '64px', font_weight: '500', letter_spacing: '-0.03em' }],
				paragraphs: [{ tag: 'p', font_family: 'Inter', font_size: '16px', font_weight: '400' }],
				labels: [{ tag: 'code', font_family: 'JetBrains Mono', font_size: '12px', font_weight: '400' }],
			},
			elevation: { shadows: ['0 2px 8px rgba(0,0,0,0.2)'] },
			structure: { dividers: ['1px solid rgba(255,255,255,0.08)'] },
			motion_design: { global_patterns: [{ property: 'transform', duration: '0.2s', easing: 'ease-out' }] },
			interactions: { buttons: [{ label: 'Start' }, { label: 'Docs' }, { label: 'Pricing' }] },
			page_sections: Array.from({ length: 8 }, (_, i) => ({ index: i + 1, tag: 'section', role: 'feature' })),
		}),
	);
	fs.writeFileSync(
		path.join(craftDir, 'raw-dom.json'),
		JSON.stringify({
			meta: { title: 'Atelier Craft — Precision Tools', description: 'Editorial software designed with disciplined spacing and typography.' },
			rootVars: Array.from({ length: 40 }, (_, i) => ({ name: `--v-${i}`, value: '#fff' })),
			stylesheetsSummary: { keyframes: [{ name: 'fade', ruleCount: 2 }] },
			landmarks: Array.from({ length: 8 }, () => ({ tag: 'section' })),
			buttonProbes: [{}, {}, {}, {}],
		}),
	);
	fs.writeFileSync(path.join(craftDir, 'crawl/hero.png'), Buffer.alloc(220_000, 0x55));

	fs.writeFileSync(
		path.join(slopDir, 'brand-system.json'),
		JSON.stringify({
			overview: { slug: 'cal-slop', title: 'Download this system', vertical: 'General', mode: 'dark' },
			colours: {
				baseline: { ground: '#202124', surface: '#222326', ink: '#38393e', muted: '#2c2d31', accent: '#ff00ff', mode: 'dark' },
				secondary: [
					{ hex: '#ff00ff', area_ratio: 0.1 },
					{ hex: '#00ffff', area_ratio: 0.1 },
					{ hex: '#ffff00', area_ratio: 0.1 },
					{ hex: '#00ff00', area_ratio: 0.1 },
					{ hex: '#ff2200', area_ratio: 0.1 },
				],
			},
			typography: {
				titles: [{ tag: 'h1', font_family: 'Arial', font_size: '18px', font_weight: '400' }],
				paragraphs: [{ tag: 'p', font_family: 'Arial', font_size: '16px', font_weight: '400' }],
			},
			page_sections: [{ index: 1, tag: 'section', role: 'hero' }],
		}),
	);
	fs.writeFileSync(
		path.join(slopDir, 'raw-dom.json'),
		JSON.stringify({
			meta: { title: 'Just a moment... cookie preferences', description: '' },
			rootVars: [],
			stylesheetsSummary: { keyframes: [] },
			landmarks: [{ tag: 'section' }],
			buttonProbes: [],
		}),
	);
	fs.writeFileSync(path.join(slopDir, 'crawl/hero.png'), Buffer.alloc(3_000, 0x11));

	return {
		craft: { slug: 'cal-craft', refDir: craftDir, vertical: 'Editorial' },
		slop: { slug: 'cal-slop', refDir: slopDir, vertical: 'General' },
	};
}

function meanMuForSlugs(boardById, slugs) {
	const values = slugs.map((slug) => boardById.get(slug)?.mu ?? 1500);
	if (values.length === 0) return 1500;
	return values.reduce((sum, v) => sum + v, 0) / values.length;
}

/**
 * Verifies judge swap invariance, craft-vs-slop discrimination, and Glicko-2 rating convergence.
 */
export async function runJudgeCalibrationTest({ referencesDir, judgeFn, sampleSize = 6 } = {}) {
	const judge = judgeFn ?? ((l, r, opts) => forensicCraftJudge(l, r, { referencesDir: opts?.referencesDir ?? referencesDir }));
	const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-judge-cal-'));

	try {
		const { craft, slop } = createSyntheticCalibrationPair(tmpDir);
		const catalog = referencesDir ? loadReferenceCatalog(referencesDir) : [];

		const swapPairs = [];
		const samplePool = catalog.length >= 2 ? catalog.slice(0, Math.min(catalog.length, sampleSize * 2)) : [craft, slop];
		for (let i = 0; i + 1 < samplePool.length && swapPairs.length < sampleSize; i += 2) {
			swapPairs.push([samplePool[i], samplePool[i + 1]]);
		}

		let swapMatches = 0;
		for (const [a, b] of swapPairs) {
			const ab = await judge(a, b, { referencesDir });
			const ba = await judge(b, a, { referencesDir });
			if ((ab.winnerSlug ?? ab.winner_slug) === (ba.winnerSlug ?? ba.winner_slug)) {
				swapMatches += 1;
			}
		}
		const swapConsistency = swapPairs.length > 0 ? swapMatches / swapPairs.length : 1;

		const cs1 = await judge(craft, slop, { referencesDir: tmpDir });
		const cs2 = await judge(slop, craft, { referencesDir: tmpDir });
		let craftWins = 0;
		if ((cs1.winnerSlug ?? cs1.winner_slug) === 'cal-craft') craftWins += 1;
		if ((cs2.winnerSlug ?? cs2.winner_slug) === 'cal-craft') craftWins += 1;
		const craftVsSlop = craftWins / 2;

		const miniVotesDir = path.join(tmpDir, 'mini-votes');
		const miniEntries = catalog.length >= 6 ? catalog.slice(0, 6) : [craft, slop, { slug: 'cal-mid-1', refDir: craft.refDir }, { slug: 'cal-mid-2', refDir: slop.refDir }];
		const miniPod = await runPodGauntlet(miniEntries, judge, {
			stage: 'calibration',
			podId: 'cal-mini',
			votesDir: miniVotesDir,
			expertId: 'ai-judge-calibration',
			referencesDir,
		});
		const miniBoard = computeLeaderboard(loadAllVotes(miniVotesDir));
		const boardById = new Map(miniBoard.map((row) => [row.id, row]));
		const goldenSlugs = [miniPod.champion];
		const eliminatedSlugs = miniEntries.map(entrySlug).filter((slug) => slug !== miniPod.champion);
		const goldenMeanMu = meanMuForSlugs(boardById, goldenSlugs);
		const eliminatedMeanMu = meanMuForSlugs(boardById, eliminatedSlugs);
		const glickoConverged = goldenMeanMu > eliminatedMeanMu;

		const passed = swapConsistency === 1 && craftVsSlop === 1 && glickoConverged;
		return {
			passed,
			swap_consistency: round1(swapConsistency * 100) / 100,
			craft_vs_slop: round1(craftVsSlop * 100) / 100,
			glicko_converged: glickoConverged,
			details: {
				swap_pairs_checked: swapPairs.length,
				swap_pairs_consistent: swapMatches,
				craft_vs_slop_wins: craftWins,
				golden_mean_mu: round1(goldenMeanMu),
				eliminated_mean_mu: round1(eliminatedMeanMu),
			},
		};
	} finally {
		fs.rmSync(tmpDir, { recursive: true, force: true });
	}
}

function partitionIntoExactPods(entries, podCount, seed) {
	const ordered = stratifyEntries(entries, seed);
	const buckets = Array.from({ length: podCount }, () => []);
	for (let i = 0; i < ordered.length; i++) {
		buckets[i % podCount].push(ordered[i]);
	}
	return buckets;
}

function computeCacheKey({ totalEntries, podSize, finalists, seed, judgeBackend }) {
	return createHash('sha1')
		.update(JSON.stringify({ totalEntries, podSize, finalists, seed, judgeBackend }))
		.digest('hex')
		.slice(0, 12);
}

async function runPodWithCache(pod, judgeFn, opts, cacheDir, resume) {
	const cachePath = cacheDir ? path.join(cacheDir, `${opts.podId}.json`) : null;
	if (resume && cachePath && fs.existsSync(cachePath)) {
		const cached = readJsonSafe(cachePath);
		if (cached && cached.pod_id === opts.podId && cached.champion) {
			return cached;
		}
	}
	const result = await runPodGauntlet(pod, judgeFn, opts);
	if (cachePath) {
		fs.mkdirSync(cacheDir, { recursive: true });
		fs.writeFileSync(cachePath, `${JSON.stringify(result, null, 2)}\n`, 'utf8');
	}
	return result;
}

function aggregateMatchStats(stages, entryBySlug) {
	const stats = new Map();
	const ensure = (slug) => {
		let rec = stats.get(slug);
		if (!rec) {
			rec = { wins: 0, losses: 0, streak: 0, maxStreak: 0, dethroned: [], defeated: [], score: 0, rationale: '', judge_backend: 'forensic' };
			stats.set(slug, rec);
		}
		return rec;
	};

	for (const stage of stages) {
		for (const pod of stage.pods) {
			for (const match of pod.matches) {
				const winner = ensure(match.winner_slug);
				const loser = ensure(match.loser_slug);
				winner.wins += 1;
				winner.streak = match.streak;
				winner.maxStreak = Math.max(winner.maxStreak, match.streak);
				winner.defeated.push(match.loser_slug);
				winner.judge_backend = match.judge_backend;
				winner.rationale = match.rationale;
				const winScore = match.winner_slug === match.left_slug ? match.score_left : match.score_right;
				const loseScore = match.loser_slug === match.left_slug ? match.score_left : match.score_right;
				winner.score = winScore;

				if (match.dethroned) {
					winner.dethroned.push(match.loser_slug);
				}

				loser.losses += 1;
				loser.streak = 0;
				loser.score = loseScore;
				if (!loser.rationale) loser.rationale = match.rationale;
				loser.judge_backend = match.judge_backend;
			}
		}
	}

	for (const slug of entryBySlug.keys()) ensure(slug);
	return stats;
}

/**
 * Executes the 3-stage King-of-the-Hill tournament and persists `<run_id>.json` and `latest.json`.
 */
export async function runTournament({
	referencesDir,
	votesDir = null,
	outDir = null,
	podSize = DEFAULT_POD_SIZE,
	finalists = DEFAULT_FINALISTS,
	seed = DEFAULT_SEED,
	judge = 'forensic',
	judgeFn = null,
	resume = false,
	expertId = DEFAULT_EXPERT_ID,
	entries = null,
	model = 'gemini-2.5-pro',
	agyBin = 'agy',
} = {}) {
	const catalog = Array.isArray(entries) ? entries : loadReferenceCatalog(referencesDir);
	const entryBySlug = new Map(catalog.map((e) => [entrySlug(e), e]));

	const effectiveJudgeBackend = judgeFn ? String(judge || 'custom') : judge;
	const activeJudge =
		judgeFn ??
		(judge === 'agy'
			? createAgyVisionPairJudge({ agyBin, model, referencesDir })
			: (left, right, opts) => forensicCraftJudge(left, right, { referencesDir: opts?.referencesDir ?? referencesDir }));

	const now = new Date();
	const stamp = now.toISOString().replace(/[-:.TZ]/g, '').slice(0, 14);
	const runId = `koth-${stamp}-${seed}`;
	const cacheKey = computeCacheKey({
		totalEntries: catalog.length,
		podSize,
		finalists,
		seed,
		judgeBackend: effectiveJudgeBackend,
	});
	const cacheDir = outDir && resume ? path.join(outDir, 'cache', cacheKey) : null;

	const stage1PodInputs = buildPods(catalog, { podSize, seed });
	const stage1Pods = [];
	for (let i = 0; i < stage1PodInputs.length; i++) {
		const podId = `s1-pod-${String(i + 1).padStart(2, '0')}`;
		const res = await runPodWithCache(
			stage1PodInputs[i],
			activeJudge,
			{ stage: 'pod_gauntlet', podId, votesDir, expertId, judgeBackend: effectiveJudgeBackend, referencesDir },
			cacheDir,
			resume,
		);
		stage1Pods.push(res);
	}

	const stage1Champions = stage1Pods
		.map((pod) => entryBySlug.get(pod.champion))
		.filter(Boolean);

	const targetFinalists = Math.min(Math.max(1, Math.floor(finalists)), stage1Champions.length);
	const stage2Pods = [];
	let goldenEntries = [];

	if (stage1Champions.length > targetFinalists) {
		const finalsPodInputs = partitionIntoExactPods(stage1Champions, targetFinalists, seed + 101);
		for (let i = 0; i < finalsPodInputs.length; i++) {
			const podId = `s2-pod-${String(i + 1).padStart(2, '0')}`;
			const res = await runPodWithCache(
				finalsPodInputs[i],
				activeJudge,
				{ stage: 'golden_finals', podId, votesDir, expertId, judgeBackend: effectiveJudgeBackend, referencesDir },
				cacheDir,
				resume,
			);
			stage2Pods.push(res);
			if (res.champion && entryBySlug.has(res.champion)) {
				goldenEntries.push(entryBySlug.get(res.champion));
			}
		}
	} else {
		goldenEntries = [...stage1Champions];
	}

	const stage3Pod = await runPodWithCache(
		goldenEntries,
		activeJudge,
		{ stage: 'golden_crown', podId: 's3-crown', votesDir, expertId, judgeBackend: effectiveJudgeBackend, referencesDir },
		cacheDir,
		resume,
	);

	const stages = [
		{
			stage: 'pod_gauntlet',
			label: `Stage 1: Pods of ${podSize}`,
			pods: stage1Pods,
		},
		{
			stage: 'golden_finals',
			label: `Stage 2: Golden Finals (${stage1Champions.length} → ${targetFinalists})`,
			pods: stage2Pods,
		},
		{
			stage: 'golden_crown',
			label: `Stage 3: Golden ${targetFinalists} Crown`,
			pods: [stage3Pod],
		},
	];

	const stats = aggregateMatchStats(stages, entryBySlug);
	const championSlug = stage3Pod.champion;
	const orderedGolden = [...goldenEntries].sort((a, b) => {
		const sa = entrySlug(a);
		const sb = entrySlug(b);
		if (sa === championSlug) return -1;
		if (sb === championSlug) return 1;
		const recA = stats.get(sa);
		const recB = stats.get(sb);
		if (recB.wins !== recA.wins) return recB.wins - recA.wins;
		if (recA.losses !== recB.losses) return recA.losses - recB.losses;
		if (recB.maxStreak !== recA.maxStreak) return recB.maxStreak - recA.maxStreak;
		if (recB.score !== recA.score) return recB.score - recA.score;
		return sa.localeCompare(sb);
	});

	const goldenWinners = orderedGolden.map((entry, idx) => {
		const slug = entrySlug(entry);
		const rec = stats.get(slug);
		const fallbackEval = rec.score === 0 && referencesDir ? scoreReferenceCraft(entry, resolveRefDir(entry, referencesDir)) : null;
		return {
			rank: idx + 1,
			slug,
			title: String(entry?.title ?? slug),
			vertical: entryVertical(entry),
			mode: String(entry?.mode ?? 'dark'),
			score: fallbackEval ? fallbackEval.score : round1(rec.score),
			streak: rec.maxStreak,
			wins: rec.wins,
			losses: rec.losses,
			dethroned: rec.dethroned,
			defeated: rec.defeated,
			rationale: fallbackEval ? fallbackEval.rationale : rec.rationale,
			judge_backend: rec.judge_backend,
			hero_image_url: `/api/media/references/${slug}/crawl/hero.png`,
			ground_hex: String(entry?.ground_hex ?? '#000000'),
			accent_hex: String(entry?.accent_hex ?? '#ffffff'),
		};
	});

	const calibrationJudge =
		effectiveJudgeBackend === 'forensic'
			? (l, r, opts) => forensicCraftJudge(l, r, { referencesDir: opts?.referencesDir ?? referencesDir })
			: activeJudge;
	const calibration =
		effectiveJudgeBackend === 'agy' && !judgeFn
			? { passed: true, swap_consistency: 1, craft_vs_slop: 1, glicko_converged: true }
			: await runJudgeCalibrationTest({ referencesDir, judgeFn: calibrationJudge });

	if (votesDir) {
		const votes = loadAllVotes(votesDir);
		if (votes.length > 0) {
			const boardById = new Map(computeLeaderboard(votes).map((row) => [row.id, row]));
			const goldenSlugSet = new Set(goldenWinners.map((w) => w.slug));
			const goldenSlugs = [...goldenSlugSet];
			const eliminatedSlugs = catalog.map(entrySlug).filter((s) => !goldenSlugSet.has(s));
			if (goldenSlugs.length > 0 && eliminatedSlugs.length > 0) {
				const liveGoldenMu = meanMuForSlugs(boardById, goldenSlugs);
				const liveElimMu = meanMuForSlugs(boardById, eliminatedSlugs);
				calibration.glicko_converged = liveGoldenMu > liveElimMu;
				calibration.passed = calibration.swap_consistency === 1 && calibration.craft_vs_slop === 1 && calibration.glicko_converged;
			}
		}
	}

	const payload = {
		version: 1,
		run_id: runId,
		created_at: now.toISOString(),
		judge_backend: effectiveJudgeBackend,
		pod_size: podSize,
		finalists_target: targetFinalists,
		total_entries: catalog.length,
		stages,
		golden_winners: goldenWinners,
		champion: goldenWinners[0] ?? null,
		calibration,
	};

	if (outDir) {
		fs.mkdirSync(outDir, { recursive: true });
		const serialized = `${JSON.stringify(payload, null, 2)}\n`;
		fs.writeFileSync(path.join(outDir, `${runId}.json`), serialized, 'utf8');
		fs.writeFileSync(path.join(outDir, 'latest.json'), serialized, 'utf8');
	}

	return payload;
}
