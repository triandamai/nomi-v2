import { spawn as nodeSpawn } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import http from 'node:http';
import net from 'node:net';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const THIS_DIR = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_REPO_ROOT = path.resolve(THIS_DIR, '../..');
const SERVER_VERSION = '0.1.0';
const MAX_BODY_BYTES = 1024 * 1024;
const IMAGE_EXTENSIONS = new Set(['.png', '.webp', '.jpg', '.jpeg', '.gif', '.svg']);
const MIME_TYPES = {
	'.png': 'image/png',
	'.webp': 'image/webp',
	'.jpg': 'image/jpeg',
	'.jpeg': 'image/jpeg',
	'.gif': 'image/gif',
	'.svg': 'image/svg+xml',
	'.json': 'application/json; charset=utf-8',
	'.md': 'text/markdown; charset=utf-8',
	'.txt': 'text/plain; charset=utf-8',
	'.css': 'text/css; charset=utf-8',
	'.html': 'text/html; charset=utf-8',
};

/**
 * Parses CLI flags for the Sora Labs HTTP daemon.
 */
export function parseServerArgs(argv) {
	const result = {
		port: 4310,
		host: '127.0.0.1',
		pin: null,
		captureDirs: [],
		repoRoot: null,
	};

	for (let i = 0; i < argv.length; i++) {
		const token = argv[i];
		if (!token.startsWith('--')) continue;

		const eqIdx = token.indexOf('=');
		const key = eqIdx !== -1 ? token.slice(2, eqIdx) : token.slice(2);
		let val = eqIdx !== -1 ? token.slice(eqIdx + 1) : undefined;

		if (key === 'lan') {
			result.host = '0.0.0.0';
			continue;
		}

		if (val === undefined) {
			const next = argv[i + 1];
			if (next === undefined || next.startsWith('--')) {
				throw new Error(`Flag --${key} requires a value`);
			}
			val = next;
			i += 1;
		}

		if (key === 'port') {
			const parsed = Number(val);
			if (!Number.isInteger(parsed) || parsed < 0 || parsed > 65535) {
				throw new Error(`Invalid --port "${val}"`);
			}
			result.port = parsed;
		} else if (key === 'host') {
			result.host = val;
		} else if (key === 'pin') {
			result.pin = val;
		} else if (key === 'captures-dir') {
			for (const part of val.split(',')) {
				const trimmed = part.trim();
				if (trimmed) result.captureDirs.push(trimmed);
			}
		} else if (key === 'repo-root' || key === 'root') {
			result.repoRoot = val;
		}
	}

	return result;
}

function parseIpv4ToInt(ip) {
	const parts = ip.split('.');
	if (parts.length !== 4) return null;
	let out = 0;
	for (const part of parts) {
		if (!/^\d+$/.test(part)) return null;
		const n = Number(part);
		if (n < 0 || n > 255) return null;
		out = (out << 8) | n;
	}
	return out >>> 0;
}

function isIpv4PrivateOrReserved(ipInt) {
	const b0 = (ipInt >>> 24) & 0xff;
	const b1 = (ipInt >>> 16) & 0xff;
	if (b0 === 0) return true;
	if (b0 === 10) return true;
	if (b0 === 100 && b1 >= 64 && b1 <= 127) return true;
	if (b0 === 127) return true;
	if (b0 === 169 && b1 === 254) return true;
	if (b0 === 172 && b1 >= 16 && b1 <= 31) return true;
	if (b0 === 192 && b1 === 0) return true;
	if (b0 === 192 && b1 === 168) return true;
	if (b0 === 198 && (b1 === 18 || b1 === 19)) return true;
	if (b0 >= 224) return true;
	return false;
}

function extractMappedIpv4FromIpv6(host) {
	if (!host.startsWith('::ffff:')) return null;
	const tail = host.slice(7);
	if (net.isIPv4(tail)) return parseIpv4ToInt(tail);
	const hexMatch = /^([0-9a-f]{1,4}):([0-9a-f]{1,4})$/i.exec(tail);
	if (!hexMatch) return null;
	const hi = Number.parseInt(hexMatch[1], 16);
	const lo = Number.parseInt(hexMatch[2], 16);
	return (((hi & 0xffff) << 16) | (lo & 0xffff)) >>> 0;
}

function isLoopbackHost(host) {
	if (host === 'localhost' || host.endsWith('.localhost')) return true;
	if (host === '::1' || host === '0:0:0:0:0:0:0:1') return true;
	if (net.isIPv4(host)) {
		const ipInt = parseIpv4ToInt(host);
		return ipInt !== null && ((ipInt >>> 24) & 0xff) === 127;
	}
	const mapped = extractMappedIpv4FromIpv6(host);
	return mapped !== null && ((mapped >>> 24) & 0xff) === 127;
}

function isPrivateOrBlockedHost(host) {
	if (!host) return true;
	if (
		host === 'localhost' ||
		host.endsWith('.localhost') ||
		host.endsWith('.local') ||
		host.endsWith('.internal') ||
		host.endsWith('.localdomain')
	) {
		return true;
	}
	if (net.isIPv4(host)) {
		const ipInt = parseIpv4ToInt(host);
		return ipInt === null || isIpv4PrivateOrReserved(ipInt);
	}
	if (net.isIPv6(host)) {
		if (host === '::' || host === '::1' || host === '0:0:0:0:0:0:0:0' || host === '0:0:0:0:0:0:0:1') {
			return true;
		}
		const mapped = extractMappedIpv4FromIpv6(host);
		if (mapped !== null) {
			return isIpv4PrivateOrReserved(mapped);
		}
		const firstGroup = Number.parseInt(host.split(':')[0] || '0', 16);
		if ((firstGroup & 0xfe00) === 0xfc00) return true;
		if ((firstGroup & 0xffc0) === 0xfe80) return true;
		if ((firstGroup & 0xff00) === 0xff00) return true;
		return false;
	}
	return false;
}

/**
 * Validates external crawl/verify URLs and rejects SSRF targets.
 */
export function validateExternalUrl(rawUrl, { allowLoopback = false } = {}) {
	if (typeof rawUrl !== 'string' || rawUrl.trim().length === 0) {
		return { ok: false, error: 'URL is required' };
	}

	let parsed;
	try {
		parsed = new URL(rawUrl.trim());
	} catch {
		return { ok: false, error: 'Invalid URL format' };
	}

	if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
		return { ok: false, error: 'Only http and https schemes are allowed' };
	}
	if (parsed.username || parsed.password) {
		return { ok: false, error: 'Embedded URL credentials are not allowed' };
	}

	const host = parsed.hostname.replace(/^\[|\]$/g, '').replace(/\.$/, '').toLowerCase();
	if (!host) {
		return { ok: false, error: 'URL hostname is missing' };
	}

	if (allowLoopback && isLoopbackHost(host)) {
		return { ok: true, url: parsed.toString(), isLoopback: true };
	}
	if (isPrivateOrBlockedHost(host)) {
		return { ok: false, error: `Blocked private or local target host "${host}"` };
	}
	return { ok: true, url: parsed.toString(), isLoopback: false };
}

function constantTimeEqual(a, b) {
	const bufA = Buffer.from(String(a), 'utf8');
	const bufB = Buffer.from(String(b), 'utf8');
	if (bufA.length !== bufB.length) return false;
	return crypto.timingSafeEqual(bufA, bufB);
}

function isRequestAuthorized(req, pin) {
	if (!pin) return true;
	const authHeader = req.headers.authorization;
	if (typeof authHeader === 'string' && authHeader.toLowerCase().startsWith('bearer ')) {
		const token = authHeader.slice(7).trim();
		if (constantTimeEqual(token, pin)) return true;
	}
	const pinHeader = req.headers['x-sora-pin'];
	if (typeof pinHeader === 'string' && constantTimeEqual(pinHeader.trim(), pin)) {
		return true;
	}
	return false;
}

function sendJson(res, statusCode, payload) {
	const body = JSON.stringify(payload, null, 2);
	res.writeHead(statusCode, {
		'content-type': 'application/json; charset=utf-8',
		'cache-control': 'no-store',
	});
	res.end(body);
}

function sendText(res, statusCode, contentType, body) {
	res.writeHead(statusCode, {
		'content-type': contentType,
		'cache-control': 'no-store',
	});
	res.end(body);
}

function readJsonBody(req) {
	return new Promise((resolve, reject) => {
		let size = 0;
		const chunks = [];
		req.on('data', (chunk) => {
			size += chunk.length;
			if (size > MAX_BODY_BYTES) {
				reject(Object.assign(new Error('Request body too large'), { statusCode: 413 }));
				req.destroy();
				return;
			}
			chunks.push(chunk);
		});
		req.on('end', () => {
			const raw = Buffer.concat(chunks).toString('utf8').trim();
			if (!raw) {
				resolve({});
				return;
			}
			try {
				const parsed = JSON.parse(raw);
				if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
					reject(Object.assign(new Error('JSON object body required'), { statusCode: 400 }));
					return;
				}
				resolve(parsed);
			} catch {
				reject(Object.assign(new Error('Invalid JSON body'), { statusCode: 400 }));
			}
		});
		req.on('error', (err) => reject(err));
	});
}

function readJsonSafe(filePath, fallback = null) {
	try {
		if (!fs.existsSync(filePath)) return fallback;
		return JSON.parse(fs.readFileSync(filePath, 'utf8'));
	} catch {
		return fallback;
	}
}

function readTextSafe(filePath, fallback = null) {
	try {
		if (!fs.existsSync(filePath)) return fallback;
		return fs.readFileSync(filePath, 'utf8');
	} catch {
		return fallback;
	}
}

function isContainedPath(rootDir, targetPath) {
	const resolvedRoot = path.resolve(rootDir);
	const resolvedTarget = path.resolve(targetPath);
	const rel = path.relative(resolvedRoot, resolvedTarget);
	if (!rel || rel.startsWith('..') || path.isAbsolute(rel)) return false;

	if (fs.existsSync(resolvedRoot) && fs.existsSync(resolvedTarget)) {
		const realRoot = fs.realpathSync(resolvedRoot);
		const realTarget = fs.realpathSync(resolvedTarget);
		const realRel = path.relative(realRoot, realTarget);
		if (!realRel || realRel.startsWith('..') || path.isAbsolute(realRel)) return false;
	}
	return true;
}

function resolveMediaTarget(scope, rawRelPath, { runsDir, referencesDir, captureDirs }) {
	if (!rawRelPath || rawRelPath.includes('\0') || rawRelPath.includes('\\')) {
		return { status: 403, error: 'Forbidden media path' };
	}

	const segments = rawRelPath.split('/').filter((s) => s.length > 0);
	if (segments.length === 0 || segments.some((s) => s === '..' || s === '.')) {
		return { status: 403, error: 'Path traversal blocked' };
	}

	let baseDir = null;
	let innerSegments = segments;

	if (scope === 'runs') {
		baseDir = runsDir;
	} else if (scope === 'references') {
		baseDir = referencesDir;
	} else if (scope === 'captures') {
		if (/^\d+$/.test(segments[0]) && segments.length > 1) {
			const idx = Number(segments[0]);
			if (idx >= 0 && idx < captureDirs.length) {
				baseDir = captureDirs[idx];
				innerSegments = segments.slice(1);
			}
		}
		if (!baseDir && captureDirs.length > 0) {
			for (const dir of captureDirs) {
				const candidate = path.resolve(dir, ...innerSegments);
				if (isContainedPath(dir, candidate) && fs.existsSync(candidate)) {
					return { status: 200, filePath: candidate };
				}
			}
			baseDir = captureDirs[0];
		}
	} else {
		return { status: 403, error: `Unknown media scope "${scope}"` };
	}

	if (!baseDir) {
		return { status: 404, error: 'No directory configured for scope' };
	}

	const candidate = path.resolve(baseDir, ...innerSegments);
	if (!isContainedPath(baseDir, candidate)) {
		return { status: 403, error: 'Path escapes allowed root' };
	}

	return { status: 200, filePath: candidate };
}

function listImagesRecursive(dirPath, maxDepth = 3, depth = 0) {
	if (!fs.existsSync(dirPath) || depth > maxDepth) return [];
	const out = [];
	const entries = fs.readdirSync(dirPath, { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name));
	for (const entry of entries) {
		const full = path.join(dirPath, entry.name);
		if (entry.isDirectory()) {
			out.push(...listImagesRecursive(full, maxDepth, depth + 1));
		} else if (entry.isFile() && IMAGE_EXTENSIONS.has(path.extname(entry.name).toLowerCase())) {
			out.push(full);
		}
	}
	return out;
}

function shuffleInPlace(arr) {
	for (let i = arr.length - 1; i > 0; i--) {
		const j = crypto.randomInt(0, i + 1);
		[arr[i], arr[j]] = [arr[j], arr[i]];
	}
	return arr;
}

function loadCorpusMap(repoRoot) {
	const corpusPath = path.join(repoRoot, 'eval/sora-lab/corpus.json');
	const items = readJsonSafe(corpusPath, []);
	const map = new Map();
	if (Array.isArray(items)) {
		for (const item of items) {
			if (item && item.id) map.set(item.id, item);
		}
	}
	return map;
}

function scanGenerationsAndItems(runsDir, captureDirs, corpusMap) {
	const generations = [];
	const soraItems = [];

	if (fs.existsSync(runsDir)) {
		const genEntries = fs
			.readdirSync(runsDir, { withFileTypes: true })
			.filter((d) => d.isDirectory())
			.sort((a, b) => a.name.localeCompare(b.name));

		for (const genEntry of genEntries) {
			const genId = genEntry.name;
			const genPath = path.join(runsDir, genId);
			const decisionInput = readJsonSafe(path.join(genPath, 'decision-input.json'));
			const curatedLessons = readJsonSafe(path.join(genPath, 'curated-lessons.json'));
			const scenarios = [];
			let totalPass1 = 0;
			let totalFinal = 0;

			const scenarioEntries = fs
				.readdirSync(genPath, { withFileTypes: true })
				.filter((d) => d.isDirectory() && d.name !== 'blind' && !d.name.startsWith('.'))
				.sort((a, b) => a.name.localeCompare(b.name));

			for (const scEntry of scenarioEntries) {
				const scenarioId = scEntry.name;
				const scPath = path.join(genPath, scenarioId);
				const summary = readJsonSafe(path.join(scPath, 'summary.json')) || {};
				const pass1Report = readJsonSafe(path.join(scPath, 'render-report-pass1.json')) || {};

				const pass1Diags = Array.isArray(summary.pass1_diagnostics)
					? summary.pass1_diagnostics
					: Array.isArray(pass1Report.diagnostics)
						? pass1Report.diagnostics
						: [];
				const finalDiags = Array.isArray(summary.final_diagnostics) ? summary.final_diagnostics : [];
				totalPass1 += pass1Diags.length;
				totalFinal += finalDiags.length;

				const capturesDir = path.join(scPath, 'captures');
				const allImages = fs.existsSync(capturesDir)
					? listImagesRecursive(capturesDir, 1)
					: listImagesRecursive(scPath, 1);

				const imageUrls = allImages.map((abs) => {
					const rel = path.relative(runsDir, abs).split(path.sep).join('/');
					return `/api/media/runs/${rel}`;
				});

				const overviewUrl =
					imageUrls.find((u) => u.endsWith('/overview.png')) ?? imageUrls[0] ?? null;
				const corpusInfo = corpusMap.get(scenarioId);
				const firstScreen = Array.isArray(summary.screens) ? summary.screens[0] : null;
				const score = typeof summary.score === 'number' ? summary.score : null;

				scenarios.push({
					scenario_id: scenarioId,
					pass1_diagnostics_count: pass1Diags.length,
					final_diagnostics_count: finalDiags.length,
					pass1_diagnostics: pass1Diags,
					final_diagnostics: finalDiags,
					image_count: imageUrls.length,
					overview_url: overviewUrl,
					score,
				});

				if (overviewUrl) {
					soraItems.push({
						id: `${genId}:${scenarioId}`,
						label: firstScreen?.name || `${scenarioId} · ${genId}`,
						generation: genId,
						scenario_id: scenarioId,
						subject_type: 'sora_gen',
						title: firstScreen?.name || scenarioId,
						subtitle: corpusInfo?.vertical || (summary.screens ? `${summary.screens.length} screens` : genId),
						scenario_title: corpusInfo?.prompt?.slice(0, 120) || firstScreen?.name || scenarioId,
						image_url: overviewUrl,
						images: imageUrls,
						diagnostics_count: finalDiags.length || pass1Diags.length,
						score,
						vertical: corpusInfo?.vertical || 'general',
						tier: 'sora_gen',
						url: '',
					});
				}
			}

			generations.push({
				id: genId,
				scenario_count: scenarios.length,
				total_pass1_diagnostics: totalPass1,
				total_final_diagnostics: totalFinal,
				lessons_count: Array.isArray(curatedLessons) ? curatedLessons.length : 0,
				decision_input: decisionInput,
				scenarios,
			});
		}
	}

	const captureSummaries = [];
	captureDirs.forEach((dir, idx) => {
		const imgs = listImagesRecursive(dir, 2);
		captureSummaries.push({ index: idx, path: dir, image_count: imgs.length });
		for (const abs of imgs) {
			const rel = path.relative(dir, abs).split(path.sep).join('/');
			const base = path.basename(abs, path.extname(abs));
			soraItems.push({
				id: `capture-${idx}:${rel}`,
				label: base,
				generation: `captures-${idx}`,
				scenario_id: base,
				subject_type: 'sora_gen',
				title: base,
				subtitle: path.basename(dir),
				scenario_title: base,
				image_url: `/api/media/captures/${idx}/${rel}`,
				images: [`/api/media/captures/${idx}/${rel}`],
				diagnostics_count: 0,
				score: null,
				vertical: 'capture',
				tier: 'capture',
				url: '',
			});
		}
	});

	return { generations, captureSummaries, soraItems };
}

export function findReferenceHeroUrl(referencesDir, slug) {
	const slugDir = path.join(referencesDir, slug);
	const preferred = ['crawl/hero.png', 'crawl/hero.webp', 'crawl/desktop.png', 'hero.png', 'hero.webp'];
	for (const rel of preferred) {
		if (fs.existsSync(path.join(slugDir, rel))) {
			return `/api/media/references/${slug}/${rel}`;
		}
	}
	const imgs = listImagesRecursive(slugDir, 2);
	if (imgs.length === 0) return null;
	const rel = path.relative(referencesDir, imgs[0]).split(path.sep).join('/');
	return `/api/media/references/${rel}`;
}

const REFERENCE_FILENAME_ALIASES = {
	tolan: {
		defaultSlug: 'warm-companion-orb',
		candidates: ['warm-companion-orb', 'orbital-companion-planet'],
		name: 'Tolan',
	},
	pickle: {
		defaultSlug: 'playful-companion-dunes',
		candidates: ['playful-companion-dunes', 'playful-agent-mascot-home'],
		name: 'Pickle',
	},
	linear: {
		defaultSlug: 'obsidian-issue-tracker',
		candidates: ['obsidian-issue-tracker'],
		name: 'Linear',
	},
	stripe: {
		defaultSlug: 'fintech-mesh-billing',
		candidates: ['fintech-mesh-billing', 'light-weight-payment-infra'],
		name: 'Stripe',
	},
	anthropic: {
		defaultSlug: 'warm-editorial-ai',
		candidates: ['warm-editorial-ai', 'ivory-serif-research'],
		name: 'Anthropic',
	},
	nomi: {
		defaultSlug: 'nomi-build',
		candidates: ['nomi', 'nomi-build'],
		name: 'Nomi',
	},
};

const VERIFICATION_DIMENSION_LABELS = [
	['colours', 'Colors'],
	['typography', 'Typography'],
	['layout', 'Layout'],
	['surfaces', 'Surfaces'],
	['elevation', 'Shadows'],
];

function prettifySlug(raw) {
	const cleaned = String(raw || '')
		.replace(/^ref:/, '')
		.replace(/[:_/]+/g, '-')
		.replace(/-+/g, '-')
		.replace(/^-|-$/g, '');
	if (!cleaned) return 'Item';
	return cleaned
		.split('-')
		.filter(Boolean)
		.map((part) => part.charAt(0).toUpperCase() + part.slice(1))
		.join(' ');
}

export function scanReferences(referencesDir) {
	const rawIndex = readJsonSafe(path.join(referencesDir, 'index.json'));
	const indexEntries = Array.isArray(rawIndex?.entries)
		? rawIndex.entries
		: Array.isArray(rawIndex?.references)
			? rawIndex.references
			: Array.isArray(rawIndex?.items)
				? rawIndex.items
				: Array.isArray(rawIndex)
					? rawIndex
					: [];

	const bySlug = new Map();
	for (const entry of indexEntries) {
		if (!entry || !entry.slug) continue;
		bySlug.set(entry.slug, { ...entry });
	}

	if (fs.existsSync(referencesDir)) {
		const dirs = fs
			.readdirSync(referencesDir, { withFileTypes: true })
			.filter((d) => d.isDirectory() && !d.name.startsWith('.'));
		for (const d of dirs) {
			if (!bySlug.has(d.name)) {
				bySlug.set(d.name, { slug: d.name });
			}
		}
	}

	const refs = [];
	for (const [slug, meta] of bySlug.entries()) {
		const heroUrl = findReferenceHeroUrl(referencesDir, slug);
		const needsBrand =
			(!meta.ground_hex ||
				!meta.surface_hex ||
				!meta.accent_hex ||
				!meta.ink_hex ||
				!meta.url ||
				!meta.mode ||
				(!meta.title && !meta.name) ||
				(!meta.typography_ratios?.display_font && !meta.display_font) ||
				(!meta.typography_ratios?.body_font && !meta.body_font));
		const brand = needsBrand
			? readJsonSafe(path.join(referencesDir, slug, 'brand-system.json'))
			: null;
		const resolvedName = meta.title || meta.name || brand?.overview?.title || brand?.name || prettifySlug(slug);
		const resolvedUrl = meta.url || brand?.overview?.url || brand?.url || '';
		const resolvedMode = meta.mode || brand?.overview?.mode || brand?.colours?.baseline?.mode || 'dark';
		const resolvedVertical = meta.vertical || brand?.overview?.vertical || brand?.vertical || 'general';
		const resolvedTier = meta.tier || brand?.tier || 'standard';
		const resolvedBestFor = meta.best_for || meta.tagline || brand?.overview?.best_for || null;
		const displayFont =
			meta.typography_ratios?.display_font ||
			meta.display_font ||
			brand?.typography?.highlights?.display_font ||
			null;
		const bodyFont =
			meta.typography_ratios?.body_font ||
			meta.body_font ||
			brand?.typography?.highlights?.body_font ||
			null;
		const groundHex = meta.ground_hex || brand?.colours?.baseline?.ground || null;
		const surfaceHex = meta.surface_hex || brand?.colours?.baseline?.surface || null;
		const accentHex = meta.accent_hex || brand?.colours?.baseline?.accent || null;
		const inkHex = meta.ink_hex || brand?.colours?.baseline?.ink || null;

		refs.push({
			...meta,
			slug,
			id: `ref:${slug}`,
			name: resolvedName,
			label: resolvedName,
			generation: 'reference',
			subject_type: 'reference',
			title: resolvedName,
			subtitle: meta.tagline || resolvedBestFor || resolvedVertical || resolvedUrl || '',
			vertical: resolvedVertical,
			mode: resolvedMode,
			tier: resolvedTier,
			ground_hex: groundHex,
			surface_hex: surfaceHex,
			accent_hex: accentHex,
			ink_hex: inkHex,
			display_font: displayFont,
			body_font: bodyFont,
			best_for: resolvedBestFor,
			url: resolvedUrl,
			source_url: resolvedUrl,
			image_url: heroUrl,
			hero_image_url: heroUrl,
			preview_image_url: heroUrl,
			tags: Array.isArray(meta.tags) ? meta.tags : [],
			diagnostics_count: 0,
			score: null,
		});
	}

	return refs;
}

export function normalizeBrandSystem(slug, meta, brandSystem, heroUrl) {
	const bs = brandSystem && typeof brandSystem === 'object' ? brandSystem : {};
	const overview = bs.overview || {};
	const identity = bs.brand_identity || {};
	const baseline = bs.colours?.baseline || bs.palette || {};
	const typo = bs.typography || {};
	const typoHighlights = typo.highlights || {};
	const surfaces = bs.surfaces || {};
	const layout = bs.layout || {};
	const elevation = bs.elevation || {};
	const interactions = bs.interactions || {};
	const motion = bs.motion_design || {};
	const nav = bs.navigation?.top_navigation || bs.navigation || {};
	const icons = bs.icons || {};
	const rawSections = Array.isArray(bs.page_sections) ? bs.page_sections : [];
	const rawAssets = bs.media?.website_assets || {};

	const colorTokens = [];
	const roleMap = [
		['ground', baseline.ground || meta?.ground_hex, 'Canvas background'],
		['surface', baseline.surface || meta?.surface_hex, 'Elevated card surface'],
		['ink', baseline.ink || meta?.ink_hex, 'Primary foreground text'],
		['muted', baseline.muted, 'Secondary caption text'],
		['accent', baseline.accent || meta?.accent_hex, 'Primary action accent'],
	];
	for (const [role, hex, evidence] of roleMap) {
		if (typeof hex === 'string' && hex.trim()) {
			colorTokens.push({
				role,
				hex: hex.trim(),
				evidence,
				contrast_note: role === 'ink' || role === 'muted' ? 'Verify WCAG AA against ground and surface.' : 'Measured baseline token.',
			});
		}
	}

	const scaleSteps = [];
	for (const group of ['titles', 'paragraphs', 'labels']) {
		const entries = Array.isArray(typo[group]) ? typo[group] : [];
		if (entries[0]) {
			const e = entries[0];
			scaleSteps.push(`${group}: ${e.font_size || '16px'} / ${e.line_height || 'normal'} (${e.font_weight || '400'})`);
		}
	}

	const motionPatterns = Array.isArray(motion.global_patterns) ? motion.global_patterns : [];
	const findMotion = (prop) => {
		const hit = motionPatterns.find((p) => String(p.property || '').toLowerCase().includes(prop));
		return hit ? `${hit.duration || '160ms'} ${hit.easing || 'ease-out'}` : '';
	};

	const pageSections = rawSections.map((sec, idx) => ({
		order: Number.isFinite(Number(sec.index)) ? Number(sec.index) : idx + 1,
		name: sec.heading || prettifySlug(sec.role || sec.tag || `section-${idx + 1}`),
		role: sec.role || sec.tag || 'section',
		notes: [
			sec.layout_mode ? `${sec.layout_mode}` : '',
			sec.columns ? `${sec.columns} col` : '',
			sec.bg_color ? `bg ${sec.bg_color}` : '',
		]
			.filter(Boolean)
			.join(' · '),
	}));

	const websiteAssets = [];
	if (rawAssets.og_image) {
		websiteAssets.push({
			kind: 'og_image',
			label: 'Open Graph Preview',
			url: rawAssets.og_image,
			dimensions: '1200×630',
			license_action: 'Reference only — do not ship verbatim.',
		});
	}
	if (Array.isArray(rawAssets.images)) {
		for (const img of rawAssets.images.slice(0, 8)) {
			if (!img?.src) continue;
			websiteAssets.push({
				kind: 'image',
				label: img.alt || path.basename(img.src.split('?')[0] || 'asset'),
				url: img.src,
				dimensions: img.width && img.height ? `${img.width}×${img.height}` : 'auto',
				license_action: 'Replace with licensed or generated art.',
			});
		}
	}

	const title = overview.title || meta?.title || meta?.name || prettifySlug(slug);
	const displayFont = typoHighlights.display_font || meta?.display_font || 'Inter';
	const bodyFont = typoHighlights.body_font || meta?.body_font || displayFont;
	const monoFont = typoHighlights.mono_font || meta?.typography_ratios?.mono_font || 'JetBrains Mono';
	const borders = Array.isArray(elevation.borders) ? elevation.borders : [];
	const shadows = Array.isArray(elevation.shadows) ? elevation.shadows : [];

	return {
		slug,
		source_url: overview.url || meta?.source_url || meta?.url || '',
		extracted_at: overview.captured_at || null,
		confidence_tier: meta?.tier || 'standard',
		hero_image_url: heroUrl || meta?.hero_image_url || null,
		overview: {
			title,
			summary: identity.executive_synthesis || overview.best_for || meta?.best_for || '',
			aesthetic_mode: overview.mode || meta?.mode || 'dark',
			vertical: overview.vertical || meta?.vertical || 'general',
			evidence_notes: [
				identity.style_classification?.forensic_evidence,
				...(Array.isArray(bs.colours?.insights) ? bs.colours.insights.slice(0, 2) : []),
			].filter(Boolean),
		},
		brand_identity: {
			brand_name: title,
			voice_tone: identity.copy_tone || 'Clear, direct product voice',
			visual_archetype: overview.archetype || identity.style_classification?.primary || 'editorial',
			avoid_rules: [
				'Avoid raw competitor brand names, logos, or copied copy.',
				'Avoid unreferenced neon gradients or noisy drop shadows.',
			],
		},
		colours: {
			tokens: colorTokens,
			ratio_rule: '60% ground · 30% surface/ink · 10% accent',
		},
		typography: {
			display_font: displayFont,
			body_font: bodyFont,
			mono_font: monoFont,
			open_license_swap: `${displayFont} / ${bodyFont} (or Geist / Inter / JetBrains Mono)`,
			scale_steps: scaleSteps,
		},
		surfaces: {
			radius_scale: interactions.button_group?.primary_radius ? [interactions.button_group.primary_radius, '12px', '8px'] : ['12px', '8px', '999px'],
			border_style: borders[0] || '1px solid hairline',
			material_notes: [
				surfaces.texture_style || '',
				...(Array.isArray(surfaces.highlights) ? surfaces.highlights : []),
			]
				.filter(Boolean)
				.join(' · '),
		},
		layout: {
			container_max_width: layout.grid?.container_max_width || '1280px',
			grid_system: layout.classification || `${layout.grid?.max_columns || 12}-column grid`,
			spacing_rhythm: layout.section_separation || '4px / 8px cadence',
			column_proportions: layout.grid?.max_columns ? `Up to ${layout.grid.max_columns} columns` : 'Responsive single to multi-column',
		},
		elevation: {
			shadow_strategy: shadows.length > 0 ? shadows[0] : 'Flat hairline layering',
			layering_stack: shadows.slice(0, 4),
		},
		interactions: {
			working_widgets: Array.isArray(interactions.buttons)
				? interactions.buttons.slice(0, 6).map((b) => b.label).filter(Boolean)
				: [],
			static_media: bs.media?.logos?.header_logotype_svg ? ['header logo'] : [],
			focus_style: interactions.links?.hover_feedback || 'Subtle surface and border shift',
		},
		structure: {
			landmarks: pageSections.map((s) => s.role),
			heading_hierarchy: Array.isArray(typo.titles) ? typo.titles.map((t) => `${t.tag || 'h1'} ${t.font_size || ''}`.trim()) : [],
		},
		motion_design: {
			on_load: findMotion('opacity') || 'Subtle fade-in on mount',
			hover: findMotion('background') || '120ms ease surface shift',
			press: findMotion('transform') || '120ms ease subtle press',
			scroll_reveal: Array.isArray(motion.insights) ? motion.insights[0] || '' : '',
			easing_curve: motionPatterns[0]?.easing || 'ease-out',
		},
		navigation: {
			pattern: nav.position || 'sticky',
			items: nav.link_count ? [`${nav.link_count} nav links`] : [],
			mobile_pattern: 'Responsive drawer / compact header',
		},
		icons: {
			library: icons.count ? `${icons.count} inline vector icons` : 'Lucide / monoline SVG',
			stroke_weight: '1.5px',
			sizing_rule: '16px UI / 20px navigation',
		},
		page_sections: pageSections,
		website_assets: websiteAssets,
		taste_card: {
			title,
			ground_hex: baseline.ground || meta?.ground_hex || null,
			surface_hex: baseline.surface || meta?.surface_hex || null,
			ink_hex: baseline.ink || meta?.ink_hex || null,
			accent_hex: baseline.accent || meta?.accent_hex || null,
			numeric_rules: [
				`mode: ${overview.mode || meta?.mode || 'dark'}`,
				`container: ${layout.grid?.container_max_width || '1280px'}`,
				`display: ${displayFont}`,
				`body: ${bodyFont}`,
			],
		},
	};
}

function scoreToStatus(pct) {
	const value = Number(pct ?? 0);
	if (value >= 85) return 'emerald';
	if (value >= 60) return 'amber';
	return 'red';
}

function resolveAliasToken(token, refsBySlug) {
	const lower = String(token || '').toLowerCase();
	const alias = REFERENCE_FILENAME_ALIASES[lower];
	if (alias) {
		for (const candidate of alias.candidates) {
			if (refsBySlug.has(candidate)) {
				const ref = refsBySlug.get(candidate);
				return { slug: ref.slug, name: alias.name || ref.name, heroUrl: ref.hero_image_url || ref.image_url || null };
			}
		}
		return { slug: alias.defaultSlug, name: alias.name, heroUrl: null };
	}
	if (refsBySlug.has(lower)) {
		const ref = refsBySlug.get(lower);
		return { slug: ref.slug, name: ref.name, heroUrl: ref.hero_image_url || ref.image_url || null };
	}
	for (const [slug, ref] of refsBySlug.entries()) {
		if (lower && (slug.includes(lower) || String(ref.name || '').toLowerCase().includes(lower))) {
			return { slug: ref.slug, name: ref.name, heroUrl: ref.hero_image_url || ref.image_url || null };
		}
	}
	return { slug: lower || null, name: prettifySlug(token), heroUrl: null };
}

function normalizeVerification(data, id, fileName, refsBySlug) {
	const stem = String(fileName || id || '').replace(/\.json$/i, '');
	const vsMatch = /^(.+?)-vs-(.+?)(?:-(clone|inspired|inspired_layout))?$/i.exec(stem);

	const rawRefToken = data.reference_slug || data.reference || (vsMatch ? vsMatch[1] : null);
	const resolvedRef = rawRefToken ? resolveAliasToken(rawRefToken, refsBySlug) : { slug: null, name: 'Reference', heroUrl: null };
	const referenceSlug = data.reference_slug || resolvedRef.slug;
	const referenceName = data.reference_name || resolvedRef.name || prettifySlug(referenceSlug);
	const referencePreviewUrl =
		data.reference_preview_url ||
		resolvedRef.heroUrl ||
		(referenceSlug && refsBySlug.get(referenceSlug)?.hero_image_url) ||
		null;

	let candidateLabel = data.candidate_label || null;
	let candidatePreviewUrl = data.candidate_preview_url || null;
	if (vsMatch) {
		const resolvedCand = resolveAliasToken(vsMatch[2], refsBySlug);
		if (!candidateLabel) candidateLabel = resolvedCand.name;
		if (!candidatePreviewUrl) candidatePreviewUrl = resolvedCand.heroUrl;
	}
	if (!candidateLabel) {
		candidateLabel = data.url || prettifySlug(id);
	}

	const rawMode = String(data.mode || (vsMatch?.[3] || 'clone')).toLowerCase();
	const mode = rawMode.includes('inspired') ? 'inspired_layout' : 'clone';
	const overall = Number(data.overall_aligned_percent ?? data.overall_aligned_pct ?? data.score ?? 0);

	const rawDims = data.dimensions;
	let dimensions = [];
	const deviations = Array.isArray(data.deviations) ? [...data.deviations] : [];
	if (Array.isArray(rawDims)) {
		dimensions = rawDims;
	} else if (rawDims && typeof rawDims === 'object') {
		for (const [key, label] of VERIFICATION_DIMENSION_LABELS) {
			const dim = rawDims[key];
			if (!dim || typeof dim !== 'object') continue;
			const pct = Number(dim.aligned_pct ?? dim.aligned_percent ?? 0);
			const tokens = Array.isArray(dim.tokens) ? dim.tokens : [];
			const firstDrift = tokens.find((t) => t?.not_in_reference);
			const sampleToken = firstDrift || tokens[0];
			dimensions.push({
				dimension: label,
				aligned_percent: pct,
				status: scoreToStatus(pct),
				reference_value: sampleToken?.left !== undefined ? String(sampleToken.left) : null,
				candidate_value: sampleToken?.right !== undefined ? String(sampleToken.right) : null,
			});
			if (!Array.isArray(data.deviations)) {
				for (const tok of tokens) {
					if (!tok?.not_in_reference) continue;
					deviations.push({
						category: label,
						label: tok.token || tok.role || label,
						detail: [
							tok.left !== undefined ? `ref ${tok.left}` : '',
							tok.right !== undefined ? `candidate ${tok.right}` : '',
							tok.delta_e !== null && tok.delta_e !== undefined ? `dE ${tok.delta_e}` : '',
						]
							.filter(Boolean)
							.join(' vs '),
						not_in_reference: true,
					});
				}
			}
		}
	}

	const rawIdentity = Array.isArray(data.visual_identity) ? data.visual_identity : [];
	const dimPctByAxis = {
		palette: rawDims?.colours?.aligned_pct,
		typography: rawDims?.typography?.aligned_pct,
		components: rawDims?.surfaces?.aligned_pct,
		layout: rawDims?.layout?.aligned_pct,
		elevation: rawDims?.elevation?.aligned_pct,
	};
	const visualIdentity = rawIdentity.map((item) => {
		if (!item || typeof item !== 'object') return item;
		if (item.axis) return item;
		const axis = item.category || 'General';
		const dimScore = dimPctByAxis[String(axis).toLowerCase()];
		return {
			axis,
			reference_observation: item.region_hint || '',
			candidate_observation: item.summary || '',
			aligned_percent: typeof dimScore === 'number' ? dimScore : overall,
			verdict: item.forensic_rationale || 'Check',
		};
	});

	const normalizedReport = {
		id,
		mode,
		reference_name: referenceName,
		reference_url: data.reference_url || (referenceSlug && refsBySlug.get(referenceSlug)?.source_url) || '',
		candidate_label: candidateLabel,
		overall_aligned_percent: overall,
		dimensions,
		deviations,
		visual_identity: visualIdentity,
		fix_patch_prompt: typeof data.fix_patch_prompt === 'string' ? data.fix_patch_prompt : '',
	};

	return {
		...data,
		id,
		...(fileName ? { file: fileName } : {}),
		overall_aligned_percent: overall,
		reference_name: referenceName,
		reference_slug: referenceSlug,
		candidate_label: candidateLabel,
		reference_preview_url: referencePreviewUrl,
		candidate_preview_url: candidatePreviewUrl,
		normalized_report: normalizedReport,
	};
}

function normalizeVotePayload(req, body) {
	const rawMode = body.mode;
	let mode;
	if (rawMode === 'duel' || rawMode === 'pairwise') mode = 'pairwise';
	else if (rawMode === 'triage' || rawMode === 'single' || rawMode === 'single_swipe') mode = 'single_swipe';
	else if (rawMode) mode = rawMode;

	const rawVerdict = body.verdict || body.decision || body.winner;
	let verdict = rawVerdict;
	if (rawVerdict === 'prefer_left') verdict = 'left';
	else if (rawVerdict === 'prefer_right') verdict = 'right';

	const idHints = [body.target_id, body.candidate_id, body.winner_id, body.left_id, body.right_id]
		.filter((v) => typeof v === 'string');
	const subjectType = body.subject_type
		? body.subject_type
		: idHints.some((v) => v.startsWith('ref:'))
			? 'reference'
			: 'sora_gen';

	let candidateId = body.candidate_id;
	if (mode === 'single_swipe') {
		candidateId = body.candidate_id || body.target_id || null;
	}

	let winnerId = body.winner_id || null;
	let loserId = body.loser_id || null;
	if (mode === 'pairwise') {
		if (!winnerId || !loserId) {
			if (verdict === 'right' && body.left_id && body.right_id) {
				winnerId = winnerId || body.right_id;
				loserId = loserId || body.left_id;
			} else if (body.left_id && body.right_id) {
				winnerId = winnerId || body.left_id;
				loserId = loserId || body.right_id;
			} else {
				winnerId = winnerId || body.left_id || null;
				loserId = loserId || body.right_id || null;
			}
		}
	}

	const reasonTags = Array.isArray(body.reason_tags)
		? body.reason_tags
		: Array.isArray(body.tags)
			? body.tags
			: [];
	const comment = body.comment ?? body.notes ?? '';
	const headerExpert = req.headers['x-expert-id'];
	const headerRole = req.headers['x-expert-role'];
	const expertId =
		body.expert_id ||
		(typeof headerExpert === 'string' && headerExpert.trim() ? headerExpert.trim() : 'expert');
	const expertRole =
		body.expert_role ||
		(typeof headerRole === 'string' && headerRole.trim() ? headerRole.trim() : null);

	return {
		...body,
		expert_id: expertId,
		expert_role: expertRole,
		...(mode ? { mode } : {}),
		...(verdict !== undefined ? { verdict } : {}),
		winner: body.winner !== undefined ? body.winner : verdict,
		subject_type: subjectType,
		...(mode === 'single_swipe' ? { candidate_id: candidateId } : {}),
		...(mode === 'pairwise' ? { winner_id: winnerId, loser_id: loserId } : {}),
		reason_tags: reasonTags,
		tags: reasonTags,
		comment,
	};
}

function toSideCard(item, blindedLabel) {
	return {
		id: item.id,
		label: blindedLabel || item.label,
		generation: item.generation,
		generation_id: item.generation,
		slug: item.slug || null,
		title: item.title,
		subtitle: item.subtitle,
		vertical: item.vertical || 'general',
		tier: item.tier || 'standard',
		mode: item.mode || 'dark',
		ground_hex: item.ground_hex || null,
		accent_hex: item.accent_hex || null,
		tags: Array.isArray(item.tags) ? item.tags : [],
		url: item.url || '',
		image_url: item.image_url,
		preview_image_url: item.image_url,
		diagnostics_count: item.diagnostics_count ?? 0,
		score: item.score ?? null,
	};
}

function extractVotedKeys(votes, expert) {
	const itemIds = new Set();
	const pairKeys = new Set();
	if (!expert || !Array.isArray(votes)) return { itemIds, pairKeys };
	for (const v of votes) {
		if (!v || v.expert_id !== expert) continue;
		if (v.pair_id) pairKeys.add(v.pair_id);
		if (v.target_id) itemIds.add(v.target_id);
		if (v.candidate_id) itemIds.add(v.candidate_id);
		if (v.left_id && v.right_id) {
			pairKeys.add([v.left_id, v.right_id].sort().join('||'));
		}
	}
	return { itemIds, pairKeys };
}

function buildPairwiseDeck(soraItems, refItems, subject, voted) {
	const soraPairs = [];
	const refPairs = [];

	if (subject === 'all' || subject === 'sora_gen') {
		const byScenario = new Map();
		for (const item of soraItems) {
			if (!item.image_url) continue;
			const list = byScenario.get(item.scenario_id) || [];
			list.push(item);
			byScenario.set(item.scenario_id, list);
		}
		for (const [scenarioId, items] of byScenario.entries()) {
			const sorted = [...items].sort((a, b) => a.generation.localeCompare(b.generation));
			for (let i = 0; i < sorted.length; i++) {
				for (let j = i + 1; j < sorted.length; j++) {
					if (sorted[i].generation === sorted[j].generation) continue;
					const flip = crypto.randomInt(0, 2) === 1;
					const leftItem = flip ? sorted[j] : sorted[i];
					const rightItem = flip ? sorted[i] : sorted[j];
					const pairId = `pair-${scenarioId}-${sorted[i].generation}-${sorted[j].generation}`;
					const unordered = [leftItem.id, rightItem.id].sort().join('||');
					if (voted.pairKeys.has(pairId) || voted.pairKeys.has(unordered)) continue;
					const scenarioTitle = leftItem.scenario_title || scenarioId;
					soraPairs.push({
						id: pairId,
						pair_id: pairId,
						scenario_id: scenarioId,
						subject_type: 'sora_gen',
						scenario_title: scenarioTitle,
						prompt: scenarioTitle,
						modality: 'design',
						left: toSideCard(leftItem, 'Candidate A'),
						right: toSideCard(rightItem, 'Candidate B'),
					});
				}
			}
		}
	}

	if (subject === 'all' || subject === 'reference') {
		const refPool = refItems.filter((r) => Boolean(r.image_url));
		for (let i = 0; i + 1 < refPool.length; i += 2) {
			const flip = crypto.randomInt(0, 2) === 1;
			const leftItem = flip ? refPool[i + 1] : refPool[i];
			const rightItem = flip ? refPool[i] : refPool[i + 1];
			const pairId = `pair-ref-${leftItem.slug}-vs-${rightItem.slug}`;
			const unordered = [leftItem.id, rightItem.id].sort().join('||');
			if (voted.pairKeys.has(pairId) || voted.pairKeys.has(unordered)) continue;
			const scenarioTitle = `${leftItem.title} vs ${rightItem.title}`;
			refPairs.push({
				id: pairId,
				pair_id: pairId,
				scenario_id: leftItem.vertical || 'reference',
				subject_type: 'reference',
				scenario_title: scenarioTitle,
				prompt: leftItem.scenario_title || scenarioTitle,
				modality: 'design',
				left: toSideCard(leftItem, 'Reference A'),
				right: toSideCard(rightItem, 'Reference B'),
			});
		}
	}

	shuffleInPlace(soraPairs);
	shuffleInPlace(refPairs);
	return [...soraPairs, ...refPairs];
}

function buildSingleDeck(soraItems, refItems, subject, voted) {
	let pool = [];
	if (subject === 'sora_gen') pool = [...soraItems];
	else if (subject === 'reference') pool = [...refItems];
	else pool = [...soraItems, ...refItems];

	const cards = pool
		.filter((item) => item.image_url && !voted.itemIds.has(item.id))
		.map((item) => ({
			...toSideCard(item, item.label),
			subject_type: item.subject_type,
			scenario_id: item.scenario_id || item.slug,
		}));

	return shuffleInPlace(cards);
}

function resolveEntrySlug(entry) {
	if (!entry || typeof entry !== 'object') return '';
	if (typeof entry.slug === 'string' && entry.slug.trim()) {
		return entry.slug.trim().replace(/^ref:/, '');
	}
	if (typeof entry.id === 'string' && entry.id.trim()) {
		return entry.id.trim().replace(/^ref:/, '');
	}
	return '';
}

function buildLookupMaps(refItems, rankings) {
	const refBySlug = new Map();
	for (const ref of refItems) {
		if (ref?.slug) refBySlug.set(ref.slug, ref);
	}
	const lbById = new Map();
	for (const row of rankings) {
		if (row?.id) lbById.set(row.id, row);
	}
	return { refBySlug, lbById };
}

function enrichTournamentEntry(entry, refBySlug, lbById, referencesDir) {
	if (!entry || typeof entry !== 'object') return null;
	const slug = resolveEntrySlug(entry);
	const refId = entry.id || (slug ? `ref:${slug}` : '');
	const refMeta = slug ? refBySlug.get(slug) : null;
	const lbRow = lbById.get(refId) || (slug ? lbById.get(`ref:${slug}`) || lbById.get(slug) : null);
	const liveHero = slug ? findReferenceHeroUrl(referencesDir, slug) : null;

	return {
		...entry,
		...(slug ? { slug } : {}),
		...(refId ? { id: refId } : {}),
		hero_image_url: liveHero || refMeta?.hero_image_url || entry.hero_image_url || null,
		glicko_mu: lbRow?.mu ?? lbRow?.glicko_mu ?? entry.glicko_mu ?? entry.mu ?? null,
		glicko_phi: lbRow?.phi ?? lbRow?.glicko_phi ?? entry.glicko_phi ?? entry.phi ?? null,
		tier: refMeta?.tier || lbRow?.tier || entry.tier || 'gold',
		ground_hex: refMeta?.ground_hex ?? entry.ground_hex ?? null,
		accent_hex: refMeta?.accent_hex ?? entry.accent_hex ?? null,
		surface_hex: refMeta?.surface_hex ?? entry.surface_hex ?? null,
		display_font: refMeta?.display_font ?? entry.display_font ?? null,
		body_font: refMeta?.body_font ?? entry.body_font ?? null,
	};
}

function formatGolden10Subtitle(entry, rank) {
	const parts = [`#${rank}`];
	const streak = entry.win_streak ?? entry.streak ?? null;
	const wins = entry.wins ?? null;
	if (typeof streak === 'number') {
		parts.push(`${streak}W streak`);
	} else if (typeof wins === 'number') {
		parts.push(`${wins}W`);
	}
	const score = entry.score ?? entry.glicko_mu ?? entry.mu ?? null;
	if (typeof score === 'number') {
		parts.push(`score ${score}`);
	}
	return parts.join(' · ');
}

function buildGolden10Deck(tournament, referencesDir, voted, reset) {
	const winners = Array.isArray(tournament?.golden_winners) ? tournament.golden_winners : [];
	if (winners.length === 0) {
		return {
			mode: 'golden10',
			total: 0,
			remaining: 0,
			cards: [],
			pairs: [],
			has_tournament: false,
		};
	}

	const refBySlug = new Map();
	for (const ref of scanReferences(referencesDir)) {
		if (ref?.slug) refBySlug.set(ref.slug, ref);
	}

	const cards = winners.slice(0, 10).map((entry, idx) => {
		const slug = resolveEntrySlug(entry);
		const refMeta = slug ? refBySlug.get(slug) : null;
		const id = entry.id || (slug ? `ref:${slug}` : `golden-${idx + 1}`);
		const rank = Number.isFinite(Number(entry.rank)) ? Number(entry.rank) : idx + 1;
		const title = entry.title || entry.name || refMeta?.title || refMeta?.name || prettifySlug(slug || id);
		const heroUrl =
			(slug ? findReferenceHeroUrl(referencesDir, slug) : null) ||
			refMeta?.hero_image_url ||
			entry.hero_image_url ||
			entry.image_url ||
			null;
		const subtitle = formatGolden10Subtitle(entry, rank);

		return {
			id,
			label: `#${rank} · ${title}`,
			rank,
			generation: 'reference',
			generation_id: 'reference',
			slug: slug || null,
			title,
			subtitle,
			vertical: entry.vertical || refMeta?.vertical || 'general',
			tier: 'gold',
			mode: entry.mode || refMeta?.mode || 'dark',
			ground_hex: entry.ground_hex ?? refMeta?.ground_hex ?? null,
			accent_hex: entry.accent_hex ?? refMeta?.accent_hex ?? null,
			tags: Array.isArray(entry.tags) && entry.tags.length > 0 ? entry.tags : Array.isArray(refMeta?.tags) ? refMeta.tags : [],
			url: entry.url || refMeta?.url || '',
			image_url: heroUrl,
			preview_image_url: heroUrl,
			hero_image_url: heroUrl,
			diagnostics_count: 0,
			score: typeof entry.score === 'number' ? entry.score : null,
			subject_type: 'reference',
			scenario_id: 'golden10',
		};
	});

	const pairs = [];
	const king = cards[0];
	for (let i = 1; i < cards.length; i++) {
		const challenger = cards[i];
		const pairId = `koth-${king.slug || king.id}-vs-${challenger.slug || challenger.id}`;
		const unordered = [king.id, challenger.id].sort().join('||');
		if (!reset && (voted.pairKeys.has(pairId) || voted.pairKeys.has(unordered))) continue;
		const scenarioTitle = `#${king.rank} ${king.title} vs #${challenger.rank} ${challenger.title}`;
		pairs.push({
			id: pairId,
			pair_id: pairId,
			scenario_id: 'golden10',
			subject_type: 'reference',
			scenario_title: scenarioTitle,
			prompt: `King of the Hill: ${scenarioTitle}`,
			modality: 'design',
			left: king,
			right: challenger,
		});
	}

	return {
		mode: 'golden10',
		pool: 'golden10',
		has_tournament: true,
		total: pairs.length,
		remaining: pairs.length,
		cards,
		pairs,
		champion: king || null,
	};
}

function enrichGenerations(generations, votes) {
	const enriched = [];
	let prev = null;
	const latestIdx = generations.length - 1;
	for (let i = 0; i < generations.length; i++) {
		const g = generations[i];
		const d = g.decision_input || {};
		const candidate = d.candidate || {};
		const baseline = d.baseline || {};
		const trainMean =
			typeof candidate.trainMean === 'number'
				? candidate.trainMean
				: typeof d.trainMean === 'number'
					? d.trainMean
					: typeof baseline.trainMean === 'number'
						? baseline.trainMean
						: null;
		const holdoutMean =
			typeof candidate.holdoutMean === 'number'
				? candidate.holdoutMean
				: typeof d.holdoutMean === 'number'
					? d.holdoutMean
					: typeof baseline.holdoutMean === 'number'
						? baseline.holdoutMean
						: null;
		const trainDelta =
			typeof baseline.trainMean === 'number' && typeof candidate.trainMean === 'number'
				? Number((candidate.trainMean - baseline.trainMean).toFixed(2))
				: prev && typeof prev.train_mean === 'number' && typeof trainMean === 'number'
					? Number((trainMean - prev.train_mean).toFixed(2))
					: null;
		const holdoutDelta =
			typeof baseline.holdoutMean === 'number' && typeof candidate.holdoutMean === 'number'
				? Number((candidate.holdoutMean - baseline.holdoutMean).toFixed(2))
				: prev && typeof prev.holdout_mean === 'number' && typeof holdoutMean === 'number'
					? Number((holdoutMean - prev.holdout_mean).toFixed(2))
					: null;
		const pass1Delta = prev ? g.total_pass1_diagnostics - prev.total_pass1_diagnostics : 0;
		const zeroWeedVal = candidate.zeroWeedRate ?? baseline.zeroWeedRate;
		const zeroWeedPassed = typeof zeroWeedVal === 'number' ? zeroWeedVal >= 1 : g.total_final_diagnostics === 0;
		const tokenRatio = typeof candidate.tokenRatio === 'number' ? candidate.tokenRatio : 1;

		let label;
		if (g.id === 'gen-000') label = 'Baseline';
		else if (g.id === 'gen-001') label = 'Current';
		else label = prettifySlug(g.id);

		let status = 'candidate';
		if (i === 0) status = 'baseline';
		else if (i === latestIdx) status = 'champion';

		const row = {
			...g,
			gen_id: g.id,
			label,
			status,
			train_mean: trainMean,
			holdout_mean: holdoutMean,
			train_delta: trainDelta,
			holdout_delta: holdoutDelta,
			pass1_diagnostics: g.total_pass1_diagnostics,
			pass1_diagnostics_delta: pass1Delta,
			zero_weed_passed: zeroWeedPassed,
			token_ratio: tokenRatio,
			notes: `${g.scenario_count} scenarios · ${g.total_final_diagnostics} final diagnostics`,
		};
		enriched.push(row);
		prev = row;
	}

	const activeExperts = new Set(votes.map((v) => v?.expert_id).filter(Boolean)).size;
	const minVotes = 3;
	const recordedVotes = votes.length;
	const latest = enriched[enriched.length - 1] || null;
	const checks = [
		{ name: 'Expert votes quorum', passed: recordedVotes >= minVotes, detail: `${recordedVotes} / ${minVotes} votes recorded` },
		{ name: 'Zero weed regressions', passed: latest ? latest.zero_weed_passed : true, detail: latest ? (latest.zero_weed_passed ? 'Passed' : 'Needs fix') : 'Pending' },
		{ name: 'Token budget ratio', passed: latest ? latest.token_ratio <= 1.1 : true, detail: latest ? `${latest.token_ratio}x` : '1.0x' },
	];

	return {
		generations: enriched,
		gate_readiness: {
			ready: checks.every((c) => c.passed),
			tier1_experts_active: activeExperts,
			minimum_votes_required: minVotes,
			recorded_votes: recordedVotes,
			checks,
		},
		cli_helpers: [
			{
				title: 'Inspect Vote Leaderboard',
				command: 'node eval/sora-lab/cli.mjs votes leaderboard',
				description: 'Print Glicko-2 rankings and coach hints in the terminal.',
			},
			{
				title: 'Run Promotion Gate',
				command: 'node eval/sora-lab/cli.mjs decide --gen gen-001',
				description: 'Evaluate Keep-or-Revert rules across train, holdout, and expert votes.',
			},
			{
				title: 'Verify Website Against Reference',
				command: 'node eval/sora-lab/cli.mjs verify --reference stripe --url http://127.0.0.1:4173',
				description: 'Score color, type, layout, surface, and elevation parity.',
			},
		],
	};
}

function loadLlmJudgeResults(runsDir) {
	const results = [];
	if (!fs.existsSync(runsDir)) return results;
	const entries = fs.readdirSync(runsDir, { withFileTypes: true }).filter((d) => d.isDirectory());
	for (const entry of entries) {
		const decision = readJsonSafe(path.join(runsDir, entry.name, 'decision-input.json'));
		const resolved = decision?.blindSummary?.resolvedVotes;
		if (Array.isArray(resolved)) {
			for (const r of resolved) {
				results.push({
					generation: entry.name,
					...r,
					...(r.scenario_id ? {} : r.scenarioId ? { scenario_id: r.scenarioId } : {}),
					...(r.pair_id ? {} : r.pairId ? { pair_id: r.pairId } : {}),
				});
			}
		}
	}
	return results;
}

function deriveExpertsFallback(votes) {
	const counts = new Map();
	for (const v of votes) {
		if (!v || !v.expert_id) continue;
		counts.set(v.expert_id, (counts.get(v.expert_id) ?? 0) + 1);
	}
	return [...counts.entries()].map(([expert_id, count]) => ({ expert_id, count }));
}

function defaultRunScript(scriptPath, args, { cwd }) {
	return new Promise((resolve, reject) => {
		if (!fs.existsSync(scriptPath)) {
			reject(Object.assign(new Error(`Script not found: ${scriptPath}`), { statusCode: 501 }));
			return;
		}
		const child = nodeSpawn(process.execPath, [scriptPath, ...args], {
			cwd,
			stdio: ['ignore', 'pipe', 'pipe'],
		});
		let stdout = '';
		let stderr = '';
		const timer = setTimeout(() => {
			child.kill('SIGTERM');
			reject(Object.assign(new Error(`Script timed out: ${path.basename(scriptPath)}`), { statusCode: 504 }));
		}, 120_000);
		timer.unref();

		child.stdout.on('data', (d) => {
			stdout += d.toString('utf8');
		});
		child.stderr.on('data', (d) => {
			stderr += d.toString('utf8');
		});
		child.on('error', (err) => {
			clearTimeout(timer);
			reject(err);
		});
		child.on('close', (code) => {
			clearTimeout(timer);
			if (code !== 0) {
				reject(
					Object.assign(new Error(stderr.trim() || `Script exited with code ${code}`), {
						statusCode: 500,
					}),
				);
				return;
			}
			resolve({ code, stdout, stderr });
		});
	});
}

function parseScriptJsonOutput(stdout) {
	const trimmed = String(stdout || '').trim();
	if (!trimmed) return null;
	try {
		return JSON.parse(trimmed);
	} catch {
		const lines = trimmed.split('\n').reverse();
		for (const line of lines) {
			try {
				return JSON.parse(line);
			} catch {
				continue;
			}
		}
		return { raw: trimmed };
	}
}

function sanitizeSlug(raw, fallbackUrl) {
	let source = raw;
	if (!source && fallbackUrl) {
		try {
			source = new URL(fallbackUrl).hostname.replace(/^www\./, '');
		} catch {
			source = 'reference';
		}
	}
	const slug = String(source || 'reference')
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '');
	return slug || 'reference';
}

function isSafeIdentifier(value) {
	return (
		typeof value === 'string' &&
		value.length > 0 &&
		!value.includes('/') &&
		!value.includes('\\') &&
		!value.includes('..') &&
		!value.includes('\0')
	);
}

function renderStudioHtml() {
	return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Sora Labs · LAN Studio</title>
<style>
  :root {
    --bg: #0f0f11;
    --surface: #18181b;
    --surface-2: #222226;
    --border: #2e2e34;
    --ink: #f4f4f5;
    --muted: #a1a1aa;
    --accent: #3FCF95;
    --accent-ink: #071912;
    --good: #3FCF95;
    --bad: #f87171;
    --warn: #fbbf24;
  }
  @media (prefers-color-scheme: light) {
    :root {
      --bg: #f6f6f4;
      --surface: #ffffff;
      --surface-2: #f0f0ec;
      --border: #dfdfd8;
      --ink: #18181b;
      --muted: #52525b;
      --accent: #008E58;
      --accent-ink: #ffffff;
      --good: #008E58;
      --bad: #dc2626;
      --warn: #b45309;
    }
  }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    background: var(--bg);
    color: var(--ink);
    font-family: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", sans-serif;
    line-height: 1.45;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 14px 20px;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
    position: sticky;
    top: 0;
    z-index: 20;
  }
  .brand { display: flex; align-items: center; gap: 10px; font-weight: 700; font-size: 16px; }
  .pill {
    font-size: 12px;
    padding: 3px 9px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .pill.live { color: var(--good); border-color: rgba(34, 197, 94, 0.35); }
  .tabs, .controls { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  button, select, input {
    background: var(--surface-2);
    color: var(--ink);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 7px 12px;
    font: inherit;
    font-size: 13px;
  }
  button { cursor: pointer; transition: border-color 140ms ease, background 140ms ease; }
  button:hover { border-color: var(--accent); }
  button.active { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); font-weight: 600; }
  button.good { border-color: color-mix(in srgb, var(--good) 45%, transparent); color: var(--good); }
  button.bad { border-color: color-mix(in srgb, var(--bad) 45%, transparent); color: var(--bad); }
  main { max-width: 1240px; margin: 0 auto; padding: 18px 16px 40px; }
  .toolbar {
    display: flex; flex-wrap: wrap; gap: 10px; justify-content: space-between; align-items: center;
    margin-bottom: 16px; padding: 12px 14px; background: var(--surface);
    border: 1px solid var(--border); border-radius: 12px;
  }
  .pair-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 14px; }
  @media (max-width: 780px) { .pair-grid { grid-template-columns: 1fr; } }
  .card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    touch-action: pan-y;
    user-select: none;
  }
  .card-media {
    background: #07090d;
    aspect-ratio: 16 / 10;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
  .card-media img { width: 100%; height: 100%; object-fit: contain; display: block; }
  .card-body { padding: 12px 14px; display: flex; flex-direction: column; gap: 4px; }
  .card-title { font-weight: 600; font-size: 14px; }
  .card-meta { font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
  .single-wrap { max-width: 680px; margin: 0 auto; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; margin: 14px 0; }
  .chip {
    font-size: 12px; padding: 5px 10px; border-radius: 999px;
    background: var(--surface); border: 1px solid var(--border); color: var(--muted); cursor: pointer;
  }
  .chip.on { background: color-mix(in srgb, var(--accent) 16%, transparent); border-color: var(--accent); color: var(--ink); }
  .actions { display: flex; flex-wrap: wrap; gap: 10px; justify-content: center; margin-top: 12px; }
  .actions button { min-width: 120px; padding: 10px 14px; font-weight: 600; }
  .kbd { font-size: 11px; opacity: 0.7; margin-left: 6px; }
  .panel {
    background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 16px;
    margin-bottom: 14px;
  }
  table { width: 100%; border-collapse: collapse; font-size: 13px; font-variant-numeric: tabular-nums; }
  th, td { text-align: left; padding: 8px 10px; border-bottom: 1px solid var(--border); }
  th { color: var(--muted); font-weight: 600; }
  .hidden { display: none !important; }
  .toast {
    position: fixed; bottom: 18px; right: 18px; background: var(--surface-2);
    border: 1px solid var(--accent); padding: 10px 14px; border-radius: 10px; font-size: 13px;
  }
</style>
</head>
<body>
<header>
  <div class="brand">
    <span>Sora Labs</span>
    <span id="sseStatus" class="pill">Connecting…</span>
  </div>
  <div class="tabs">
    <button id="tabSwipe" class="active" type="button">Vote</button>
    <button id="tabLeaderboard" type="button">Rankings</button>
    <button id="tabGenerations" type="button">Generations</button>
  </div>
  <div class="controls">
    <input id="expertInput" type="text" placeholder="Expert ID (e.g. mario)" aria-label="Expert ID" />
    <input id="pinInput" type="password" placeholder="LAN PIN" class="hidden" aria-label="LAN PIN" />
    <button id="pinSaveBtn" type="button" class="hidden">Unlock</button>
  </div>
</header>

<main>
  <section id="viewSwipe">
    <div class="toolbar">
      <div class="controls">
        <button id="modePairwise" class="active" type="button">Compare A vs B</button>
        <button id="modeSingle" type="button">Review Library</button>
        <select id="subjectSelect" aria-label="Subject Filter">
          <option value="all">All Subjects</option>
          <option value="sora_gen">Sora Generations</option>
          <option value="reference">References</option>
        </select>
        <button id="reloadDeckBtn" type="button">Reload Deck</button>
      </div>
      <div class="pill" id="deckCounter">0 remaining</div>
    </div>

    <div id="deckStage"></div>

    <div class="chips" id="tagChips"></div>

    <div class="actions" id="voteActions"></div>
  </section>

  <section id="viewLeaderboard" class="hidden">
    <div class="panel">
      <h3>Live Leaderboard</h3>
      <div id="leaderboardBody">Loading…</div>
    </div>
  </section>

  <section id="viewGenerations" class="hidden">
    <div class="panel">
      <h3>Generations &amp; Diagnostics</h3>
      <div id="generationsBody">Loading…</div>
    </div>
  </section>
</main>

<div id="toast" class="toast hidden"></div>

<script>
(() => {
  const TAGS = [
    'type-hierarchy', 'spacing-rhythm', 'contrast', 'color-harmony',
    'domain-fit', 'slop-generic', 'mobile-reflow', 'sharp-craft'
  ];
  const state = {
    view: 'swipe',
    mode: 'pairwise',
    subject: 'all',
    expert: localStorage.getItem('sora_expert_id') || 'expert-lan',
    pin: sessionStorage.getItem('sora_pin') || '',
    authRequired: false,
    deck: [],
    selectedTags: new Set(),
    blobCache: new Map(),
  };

  const $ = (id) => document.getElementById(id);
  $('expertInput').value = state.expert;

  function showToast(msg) {
    const el = $('toast');
    el.textContent = msg;
    el.classList.remove('hidden');
    clearTimeout(el._t);
    el._t = setTimeout(() => el.classList.add('hidden'), 2200);
  }

  function authHeaders(extra = {}) {
    const headers = { ...extra };
    if (state.pin) headers['x-sora-pin'] = state.pin;
    return headers;
  }

  async function apiFetch(url, opts = {}) {
    const res = await fetch(url, { ...opts, headers: authHeaders(opts.headers || {}) });
    if (res.status === 401) {
      $('pinInput').classList.remove('hidden');
      $('pinSaveBtn').classList.remove('hidden');
      throw new Error('PIN required');
    }
    return res;
  }

  async function resolveImageSrc(mediaUrl) {
    if (!mediaUrl) return '';
    if (!state.authRequired && !state.pin) return mediaUrl;
    if (state.blobCache.has(mediaUrl)) return state.blobCache.get(mediaUrl);
    const res = await apiFetch(mediaUrl);
    if (!res.ok) return '';
    const objUrl = URL.createObjectURL(await res.blob());
    state.blobCache.set(mediaUrl, objUrl);
    return objUrl;
  }

  function renderChips() {
    const wrap = $('tagChips');
    wrap.innerHTML = '';
    for (const tag of TAGS) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'chip' + (state.selectedTags.has(tag) ? ' on' : '');
      btn.textContent = tag;
      btn.onclick = () => {
        if (state.selectedTags.has(tag)) state.selectedTags.delete(tag);
        else state.selectedTags.add(tag);
        renderChips();
      };
      wrap.appendChild(btn);
    }
  }

  function cardEl(item, sideLabel) {
    const div = document.createElement('div');
    div.className = 'card';
    const media = document.createElement('div');
    media.className = 'card-media';
    const img = document.createElement('img');
    img.alt = item.title || item.label || 'Preview';
    resolveImageSrc(item.image_url).then((src) => { if (src) img.src = src; });
    media.appendChild(img);
    const body = document.createElement('div');
    body.className = 'card-body';
    const title = document.createElement('div');
    title.className = 'card-title';
    title.textContent = (sideLabel ? sideLabel + ' · ' : '') + (item.title || item.label || item.id);
    const meta = document.createElement('div');
    meta.className = 'card-meta';
    meta.textContent = [
      item.generation,
      item.subtitle,
      typeof item.diagnostics_count === 'number' ? 'diag: ' + item.diagnostics_count : '',
      typeof item.score === 'number' ? 'score: ' + item.score : ''
    ].filter(Boolean).join(' · ');
    body.append(title, meta);
    div.append(media, body);
    return div;
  }

  function renderStage() {
    const stage = $('deckStage');
    const actions = $('voteActions');
    $('deckCounter').textContent = state.deck.length + ' remaining';
    stage.innerHTML = '';
    actions.innerHTML = '';

    if (state.deck.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'panel';
      empty.textContent = 'Deck complete or no matching items found. Reload or switch subject/mode.';
      stage.appendChild(empty);
      return;
    }

    const current = state.deck[0];
    if (state.mode === 'pairwise') {
      const grid = document.createElement('div');
      grid.className = 'pair-grid';
      grid.append(cardEl(current.left, 'A'), cardEl(current.right, 'B'));
      stage.appendChild(grid);

      const btns = [
        { label: 'Pick A', key: 'ArrowLeft', cls: 'good', winner: 'left' },
        { label: 'Tie', key: 'ArrowUp', cls: '', winner: 'tie' },
        { label: 'Skip Both', key: 'ArrowDown', cls: 'bad', winner: 'reject_both' },
        { label: 'Pick B', key: 'ArrowRight', cls: 'good', winner: 'right' }
      ];
      for (const b of btns) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = b.cls;
        btn.innerHTML = b.label + '<span class="kbd">' + b.key.replace('Arrow', '') + '</span>';
        btn.onclick = () => submitVote(b.winner);
        actions.appendChild(btn);
      }
    } else {
      const wrap = document.createElement('div');
      wrap.className = 'single-wrap';
      const card = cardEl(current);
      let startX = 0;
      card.addEventListener('pointerdown', (e) => { startX = e.clientX; });
      card.addEventListener('pointerup', (e) => {
        const dx = e.clientX - startX;
        if (dx > 70) submitVote('approve');
        else if (dx < -70) submitVote('reject');
      });
      wrap.appendChild(card);
      stage.appendChild(wrap);

      const btns = [
        { label: 'Pass', key: 'ArrowLeft', cls: 'bad', winner: 'reject' },
        { label: 'Skip', key: 'ArrowDown', cls: '', winner: 'skip' },
        { label: 'Keep', key: 'ArrowRight', cls: 'good', winner: 'approve' }
      ];
      for (const b of btns) {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = b.cls;
        btn.innerHTML = b.label + '<span class="kbd">' + b.key.replace('Arrow', '') + '</span>';
        btn.onclick = () => submitVote(b.winner);
        actions.appendChild(btn);
      }
    }
  }

  async function submitVote(winner) {
    if (state.deck.length === 0) return;
    const item = state.deck[0];
    if (winner === 'skip') {
      state.deck.shift();
      renderStage();
      return;
    }
    const tags = [...state.selectedTags];
    const payload = state.mode === 'pairwise'
      ? {
          expert_id: state.expert || 'expert-lan',
          mode: 'pairwise',
          subject_type: item.subject_type,
          pair_id: item.pair_id,
          scenario_id: item.scenario_id,
          left_id: item.left.id,
          right_id: item.right.id,
          winner,
          winner_id: winner === 'left' ? item.left.id : winner === 'right' ? item.right.id : null,
          loser_id: winner === 'left' ? item.right.id : winner === 'right' ? item.left.id : null,
          tags,
        }
      : {
          expert_id: state.expert || 'expert-lan',
          mode: 'single',
          subject_type: item.subject_type,
          scenario_id: item.scenario_id,
          target_id: item.id,
          winner,
          winner_id: winner === 'approve' ? item.id : null,
          tags,
        };

    try {
      const res = await apiFetch('/api/votes', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(payload),
      });
      if (!res.ok) throw new Error('Vote rejected');
      state.deck.shift();
      state.selectedTags.clear();
      renderChips();
      renderStage();
      showToast('Vote recorded: ' + winner);
    } catch (err) {
      showToast(err.message);
    }
  }

  async function loadDeck() {
    try {
      const q = new URLSearchParams({
        mode: state.mode,
        subject: state.subject,
        expert: state.expert,
      });
      const res = await apiFetch('/api/deck?' + q.toString());
      const data = await res.json();
      state.deck = state.mode === 'pairwise' ? (data.pairs || []) : (data.cards || []);
      renderStage();
    } catch (err) {
      $('deckStage').innerHTML = '<div class="panel">' + err.message + '</div>';
    }
  }

  async function loadLeaderboard() {
    try {
      const res = await apiFetch('/api/leaderboard');
      const data = await res.json();
      const rows = (data.rankings || [])
        .map((r) => '<tr><td>' + (r.id || r.target || '-') + '</td><td>' + (r.wins ?? r.score ?? 0) + '</td></tr>')
        .join('');
      const experts = (data.experts || [])
        .map((e) => (e.expert_id || e.id) + ': ' + (e.count ?? e.votes ?? 0))
        .join(' · ');
      $('leaderboardBody').innerHTML =
        '<p class="card-meta">Total votes: ' + (data.total_votes ?? 0) + (experts ? ' · Experts: ' + experts : '') + '</p>' +
        '<table><thead><tr><th>Candidate</th><th>Wins / Score</th></tr></thead><tbody>' +
        (rows || '<tr><td colspan="2">No votes recorded yet</td></tr>') +
        '</tbody></table>';
    } catch (err) {
      $('leaderboardBody').textContent = err.message;
    }
  }

  async function loadGenerations() {
    try {
      const res = await apiFetch('/api/generations');
      const data = await res.json();
      const html = (data.generations || []).map((g) =>
        '<div class="panel"><strong>' + g.id + '</strong> · Scenarios: ' + g.scenario_count +
        ' · Pass-1 diags: ' + g.total_pass1_diagnostics + ' · Final diags: ' + g.total_final_diagnostics + '</div>'
      ).join('');
      $('generationsBody').innerHTML = html || '<p class="card-meta">No generations found.</p>';
    } catch (err) {
      $('generationsBody').textContent = err.message;
    }
  }

  function setView(view) {
    state.view = view;
    $('viewSwipe').classList.toggle('hidden', view !== 'swipe');
    $('viewLeaderboard').classList.toggle('hidden', view !== 'leaderboard');
    $('viewGenerations').classList.toggle('hidden', view !== 'generations');
    $('tabSwipe').classList.toggle('active', view === 'swipe');
    $('tabLeaderboard').classList.toggle('active', view === 'leaderboard');
    $('tabGenerations').classList.toggle('active', view === 'generations');
    if (view === 'leaderboard') loadLeaderboard();
    if (view === 'generations') loadGenerations();
  }

  function connectEvents() {
    if (state.authRequired) {
      $('sseStatus').textContent = state.pin ? 'Authenticated' : 'PIN Locked';
      return;
    }
    const es = new EventSource('/api/events');
    es.addEventListener('connected', () => {
      $('sseStatus').textContent = 'Live SSE';
      $('sseStatus').classList.add('live');
    });
    es.addEventListener('vote_recorded', () => {
      if (state.view === 'leaderboard') loadLeaderboard();
    });
    es.onerror = () => {
      $('sseStatus').textContent = 'Reconnecting…';
      $('sseStatus').classList.remove('live');
    };
  }

  window.addEventListener('keydown', (e) => {
    if (state.view !== 'swipe') return;
    if (document.activeElement && ['INPUT', 'TEXTAREA', 'SELECT'].includes(document.activeElement.tagName)) return;
    if (e.key === 'ArrowLeft') { e.preventDefault(); submitVote(state.mode === 'pairwise' ? 'left' : 'reject'); }
    else if (e.key === 'ArrowRight') { e.preventDefault(); submitVote(state.mode === 'pairwise' ? 'right' : 'approve'); }
    else if (e.key === 'ArrowUp' && state.mode === 'pairwise') { e.preventDefault(); submitVote('tie'); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); submitVote(state.mode === 'pairwise' ? 'reject_both' : 'skip'); }
  });

  $('tabSwipe').onclick = () => setView('swipe');
  $('tabLeaderboard').onclick = () => setView('leaderboard');
  $('tabGenerations').onclick = () => setView('generations');
  $('modePairwise').onclick = () => {
    state.mode = 'pairwise';
    $('modePairwise').classList.add('active');
    $('modeSingle').classList.remove('active');
    loadDeck();
  };
  $('modeSingle').onclick = () => {
    state.mode = 'single';
    $('modeSingle').classList.add('active');
    $('modePairwise').classList.remove('active');
    loadDeck();
  };
  $('subjectSelect').onchange = (e) => { state.subject = e.target.value; loadDeck(); };
  $('reloadDeckBtn').onclick = loadDeck;
  $('expertInput').onchange = (e) => {
    state.expert = e.target.value.trim() || 'expert-lan';
    localStorage.setItem('sora_expert_id', state.expert);
    loadDeck();
  };
  $('pinSaveBtn').onclick = () => {
    state.pin = $('pinInput').value.trim();
    sessionStorage.setItem('sora_pin', state.pin);
    loadDeck();
    connectEvents();
  };

  (async () => {
    renderChips();
    const health = await fetch('/api/health').then((r) => r.json()).catch(() => ({}));
    state.authRequired = Boolean(health.auth_required);
    if (state.authRequired && !state.pin) {
      $('pinInput').classList.remove('hidden');
      $('pinSaveBtn').classList.remove('hidden');
    }
    connectEvents();
    loadDeck();
  })();
})();
</script>
</body>
</html>`;
}

/**
 * Creates the Sora Labs HTTP daemon instance with injectable storage roots and vote module.
 */
export function createSoraLabsServer(options = {}) {
	const repoRoot = path.resolve(options.repoRoot || DEFAULT_REPO_ROOT);
	const votesDir = path.resolve(options.votesDir || path.join(repoRoot, '.sora-lab/votes'));
	const referencesDir = path.resolve(options.referencesDir || path.join(repoRoot, '.sora-lab/references'));
	const runsDir = path.resolve(options.runsDir || path.join(repoRoot, '.sora-lab/runs'));
	const verificationsDir = path.resolve(
		options.verificationsDir || path.join(repoRoot, '.sora-lab/verifications'),
	);
	const tournamentsDir = path.resolve(
		options.tournamentsDir || path.join(repoRoot, '.sora-lab/tournaments'),
	);
	const captureDirs = Array.isArray(options.captureDirs)
		? options.captureDirs.map((d) => path.resolve(d))
		: [];
	const pin = options.pin ? String(options.pin) : null;
	const defaultPort = options.port ?? 4310;
	const defaultHost = options.host || '127.0.0.1';
	const runScript = options.runScript || defaultRunScript;
	const heartbeatMs = options.heartbeatMs ?? 25_000;

	let cachedVotesMod = options.votesModule || null;
	let cachedTournamentMod = options.tournamentModule || null;
	const sseClients = new Set();
	let heartbeatTimer = null;

	async function getVotesModule() {
		if (cachedVotesMod) return cachedVotesMod;
		cachedVotesMod = await import('./expert-votes.mjs');
		return cachedVotesMod;
	}

	async function getTournamentModule() {
		if (cachedTournamentMod) return cachedTournamentMod;
		cachedTournamentMod = await import('./tournament.mjs');
		return cachedTournamentMod;
	}

	function broadcastEvent(eventName, data) {
		const payload = `event: ${eventName}\ndata: ${JSON.stringify(data)}\n\n`;
		for (const client of sseClients) {
			try {
				client.write(payload);
			} catch {
				sseClients.delete(client);
			}
		}
	}

	function startHeartbeat() {
		if (heartbeatTimer || heartbeatMs <= 0) return;
		heartbeatTimer = setInterval(() => {
			for (const client of sseClients) {
				try {
					client.write(': heartbeat\n\n');
				} catch {
					sseClients.delete(client);
				}
			}
		}, heartbeatMs);
		heartbeatTimer.unref();
	}

	function handleEvents(req, res) {
		res.writeHead(200, {
			'content-type': 'text/event-stream; charset=utf-8',
			'cache-control': 'no-cache, no-transform',
			connection: 'keep-alive',
		});
		sseClients.add(res);
		startHeartbeat();
		res.write(`event: connected\ndata: ${JSON.stringify({ ok: true, ts: new Date().toISOString() })}\n\n`);
		req.on('close', () => sseClients.delete(res));
	}

	function handleMedia(res, pathname) {
		const rest = pathname.slice('/api/media/'.length);
		const slashIdx = rest.indexOf('/');
		if (slashIdx <= 0) {
			sendJson(res, 403, { ok: false, error: 'Forbidden media path' });
			return;
		}
		let scope;
		let relPath;
		try {
			scope = decodeURIComponent(rest.slice(0, slashIdx));
			relPath = decodeURIComponent(rest.slice(slashIdx + 1));
		} catch {
			sendJson(res, 400, { ok: false, error: 'Malformed media URL encoding' });
			return;
		}
		const resolved = resolveMediaTarget(scope, relPath, { runsDir, referencesDir, captureDirs });
		if (resolved.status !== 200) {
			sendJson(res, resolved.status, { ok: false, error: resolved.error });
			return;
		}
		if (!fs.existsSync(resolved.filePath) || !fs.statSync(resolved.filePath).isFile()) {
			sendJson(res, 404, { ok: false, error: 'Media file not found' });
			return;
		}
		const ext = path.extname(resolved.filePath).toLowerCase();
		res.writeHead(200, {
			'content-type': MIME_TYPES[ext] || 'application/octet-stream',
			'cache-control': 'no-cache',
		});
		fs.createReadStream(resolved.filePath).pipe(res);
	}

	async function handleDeck(res, req, urlObj) {
		const rawMode = (urlObj.searchParams.get('mode') || 'pairwise').toLowerCase();
		const rawPool = (urlObj.searchParams.get('pool') || '').toLowerCase();
		const headerExpert = req.headers['x-expert-id'];
		const expert = urlObj.searchParams.get('expert') || (typeof headerExpert === 'string' ? headerExpert.trim() : '');

		let existingVotes = [];
		if (expert) {
			try {
				const votesMod = await getVotesModule();
				existingVotes = await votesMod.loadAllVotes(votesDir);
			} catch {
				existingVotes = [];
			}
		}
		const voted = extractVotedKeys(existingVotes, expert);

		if (rawMode === 'golden10' || rawPool === 'golden10') {
			const resetParam = (urlObj.searchParams.get('reset') || '').toLowerCase();
			const reset = resetParam === '1' || resetParam === 'true' || resetParam === 'yes';
			const latest = readJsonSafe(path.join(tournamentsDir, 'latest.json'));
			const deck = buildGolden10Deck(latest, referencesDir, voted, reset);
			sendJson(res, 200, deck.has_tournament ? { ...deck, expert: expert || null } : deck);
			return;
		}

		const mode = rawMode === 'single' || rawMode === 'triage' ? 'single' : 'pairwise';
		const subjectParam = urlObj.searchParams.get('subject') || 'all';
		const subject = ['all', 'sora_gen', 'reference'].includes(subjectParam) ? subjectParam : 'all';
		const verticalFilter = (urlObj.searchParams.get('vertical') || '').trim().toLowerCase();

		const corpusMap = loadCorpusMap(repoRoot);
		const { soraItems } = scanGenerationsAndItems(runsDir, captureDirs, corpusMap);
		let refItems = scanReferences(referencesDir);
		if (verticalFilter) {
			refItems = refItems.filter((r) => {
				const v = String(r.vertical || '').toLowerCase();
				return v === verticalFilter || v.includes(verticalFilter);
			});
		}

		if (mode === 'single') {
			const cards = buildSingleDeck(soraItems, refItems, subject, voted);
			sendJson(res, 200, { mode, subject, expert: expert || null, total: cards.length, remaining: cards.length, cards });
			return;
		}

		const pairs = buildPairwiseDeck(soraItems, refItems, subject, voted);
		sendJson(res, 200, { mode, subject, expert: expert || null, total: pairs.length, remaining: pairs.length, pairs });
	}

	async function handleTournamentGet(res) {
		const latest = readJsonSafe(path.join(tournamentsDir, 'latest.json'));
		if (!latest || typeof latest !== 'object') {
			sendJson(res, 200, {
				has_tournament: false,
				golden_winners: [],
				champion: null,
				stages: [],
			});
			return;
		}

		let rankings = [];
		try {
			const votesMod = await getVotesModule();
			const votes = await votesMod.loadAllVotes(votesDir);
			const lb = await votesMod.computeLeaderboard(votes, {});
			rankings = Array.isArray(lb) ? lb : lb?.rankings ?? [];
		} catch {
			rankings = [];
		}

		const refItems = scanReferences(referencesDir);
		const { refBySlug, lbById } = buildLookupMaps(refItems, rankings);
		const goldenWinners = Array.isArray(latest.golden_winners)
			? latest.golden_winners
					.map((entry) => enrichTournamentEntry(entry, refBySlug, lbById, referencesDir))
					.filter(Boolean)
			: [];
		const champion = latest.champion
			? enrichTournamentEntry(latest.champion, refBySlug, lbById, referencesDir)
			: null;

		sendJson(res, 200, {
			has_tournament: true,
			...latest,
			golden_winners: goldenWinners,
			champion,
			stages: Array.isArray(latest.stages) ? latest.stages : [],
		});
	}

	async function handleTournamentRun(req, res) {
		const body = await readJsonBody(req);
		if (body.judge !== undefined && body.judge !== null && body.judge !== '' && body.judge !== 'forensic') {
			sendJson(res, 400, { ok: false, error: `Unsupported judge "${body.judge}". Only "forensic" is allowed via HTTP.` });
			return;
		}

		const tournamentMod = await getTournamentModule();
		const runOpts = {
			referencesDir,
			votesDir,
			outDir: tournamentsDir,
			judge: 'forensic',
		};
		if (body.pod_size !== undefined && body.pod_size !== null) runOpts.podSize = Number(body.pod_size);
		if (body.finalists !== undefined && body.finalists !== null) runOpts.finalists = Number(body.finalists);
		if (body.seed !== undefined && body.seed !== null) runOpts.seed = body.seed;

		const result = await tournamentMod.runTournament(runOpts);
		broadcastEvent('tournament_completed', {
			tournament_id: result?.tournament_id ?? null,
			champion: result?.champion ?? null,
			golden_count: Array.isArray(result?.golden_winners) ? result.golden_winners.length : 0,
		});
		sendJson(res, 200, { ok: true, has_tournament: true, ...(result || {}) });
	}

	async function handleVotesPost(req, res) {
		const body = await readJsonBody(req);
		const normalized = normalizeVotePayload(req, body);
		const votesMod = await getVotesModule();
		let event;
		try {
			event = await votesMod.recordVote(votesDir, normalized);
		} catch (err) {
			sendJson(res, 400, { ok: false, error: err instanceof Error ? err.message : String(err) });
			return;
		}
		const allVotes = await votesMod.loadAllVotes(votesDir);
		const leaderboard = await votesMod.computeLeaderboard(allVotes, {});
		const recordedId = event.event_id ?? event.vote_id ?? null;
		broadcastEvent('vote_recorded', { event, recorded_id: recordedId, total_votes: allVotes.length });
		sendJson(res, 201, { ok: true, recorded_id: recordedId, total_votes: allVotes.length, event, leaderboard });
	}

	async function handleLeaderboard(res) {
		const votesMod = await getVotesModule();
		const votes = await votesMod.loadAllVotes(votesDir);
		const lb = await votesMod.computeLeaderboard(votes, {});
		const rawCoach = await votesMod.buildRejectionCoachDigest(votes);
		const llmResults = loadLlmJudgeResults(runsDir);
		const rawDisagreements = await votesMod.buildDisagreementSpotlight(votes, llmResults);

		const corpusMap = loadCorpusMap(repoRoot);
		const { soraItems } = scanGenerationsAndItems(runsDir, captureDirs, corpusMap);
		const refItems = scanReferences(referencesDir);
		const itemById = new Map();
		for (const item of [...refItems, ...soraItems]) {
			if (item?.id) itemById.set(item.id, item);
		}

		const rawRankings = Array.isArray(lb) ? lb : lb?.rankings ?? [];
		const rankings = rawRankings.map((row) => {
			const meta = itemById.get(row.id);
			return {
				...row,
				name: row.name || meta?.name || meta?.title || prettifySlug(row.id),
				vertical: row.vertical || meta?.vertical || 'general',
			};
		});

		let coachDigest = rawCoach;
		if (Array.isArray(rawCoach)) {
			const totalRejectTags = rawCoach.reduce((sum, item) => sum + (Number(item?.count) || 0), 0);
			coachDigest = rawCoach.map((item) => ({
				...item,
				share: totalRejectTags > 0 ? Number(((Number(item?.count) || 0) / totalRejectTags).toFixed(4)) : 0,
				recommendation: item.hint,
			}));
		}

		let disagreements = rawDisagreements;
		if (Array.isArray(rawDisagreements)) {
			disagreements = rawDisagreements.map((d, idx) => ({
				...d,
				id: d.id || `${d.scenario_id || 'item'}-${idx + 1}`,
				item_a: d.expert_winner,
				item_b: d.llm_winner,
				expert_split: d.expert_votes?.counts
					? Object.entries(d.expert_votes.counts)
							.map(([k, v]) => `${prettifySlug(k)}: ${v}`)
							.join(' vs ')
					: `${d.expert_votes?.winner_votes ?? 0}/${d.expert_votes?.total ?? 0}`,
				top_reasons: Array.isArray(d.reason_tags) ? d.reason_tags : [],
			}));
		}

		const aiJudgeVotes = votes.filter((v) => v?.expert_role === 'ai_judge').length;
		const humanExpertVotes = votes.length - aiJudgeVotes;

		sendJson(res, 200, {
			total_votes: votes.length,
			human_expert_votes: humanExpertVotes,
			ai_judge_votes: aiJudgeVotes,
			experts: lb?.experts ?? deriveExpertsFallback(votes),
			rankings,
			coach_digest: coachDigest,
			disagreements,
		});
	}

	function handleReferencesList(res, urlObj) {
		const q = (urlObj.searchParams.get('q') || '').trim().toLowerCase();
		const tier = (urlObj.searchParams.get('tier') || '').trim().toLowerCase();
		const vertical = (urlObj.searchParams.get('vertical') || '').trim().toLowerCase();

		const allRefs = scanReferences(referencesDir);
		const verticals = [...new Set(allRefs.map((r) => String(r.vertical || '').trim()).filter(Boolean))].sort((a, b) =>
			a.localeCompare(b),
		);
		const tiers = [...new Set(allRefs.map((r) => String(r.tier || '').trim()).filter(Boolean))].sort((a, b) =>
			a.localeCompare(b),
		);

		let refs = allRefs;
		if (q) {
			refs = refs.filter((r) => {
				const haystack = [r.slug, r.name, r.title, r.vertical, r.tagline, r.url, r.best_for, ...(r.tags || [])]
					.filter(Boolean)
					.join(' ')
					.toLowerCase();
				return haystack.includes(q);
			});
		}
		if (tier) {
			refs = refs.filter((r) => String(r.tier || '').toLowerCase() === tier);
		}
		if (vertical) {
			refs = refs.filter((r) => String(r.vertical || '').toLowerCase().includes(vertical));
		}
		sendJson(res, 200, { total: refs.length, verticals, tiers, references: refs });
	}

	function handleReferenceDetail(res, pathname) {
		let slug;
		try {
			slug = decodeURIComponent(pathname.slice('/api/references/'.length));
		} catch {
			sendJson(res, 400, { ok: false, error: 'Malformed slug' });
			return;
		}
		if (!isSafeIdentifier(slug)) {
			sendJson(res, 403, { ok: false, error: 'Invalid reference slug' });
			return;
		}
		const refDir = path.resolve(referencesDir, slug);
		if (!isContainedPath(referencesDir, refDir)) {
			sendJson(res, 403, { ok: false, error: 'Invalid reference path' });
			return;
		}
		const meta = scanReferences(referencesDir).find((r) => r.slug === slug) || null;
		if (!meta && !fs.existsSync(refDir)) {
			sendJson(res, 404, { ok: false, error: `Reference "${slug}" not found` });
			return;
		}
		const brandSystem = readJsonSafe(path.join(refDir, 'brand-system.json'));
		const rawDom = readJsonSafe(path.join(refDir, 'raw-dom.json'));
		const tasteCard = readTextSafe(path.join(refDir, 'taste-card.md'));
		const images = listImagesRecursive(refDir, 2).map((abs) => {
			const rel = path.relative(referencesDir, abs).split(path.sep).join('/');
			return `/api/media/references/${rel}`;
		});
		const heroUrl = findReferenceHeroUrl(referencesDir, slug) || images[0] || null;
		const enrichedMeta = {
			...(meta || {}),
			source_url: meta?.source_url || meta?.url || rawDom?.meta?.url || rawDom?.meta?.finalUrl || '',
		};
		const normalizedBrandSystem = normalizeBrandSystem(slug, enrichedMeta, brandSystem, heroUrl);
		sendJson(res, 200, {
			slug,
			metadata: meta,
			brand_system: brandSystem,
			normalized_brand_system: normalizedBrandSystem,
			taste_card: tasteCard,
			images,
		});
	}

	function buildRefsBySlugMap() {
		const map = new Map();
		for (const ref of scanReferences(referencesDir)) {
			if (ref?.slug) map.set(ref.slug, ref);
		}
		return map;
	}

	function handleVerificationsList(res) {
		const refsBySlug = buildRefsBySlugMap();
		const list = [];
		if (fs.existsSync(verificationsDir)) {
			const files = fs
				.readdirSync(verificationsDir, { withFileTypes: true })
				.filter((f) => f.isFile() && f.name.endsWith('.json'));
			for (const file of files) {
				const data = readJsonSafe(path.join(verificationsDir, file.name));
				if (!data) continue;
				const id = data.id || path.basename(file.name, '.json');
				list.push(normalizeVerification(data, id, file.name, refsBySlug));
			}
		}
		list.sort((a, b) => String(b.created_at || '').localeCompare(String(a.created_at || '')));
		sendJson(res, 200, { total: list.length, verifications: list });
	}

	function handleVerificationDetail(res, pathname) {
		let id;
		try {
			id = decodeURIComponent(pathname.slice('/api/verifications/'.length));
		} catch {
			sendJson(res, 400, { ok: false, error: 'Malformed verification id' });
			return;
		}
		if (!isSafeIdentifier(id)) {
			sendJson(res, 403, { ok: false, error: 'Invalid verification id' });
			return;
		}
		const filename = id.endsWith('.json') ? id : `${id}.json`;
		const target = path.resolve(verificationsDir, filename);
		if (!isContainedPath(verificationsDir, target)) {
			sendJson(res, 403, { ok: false, error: 'Invalid verification path' });
			return;
		}
		const data = readJsonSafe(target);
		if (!data) {
			sendJson(res, 404, { ok: false, error: `Verification "${id}" not found` });
			return;
		}
		const refsBySlug = buildRefsBySlugMap();
		const cleanId = data.id || id.replace(/\.json$/, '');
		sendJson(res, 200, normalizeVerification(data, cleanId, filename, refsBySlug));
	}

	async function handleExtract(req, res) {
		const body = await readJsonBody(req);
		const check = validateExternalUrl(body.url, { allowLoopback: false });
		if (!check.ok) {
			sendJson(res, 400, { ok: false, error: check.error });
			return;
		}
		const slug = sanitizeSlug(body.slug, check.url);
		fs.mkdirSync(referencesDir, { recursive: true });

		const crawlScript = path.join(repoRoot, 'scripts/taste_extract_crawl.mjs');
		const synthScript = path.join(repoRoot, 'scripts/taste_extract_synth.mjs');
		const crawlOut = await runScript(
			crawlScript,
			['--url', check.url, '--slug', slug, '--out', referencesDir],
			{ cwd: repoRoot },
		);
		const synthArgs = ['--slug', slug, '--out', referencesDir];
		if (body.tier) synthArgs.push('--tier', String(body.tier));
		if (body.vertical) synthArgs.push('--vertical', String(body.vertical));
		const synthOut = await runScript(synthScript, synthArgs, { cwd: repoRoot });

		const result = parseScriptJsonOutput(synthOut.stdout) ?? parseScriptJsonOutput(crawlOut.stdout);
		broadcastEvent('extract_complete', { slug, url: check.url, result });
		sendJson(res, 200, { ok: true, slug, url: check.url, result });
	}

	async function handleVerify(req, res) {
		const body = await readJsonBody(req);
		const targetInput = body.url || body.candidate_path;
		if (typeof targetInput === 'string' && /\.pen$/i.test(targetInput.trim()) && !/^https?:\/\//i.test(targetInput.trim())) {
			sendJson(res, 400, { ok: false, error: 'Enter a valid http(s) URL to verify against a reference; local .pen paths are not supported by the daemon.' });
			return;
		}
		const check = validateExternalUrl(targetInput, { allowLoopback: true });
		if (!check.ok) {
			sendJson(res, 400, { ok: false, error: check.error });
			return;
		}
		const refSlug = body.reference_slug || body.reference || null;
		if (refSlug && !isSafeIdentifier(String(refSlug))) {
			sendJson(res, 400, { ok: false, error: 'Invalid reference_slug' });
			return;
		}
		const verificationId = body.id ? String(body.id) : `ver-${Date.now()}`;
		if (!isSafeIdentifier(verificationId)) {
			sendJson(res, 400, { ok: false, error: 'Invalid verification id' });
			return;
		}
		const verifyMode = body.mode === 'inspired_layout' || body.mode === 'clone' ? body.mode : null;

		fs.mkdirSync(verificationsDir, { recursive: true });
		const verifyScript = path.join(repoRoot, 'scripts/taste_verify.mjs');
		const args = ['--url', check.url, '--references-dir', referencesDir, '--out-dir', verificationsDir, '--id', verificationId];
		if (refSlug) args.push('--reference', String(refSlug));
		if (verifyMode) args.push('--mode', verifyMode);

		const out = await runScript(verifyScript, args, { cwd: repoRoot });
		const writtenPath = path.join(verificationsDir, `${verificationId}.json`);
		const writtenData = readJsonSafe(writtenPath);
		const result = writtenData || parseScriptJsonOutput(out.stdout);
		const refsBySlug = buildRefsBySlugMap();
		const normalized =
			result && typeof result === 'object'
				? normalizeVerification(
						{ ...result, ...(refSlug && !result.reference_slug ? { reference_slug: String(refSlug) } : {}), ...(verifyMode && !result.mode ? { mode: verifyMode } : {}) },
						verificationId,
						writtenData ? `${verificationId}.json` : null,
						refsBySlug,
					)
				: null;

		broadcastEvent('verify_complete', { id: verificationId, url: check.url, reference_slug: refSlug, result });
		sendJson(res, 200, {
			...(normalized || {}),
			ok: true,
			id: verificationId,
			url: check.url,
			reference_slug: normalized?.reference_slug ?? refSlug,
			result,
		});
	}

	async function handleApi(req, res, urlObj) {
		const pathname = urlObj.pathname;

		if (req.method === 'GET' && pathname === '/api/health') {
			const corpusMap = loadCorpusMap(repoRoot);
			const { generations } = scanGenerationsAndItems(runsDir, captureDirs, corpusMap);
			const references = scanReferences(referencesDir);
			let voteCount = 0;
			try {
				const votesMod = await getVotesModule();
				const votes = await votesMod.loadAllVotes(votesDir);
				voteCount = Array.isArray(votes) ? votes.length : 0;
			} catch {
				voteCount = 0;
			}
			sendJson(res, 200, {
				ok: true,
				status: 'ok',
				service: 'sora-lab-daemon',
				version: SERVER_VERSION,
				auth_required: Boolean(pin),
				requires_pin: Boolean(pin),
				reference_count: references.length,
				vote_count: voteCount,
				corpus_count: corpusMap.size,
				generations: generations.map((g) => g.id),
				uptime_seconds: Number(process.uptime().toFixed(2)),
				repoRoot,
				votesDir,
				referencesDir,
				runsDir,
				verificationsDir,
				tournamentsDir,
			});
			return;
		}

		if (!isRequestAuthorized(req, pin)) {
			sendJson(res, 401, { ok: false, error: 'Unauthorized: valid Bearer token or x-sora-pin header required' });
			return;
		}

		if (req.method === 'GET' && pathname === '/api/events') return handleEvents(req, res);
		if (req.method === 'GET' && pathname.startsWith('/api/media/')) return handleMedia(res, pathname);
		if (req.method === 'GET' && pathname === '/api/deck') return handleDeck(res, req, urlObj);
		if (req.method === 'GET' && pathname === '/api/tournament') return handleTournamentGet(res);
		if (req.method === 'POST' && pathname === '/api/tournament/run') return handleTournamentRun(req, res);
		if (req.method === 'POST' && (pathname === '/api/votes' || pathname === '/api/vote')) return handleVotesPost(req, res);
		if (req.method === 'GET' && pathname === '/api/leaderboard') return handleLeaderboard(res);
		if (req.method === 'GET' && pathname === '/api/references') return handleReferencesList(res, urlObj);
		if (req.method === 'GET' && pathname.startsWith('/api/references/')) return handleReferenceDetail(res, pathname);
		if (req.method === 'GET' && pathname === '/api/verifications') return handleVerificationsList(res);
		if (req.method === 'GET' && pathname.startsWith('/api/verifications/')) return handleVerificationDetail(res, pathname);
		if (req.method === 'GET' && pathname === '/api/generations') {
			const corpusMap = loadCorpusMap(repoRoot);
			const { generations, captureSummaries } = scanGenerationsAndItems(runsDir, captureDirs, corpusMap);
			let votes = [];
			try {
				const votesMod = await getVotesModule();
				const loaded = await votesMod.loadAllVotes(votesDir);
				votes = Array.isArray(loaded) ? loaded : [];
			} catch {
				votes = [];
			}
			const enriched = enrichGenerations(generations, votes);
			sendJson(res, 200, { ...enriched, capture_dirs: captureSummaries });
			return;
		}
		if (req.method === 'POST' && pathname === '/api/extract') return handleExtract(req, res);
		if (req.method === 'POST' && pathname === '/api/verify') return handleVerify(req, res);

		sendJson(res, 404, { ok: false, error: `Route not found: ${req.method} ${pathname}` });
	}

	const server = http.createServer(async (req, res) => {
		try {
			const rawPath = (req.url || '/').split('?')[0];
			if (rawPath.startsWith('/api/')) {
				let decodedRaw = rawPath;
				try {
					decodedRaw = decodeURIComponent(rawPath);
				} catch {
					sendJson(res, 400, { ok: false, error: 'Malformed URL encoding' });
					return;
				}
				if (
					rawPath.split('/').includes('..') ||
					decodedRaw.split('/').includes('..') ||
					decodedRaw.includes('\\') ||
					decodedRaw.includes('\0')
				) {
					if (!isRequestAuthorized(req, pin)) {
						sendJson(res, 401, { ok: false, error: 'Unauthorized: valid Bearer token or x-sora-pin header required' });
						return;
					}
					sendJson(res, 403, { ok: false, error: 'Path traversal blocked' });
					return;
				}
			}
			const urlObj = new URL(req.url || '/', `http://${req.headers.host || '127.0.0.1'}`);
			if (req.method === 'GET' && (urlObj.pathname === '/' || urlObj.pathname === '/index.html')) {
				sendText(res, 200, 'text/html; charset=utf-8', renderStudioHtml());
				return;
			}
			if (urlObj.pathname.startsWith('/api/')) {
				await handleApi(req, res, urlObj);
				return;
			}
			sendJson(res, 404, { ok: false, error: 'Not found' });
		} catch (err) {
			const status = err && typeof err.statusCode === 'number' ? err.statusCode : 500;
			if (!res.headersSent) {
				sendJson(res, status, { ok: false, error: err instanceof Error ? err.message : String(err) });
			}
		}
	});

	function listen(port = defaultPort, host = defaultHost) {
		return new Promise((resolve, reject) => {
			server.once('error', reject);
			server.listen(port, host, () => {
				server.removeListener('error', reject);
				const addr = server.address();
				const boundHost = addr && typeof addr === 'object' ? addr.address : host;
				const boundPort = addr && typeof addr === 'object' ? addr.port : port;
				const displayHost = boundHost === '0.0.0.0' || boundHost === '::' ? '127.0.0.1' : boundHost;
				resolve({ port: boundPort, host: boundHost, url: `http://${displayHost}:${boundPort}` });
			});
		});
	}

	function close() {
		if (heartbeatTimer) {
			clearInterval(heartbeatTimer);
			heartbeatTimer = null;
		}
		for (const client of sseClients) {
			try {
				client.end();
			} catch {
				// ignore closed socket
			}
		}
		sseClients.clear();
		return new Promise((resolve) => {
			if (!server.listening) {
				resolve();
				return;
			}
			server.close(() => resolve());
		});
	}

	function getState() {
		return {
			version: SERVER_VERSION,
			auth_required: Boolean(pin),
			repoRoot,
			votesDir,
			referencesDir,
			runsDir,
			verificationsDir,
			tournamentsDir,
			captureDirs,
			sseClientCount: sseClients.size,
			listening: server.listening,
		};
	}

	return { server, listen, close, broadcastEvent, getState };
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;
if (isMain) {
	const flags = parseServerArgs(process.argv.slice(2));
	const daemon = createSoraLabsServer({
		repoRoot: flags.repoRoot || DEFAULT_REPO_ROOT,
		port: flags.port,
		host: flags.host,
		pin: flags.pin,
		captureDirs: flags.captureDirs,
	});
	daemon.listen(flags.port, flags.host).then(({ port, host, url }) => {
		console.log(`Sora Labs daemon listening on http://${host}:${port} (${url})`);
		if (flags.pin) console.log('LAN PIN authentication enabled (Authorization: Bearer <pin> or x-sora-pin)');
	});
	const shutdown = async () => {
		await daemon.close();
		process.exit(0);
	};
	process.on('SIGINT', shutdown);
	process.on('SIGTERM', shutdown);
}
