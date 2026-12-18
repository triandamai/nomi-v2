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

function findReferenceHeroUrl(referencesDir, slug) {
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

function scanReferences(referencesDir) {
	const rawIndex = readJsonSafe(path.join(referencesDir, 'index.json'));
	const indexEntries = Array.isArray(rawIndex)
		? rawIndex
		: Array.isArray(rawIndex?.references)
			? rawIndex.references
			: Array.isArray(rawIndex?.items)
				? rawIndex.items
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
				const brand = readJsonSafe(path.join(referencesDir, d.name, 'brand-system.json'));
				bySlug.set(d.name, {
					slug: d.name,
					name: brand?.name || d.name,
					vertical: brand?.vertical || 'general',
					tier: brand?.tier || 'standard',
					url: brand?.url || '',
				});
			}
		}
	}

	const refs = [];
	for (const [slug, meta] of bySlug.entries()) {
		const heroUrl = findReferenceHeroUrl(referencesDir, slug);
		refs.push({
			...meta,
			slug,
			id: `ref:${slug}`,
			label: meta.name || meta.title || slug,
			generation: 'reference',
			subject_type: 'reference',
			title: meta.name || meta.title || slug,
			subtitle: meta.tagline || meta.vertical || meta.url || '',
			vertical: meta.vertical || 'general',
			tier: meta.tier || 'standard',
			url: meta.url || '',
			image_url: heroUrl,
			hero_image_url: heroUrl,
			diagnostics_count: 0,
			score: null,
		});
	}

	return refs;
}

function toSideCard(item, blindedLabel) {
	return {
		id: item.id,
		label: blindedLabel || item.label,
		generation: item.generation,
		title: item.title,
		subtitle: item.subtitle,
		image_url: item.image_url,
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
		if (v.left_id && v.right_id) {
			pairKeys.add([v.left_id, v.right_id].sort().join('||'));
		}
	}
	return { itemIds, pairKeys };
}

function buildPairwiseDeck(soraItems, refItems, subject, voted) {
	const pairs = [];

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
					pairs.push({
						pair_id: pairId,
						scenario_id: scenarioId,
						subject_type: 'sora_gen',
						scenario_title: leftItem.scenario_title || scenarioId,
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
			pairs.push({
				pair_id: pairId,
				scenario_id: leftItem.vertical || 'reference',
				subject_type: 'reference',
				scenario_title: `${leftItem.title} vs ${rightItem.title}`,
				left: toSideCard(leftItem, 'Reference A'),
				right: toSideCard(rightItem, 'Reference B'),
			});
		}
	}

	return shuffleInPlace(pairs);
}

function buildSingleDeck(soraItems, refItems, subject, voted) {
	let pool = [];
	if (subject === 'sora_gen') pool = [...soraItems];
	else if (subject === 'reference') pool = [...refItems];
	else pool = [...soraItems, ...refItems];

	const cards = pool
		.filter((item) => item.image_url && !voted.itemIds.has(item.id))
		.map((item) => ({
			id: item.id,
			label: item.label,
			generation: item.generation,
			subject_type: item.subject_type,
			scenario_id: item.scenario_id || item.slug,
			title: item.title,
			subtitle: item.subtitle,
			image_url: item.image_url,
			vertical: item.vertical,
			tier: item.tier,
			url: item.url,
			diagnostics_count: item.diagnostics_count ?? 0,
			score: item.score ?? null,
		}));

	return shuffleInPlace(cards);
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
				results.push({ generation: entry.name, ...r });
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
    --bg: #0b0d12;
    --surface: #131722;
    --surface-2: #191f2e;
    --border: #252c3f;
    --ink: #f3f4f6;
    --muted: #9ca3af;
    --accent: #6366f1;
    --good: #22c55e;
    --bad: #ef4444;
    --warn: #f59e0b;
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
  button.active { background: var(--accent); border-color: var(--accent); color: #fff; font-weight: 600; }
  button.good { border-color: rgba(34, 197, 94, 0.45); color: #86efac; }
  button.bad { border-color: rgba(239, 68, 68, 0.45); color: #fca5a5; }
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
  .chip.on { background: rgba(99, 102, 241, 0.2); border-color: var(--accent); color: var(--ink); }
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
    <button id="tabSwipe" class="active" type="button">Swipe</button>
    <button id="tabLeaderboard" type="button">Leaderboard</button>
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
        <button id="modePairwise" class="active" type="button">Pairwise</button>
        <button id="modeSingle" type="button">References &amp; Single</button>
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
        { label: 'Pick Left (A)', key: 'ArrowLeft', cls: 'good', winner: 'left' },
        { label: 'Tie', key: 'ArrowUp', cls: '', winner: 'tie' },
        { label: 'Reject Both', key: 'ArrowDown', cls: 'bad', winner: 'reject_both' },
        { label: 'Pick Right (B)', key: 'ArrowRight', cls: 'good', winner: 'right' }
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
        { label: 'Reject', key: 'ArrowLeft', cls: 'bad', winner: 'reject' },
        { label: 'Skip', key: 'ArrowDown', cls: '', winner: 'skip' },
        { label: 'Approve', key: 'ArrowRight', cls: 'good', winner: 'approve' }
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
	const captureDirs = Array.isArray(options.captureDirs)
		? options.captureDirs.map((d) => path.resolve(d))
		: [];
	const pin = options.pin ? String(options.pin) : null;
	const defaultPort = options.port ?? 4310;
	const defaultHost = options.host || '127.0.0.1';
	const runScript = options.runScript || defaultRunScript;
	const heartbeatMs = options.heartbeatMs ?? 25_000;

	let cachedVotesMod = options.votesModule || null;
	const sseClients = new Set();
	let heartbeatTimer = null;

	async function getVotesModule() {
		if (cachedVotesMod) return cachedVotesMod;
		cachedVotesMod = await import('./expert-votes.mjs');
		return cachedVotesMod;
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

	async function handleDeck(res, urlObj) {
		const mode = urlObj.searchParams.get('mode') === 'single' ? 'single' : 'pairwise';
		const subjectParam = urlObj.searchParams.get('subject') || 'all';
		const subject = ['all', 'sora_gen', 'reference'].includes(subjectParam) ? subjectParam : 'all';
		const expert = urlObj.searchParams.get('expert') || '';

		const corpusMap = loadCorpusMap(repoRoot);
		const { soraItems } = scanGenerationsAndItems(runsDir, captureDirs, corpusMap);
		const refItems = scanReferences(referencesDir);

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

		if (mode === 'single') {
			const cards = buildSingleDeck(soraItems, refItems, subject, voted);
			sendJson(res, 200, { mode, subject, expert: expert || null, total: cards.length, cards });
			return;
		}

		const pairs = buildPairwiseDeck(soraItems, refItems, subject, voted);
		sendJson(res, 200, { mode, subject, expert: expert || null, total: pairs.length, pairs });
	}

	async function handleVotesPost(req, res) {
		const body = await readJsonBody(req);
		const votesMod = await getVotesModule();
		let event;
		try {
			event = await votesMod.recordVote(votesDir, body);
		} catch (err) {
			sendJson(res, 400, { ok: false, error: err instanceof Error ? err.message : String(err) });
			return;
		}
		const allVotes = await votesMod.loadAllVotes(votesDir);
		const leaderboard = await votesMod.computeLeaderboard(allVotes, {});
		broadcastEvent('vote_recorded', { event, total_votes: allVotes.length });
		sendJson(res, 201, { ok: true, event, leaderboard });
	}

	async function handleLeaderboard(res) {
		const votesMod = await getVotesModule();
		const votes = await votesMod.loadAllVotes(votesDir);
		const lb = await votesMod.computeLeaderboard(votes, {});
		const coachDigest = await votesMod.buildRejectionCoachDigest(votes);
		const llmResults = loadLlmJudgeResults(runsDir);
		const disagreements = await votesMod.buildDisagreementSpotlight(votes, llmResults);

		sendJson(res, 200, {
			total_votes: votes.length,
			experts: lb?.experts ?? deriveExpertsFallback(votes),
			rankings: Array.isArray(lb) ? lb : lb?.rankings ?? [],
			coach_digest: coachDigest,
			disagreements,
		});
	}

	function handleReferencesList(res, urlObj) {
		const q = (urlObj.searchParams.get('q') || '').trim().toLowerCase();
		const tier = (urlObj.searchParams.get('tier') || '').trim().toLowerCase();
		const vertical = (urlObj.searchParams.get('vertical') || '').trim().toLowerCase();

		let refs = scanReferences(referencesDir);
		if (q) {
			refs = refs.filter((r) => {
				const haystack = [r.slug, r.name, r.title, r.vertical, r.tagline, r.url, ...(r.tags || [])]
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
		sendJson(res, 200, { total: refs.length, references: refs });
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
		const tasteCard = readTextSafe(path.join(refDir, 'taste-card.md'));
		const images = listImagesRecursive(refDir, 2).map((abs) => {
			const rel = path.relative(referencesDir, abs).split(path.sep).join('/');
			return `/api/media/references/${rel}`;
		});
		sendJson(res, 200, { slug, metadata: meta, brand_system: brandSystem, taste_card: tasteCard, images });
	}

	function handleVerificationsList(res) {
		const list = [];
		if (fs.existsSync(verificationsDir)) {
			const files = fs
				.readdirSync(verificationsDir, { withFileTypes: true })
				.filter((f) => f.isFile() && f.name.endsWith('.json'));
			for (const file of files) {
				const data = readJsonSafe(path.join(verificationsDir, file.name));
				if (!data) continue;
				const id = data.id || path.basename(file.name, '.json');
				list.push({ ...data, id, file: file.name });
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
		sendJson(res, 200, { id: data.id || id.replace(/\.json$/, ''), ...data });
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
		const check = validateExternalUrl(body.url, { allowLoopback: true });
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

		fs.mkdirSync(verificationsDir, { recursive: true });
		const verifyScript = path.join(repoRoot, 'scripts/taste_verify.mjs');
		const args = ['--url', check.url, '--references-dir', referencesDir, '--out-dir', verificationsDir, '--id', verificationId];
		if (refSlug) args.push('--reference', String(refSlug));

		const out = await runScript(verifyScript, args, { cwd: repoRoot });
		const result = parseScriptJsonOutput(out.stdout);
		broadcastEvent('verify_complete', { id: verificationId, url: check.url, reference_slug: refSlug, result });
		sendJson(res, 200, { ok: true, id: verificationId, url: check.url, reference_slug: refSlug, result });
	}

	async function handleApi(req, res, urlObj) {
		const pathname = urlObj.pathname;

		if (req.method === 'GET' && pathname === '/api/health') {
			sendJson(res, 200, {
				ok: true,
				version: SERVER_VERSION,
				auth_required: Boolean(pin),
				repoRoot,
				votesDir,
				referencesDir,
				runsDir,
				verificationsDir,
			});
			return;
		}

		if (!isRequestAuthorized(req, pin)) {
			sendJson(res, 401, { ok: false, error: 'Unauthorized: valid Bearer token or x-sora-pin header required' });
			return;
		}

		if (req.method === 'GET' && pathname === '/api/events') return handleEvents(req, res);
		if (req.method === 'GET' && pathname.startsWith('/api/media/')) return handleMedia(res, pathname);
		if (req.method === 'GET' && pathname === '/api/deck') return handleDeck(res, urlObj);
		if (req.method === 'POST' && pathname === '/api/votes') return handleVotesPost(req, res);
		if (req.method === 'GET' && pathname === '/api/leaderboard') return handleLeaderboard(res);
		if (req.method === 'GET' && pathname === '/api/references') return handleReferencesList(res, urlObj);
		if (req.method === 'GET' && pathname.startsWith('/api/references/')) return handleReferenceDetail(res, pathname);
		if (req.method === 'GET' && pathname === '/api/verifications') return handleVerificationsList(res);
		if (req.method === 'GET' && pathname.startsWith('/api/verifications/')) return handleVerificationDetail(res, pathname);
		if (req.method === 'GET' && pathname === '/api/generations') {
			const corpusMap = loadCorpusMap(repoRoot);
			const { generations, captureSummaries } = scanGenerationsAndItems(runsDir, captureDirs, corpusMap);
			sendJson(res, 200, { generations, capture_dirs: captureSummaries });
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
