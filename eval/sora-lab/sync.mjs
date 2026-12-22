import { spawnSync } from 'node:child_process';
import crypto from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { loadAllVotes } from './expert-votes.mjs';
import { findReferenceHeroUrl, normalizeBrandSystem, scanReferences } from './server.mjs';

const VOTES_CHUNK_SIZE = 200;
const LESSONS_CHUNK_SIZE = 200;
const MEDIA_PREFIX = '/api/media/references/';
const CACHE_EXT_TO_MIME = [
	['.webp', 'image/webp'],
	['.png', 'image/png'],
	['.jpg', 'image/jpeg'],
];

function normalizePortalUrl(rawUrl) {
	if (typeof rawUrl !== 'string') return '';
	return rawUrl.trim().replace(/\/+$/, '');
}

function cleanStringFlag(value) {
	if (typeof value !== 'string') return '';
	return value.trim();
}

function sha256Hex(bytes) {
	return crypto.createHash('sha256').update(bytes).digest('hex');
}

function inferImageMime(filePath) {
	const ext = path.extname(filePath).toLowerCase();
	if (ext === '.webp') return 'image/webp';
	if (ext === '.jpg' || ext === '.jpeg') return 'image/jpeg';
	return 'image/png';
}

function mimeToCacheExt(mime) {
	if (mime === 'image/webp') return '.webp';
	if (mime === 'image/jpeg') return '.jpg';
	return '.png';
}

function scrubSecret(text, secret) {
	if (!secret || !text) return text;
	return String(text).split(secret).join('[REDACTED]');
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

function resolveHeroDiskPath(referencesDir, heroUrl) {
	if (!referencesDir || !heroUrl || !heroUrl.startsWith(MEDIA_PREFIX)) return null;
	const rel = heroUrl.slice(MEDIA_PREFIX.length);
	const resolvedRoot = path.resolve(referencesDir);
	const candidate = path.resolve(resolvedRoot, rel);
	if (candidate !== resolvedRoot && !candidate.startsWith(`${resolvedRoot}${path.sep}`)) {
		return null;
	}
	return fs.existsSync(candidate) ? candidate : null;
}

function readCachedHero(cacheDir, slug, srcHashKey) {
	if (!cacheDir) return null;
	for (const [ext, mime] of CACHE_EXT_TO_MIME) {
		const cachePath = path.join(cacheDir, `${slug}.${srcHashKey}${ext}`);
		if (fs.existsSync(cachePath)) {
			const bytes = fs.readFileSync(cachePath);
			if (bytes.length > 0) {
				return {
					bytes,
					mime,
					sha256: sha256Hex(bytes),
					compressed: mime === 'image/webp',
					cached: true,
				};
			}
		}
	}
	return null;
}

function writeCachedHero(cacheDir, slug, srcHashKey, hero) {
	if (!cacheDir || !hero?.bytes || hero.bytes.length === 0) return;
	fs.mkdirSync(cacheDir, { recursive: true });
	const cachePath = path.join(cacheDir, `${slug}.${srcHashKey}${mimeToCacheExt(hero.mime)}`);
	fs.writeFileSync(cachePath, hero.bytes);
}

async function parseErrorResponse(res, secret = '') {
	let detail = res.statusText || 'Request failed';
	try {
		const text = await res.text();
		if (text) {
			try {
				const parsed = JSON.parse(text);
				detail = parsed?.error || parsed?.message || text;
			} catch {
				detail = text;
			}
		}
	} catch {
		// preserve statusText fallback
	}
	return scrubSecret(String(detail).slice(0, 300), secret);
}

async function fetchJsonOrThrow(fetchImpl, url, options, label, secret = '') {
	const res = await fetchImpl(url, options);
	if (!res.ok) {
		const detail = await parseErrorResponse(res, secret);
		throw new Error(`${label} failed (${res.status}): ${detail}`);
	}
	return res.json();
}

function buildAuthHeaders(token, json = false) {
	const headers = { Authorization: `Bearer ${token}` };
	if (json) headers['Content-Type'] = 'application/json';
	return headers;
}

async function runWithConcurrency(items, limit, worker) {
	const maxWorkers = Math.max(1, Math.min(items.length || 1, Math.floor(Number(limit) || 1)));
	let cursor = 0;
	const runners = Array.from({ length: maxWorkers }, async () => {
		while (cursor < items.length) {
			const idx = cursor;
			cursor += 1;
			await worker(items[idx], idx);
		}
	});
	await Promise.all(runners);
}

function loadHeroAsset(referencesDir, slug, heroUrl, cacheDir, compressFn) {
	const heroPath = resolveHeroDiskPath(referencesDir, heroUrl);
	if (!heroPath) return null;

	const rawBytes = fs.readFileSync(heroPath);
	const srcHashKey = sha256Hex(rawBytes).slice(0, 16);
	const cached = readCachedHero(cacheDir, slug, srcHashKey);
	if (cached) return cached;

	const hero = compressFn(heroPath);
	writeCachedHero(cacheDir, slug, srcHashKey, hero);
	return hero;
}

function readBrandSystemSpec(refDir) {
	const brandSystem = readJsonSafe(path.join(refDir, 'brand-system.json'));
	const specSha256 = brandSystem !== null && brandSystem !== undefined ? sha256Hex(JSON.stringify(brandSystem)) : null;
	return { brandSystem, specSha256 };
}

function buildReferencePayload(referencesDir, meta, heroUrl, hero, preloadedSpec = null) {
	const slug = meta.slug;
	const refDir = path.join(referencesDir, slug);
	const { brandSystem, specSha256 } = preloadedSpec || readBrandSystemSpec(refDir);
	const rawDom = readJsonSafe(path.join(refDir, 'raw-dom.json'));
	const rawMetaJson = readJsonSafe(path.join(refDir, 'meta.json'));
	const tasteCard = readTextSafe(path.join(refDir, 'taste-card.md'));

	const enrichedMeta = {
		...meta,
		source_url: meta?.source_url || meta?.url || rawDom?.meta?.url || rawDom?.meta?.finalUrl || '',
	};
	const normalized = normalizeBrandSystem(slug, enrichedMeta, brandSystem, heroUrl);
	const preferredName =
		brandSystem?.profile?.brand_name ||
		brandSystem?.overview?.brand_name ||
		enrichedMeta.title ||
		enrichedMeta.name ||
		slug;

	const reference = {
		slug,
		name: preferredName,
		title: preferredName,
		source_url: enrichedMeta.source_url,
		vertical: enrichedMeta.vertical || 'general',
		tier: enrichedMeta.tier || 'standard',
		mode: enrichedMeta.mode || 'dark',
		summary: normalized?.overview?.summary || enrichedMeta.subtitle || enrichedMeta.best_for || '',
		best_for: enrichedMeta.best_for || null,
		ground_hex: enrichedMeta.ground_hex || null,
		surface_hex: enrichedMeta.surface_hex || null,
		ink_hex: enrichedMeta.ink_hex || null,
		accent_hex: enrichedMeta.accent_hex || null,
		tags: Array.isArray(enrichedMeta.tags) ? enrichedMeta.tags : [],
		schema_version: brandSystem?.schema_version ?? 1,
		spec_sha256: specSha256,
		metadata: { ...(rawMetaJson && typeof rawMetaJson === 'object' ? rawMetaJson : {}), ...meta },
		brand_system: brandSystem,
		normalized_brand_system: normalized,
		taste_card: tasteCard,
	};

	if (hero) {
		reference.hero_base64 = hero.bytes.toString('base64');
		reference.hero_mime = hero.mime;
		reference.hero_sha256 = hero.sha256;
	}

	return reference;
}

/**
 * Returns the default local Portal session file path inside `.sora-lab/`.
 */
export function defaultSessionPath(repoRoot) {
	return path.join(repoRoot, '.sora-lab', 'portal-session.json');
}

/**
 * Reads a saved Portal session JSON file, returning `null` if missing or invalid.
 */
export function loadSavedPortalSession(sessionPath) {
	if (!sessionPath) return null;
	const parsed = readJsonSafe(sessionPath);
	return parsed && typeof parsed === 'object' && !Array.isArray(parsed) ? parsed : null;
}

/**
 * Persists only safe Portal session fields (never passwords) with mode `0o600`.
 */
export function savePortalSession(sessionPath, data = {}) {
	const dir = path.dirname(sessionPath);
	fs.mkdirSync(dir, { recursive: true });
	const payload = {
		portal_url: normalizePortalUrl(data.portal_url || ''),
		token: typeof data.token === 'string' ? data.token : '',
		email: typeof data.email === 'string' ? data.email : '',
		name: typeof data.name === 'string' ? data.name : '',
		user_id: data.user_id ? String(data.user_id) : '',
		saved_at: typeof data.saved_at === 'string' ? data.saved_at : new Date().toISOString(),
	};
	fs.writeFileSync(sessionPath, `${JSON.stringify(payload, null, 2)}\n`, { encoding: 'utf8', mode: 0o600 });
	fs.chmodSync(sessionPath, 0o600);
	return payload;
}

/**
 * Resolves Portal URL and bearer token with priority: CLI flags > env vars > saved session.
 */
export function resolvePortalAuth(flags = {}, env = process.env, repoRoot = process.cwd()) {
	const sessionPath = cleanStringFlag(flags['session-path'])
		? path.resolve(cleanStringFlag(flags['session-path']))
		: defaultSessionPath(repoRoot);
	const session = loadSavedPortalSession(sessionPath);

	const portalUrl = normalizePortalUrl(
		cleanStringFlag(flags.url) ||
			cleanStringFlag(env?.NOMI_PORTAL_URL) ||
			cleanStringFlag(session?.portal_url),
	);
	const token =
		cleanStringFlag(flags.token) ||
		cleanStringFlag(env?.NOMI_PORTAL_TOKEN) ||
		cleanStringFlag(session?.token);

	return { portalUrl, token, sessionPath, session };
}

/**
 * Authenticates with Nomi Portal and optionally stores the returned bearer token.
 */
export async function loginToPortal({ portalUrl, email, password, deviceName, sessionPath, fetchImpl = fetch } = {}) {
	const baseUrl = normalizePortalUrl(portalUrl);
	const trimmedEmail = typeof email === 'string' ? email.trim() : '';
	const rawPassword = typeof password === 'string' ? password : '';

	if (!baseUrl) throw new Error('Portal URL is required (--url or NOMI_PORTAL_URL).');
	if (!trimmedEmail) throw new Error('Email is required (--email).');
	if (!rawPassword) throw new Error('Password is required (--password, NOMI_PORTAL_PASSWORD, or stdin prompt).');

	const body = { email: trimmedEmail, password: rawPassword };
	if (deviceName && String(deviceName).trim()) {
		body.device_name = String(deviceName).trim();
	}

	const data = await fetchJsonOrThrow(
		fetchImpl,
		`${baseUrl}/api/sora-labs/auth/login`,
		{
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify(body),
		},
		'Portal login',
		rawPassword,
	);

	if (!data?.token) {
		throw new Error('Portal login failed: response did not include a token.');
	}

	const user = data.user || {};
	if (sessionPath) {
		savePortalSession(sessionPath, {
			portal_url: baseUrl,
			token: data.token,
			email: user.email || trimmedEmail,
			name: user.name || '',
			user_id: user.id || user.memberId || '',
			saved_at: new Date().toISOString(),
		});
	}

	return {
		ok: true,
		portal_url: baseUrl,
		token: data.token,
		user,
	};
}

/**
 * Compresses a hero image to WebP via ffmpeg, falling back cleanly to the raw file bytes.
 */
export function compressHeroImage(imagePath, { maxWidth = 1280, quality = 80, runFfmpeg } = {}) {
	const rawBytes = fs.readFileSync(imagePath);
	const fallbackMime = inferImageMime(imagePath);
	const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'sora-webp-'));
	const outputPath = path.join(tmpDir, 'hero.webp');
	const args = [
		'-y',
		'-i',
		imagePath,
		'-vf',
		`scale='min(${maxWidth},iw)':-2`,
		'-c:v',
		'libwebp',
		'-quality',
		String(quality),
		'-f',
		'webp',
		outputPath,
	];

	const execute =
		typeof runFfmpeg === 'function'
			? runFfmpeg
			: (ffmpegArgs) => spawnSync('ffmpeg', ffmpegArgs, { stdio: 'ignore' });

	try {
		const res = execute(args, { inputPath: imagePath, outputPath });
		if (res && res.status === 0 && !res.error && fs.existsSync(outputPath)) {
			const outBytes = fs.readFileSync(outputPath);
			if (outBytes.length > 0) {
				return {
					bytes: outBytes,
					mime: 'image/webp',
					sha256: sha256Hex(outBytes),
					compressed: true,
				};
			}
		}
	} catch {
		// fall back to raw image bytes
	} finally {
		fs.rmSync(tmpDir, { recursive: true, force: true });
	}

	return {
		bytes: rawBytes,
		mime: fallbackMime,
		sha256: sha256Hex(rawBytes),
		compressed: false,
	};
}

const asProposal = ({ summary, vertical, modality, lesson_kind, generation = '' }) => ({ summary, vertical, modality, lesson_kind, origin: generation });

/**
 * Pushes changed references, the latest tournament, and all local votes to Nomi Portal.
 */
export async function pushToPortal({
	portalUrl,
	token,
	referencesDir,
	votesDir,
	tournamentsDir,
	lessonsFile,
	cacheDir,
	force = false,
	concurrency = 4,
	fetchImpl = fetch,
	onProgress,
	compressFn = compressHeroImage,
} = {}) {
	const baseUrl = normalizePortalUrl(portalUrl);
	if (!baseUrl) throw new Error('Portal URL is required (--url, NOMI_PORTAL_URL, or run login).');
	if (!token) throw new Error('Portal token is required (--token, NOMI_PORTAL_TOKEN, or run login).');

	const notify = typeof onProgress === 'function' ? onProgress : () => {};
	const errors = [];

	notify({ stage: 'manifest', status: 'fetching' });
	const manifest = await fetchJsonOrThrow(
		fetchImpl,
		`${baseUrl}/api/sora-labs/sync/manifest`,
		{ method: 'GET', headers: buildAuthHeaders(token) },
		'Manifest fetch',
	);
	const manifestRefs = manifest?.references && typeof manifest.references === 'object' ? manifest.references : {};

	const refs = referencesDir && fs.existsSync(referencesDir) ? scanReferences(referencesDir) : [];
	let referencesUploaded = 0;
	let referencesSkipped = 0;
	let processed = 0;

	await runWithConcurrency(refs, concurrency, async (meta) => {
		const slug = meta.slug;
		try {
			const heroUrl = findReferenceHeroUrl(referencesDir, slug);
			const hero = loadHeroAsset(referencesDir, slug, heroUrl, cacheDir, compressFn);
			const remoteEntry = manifestRefs[slug];
			const heroMatches = !hero || remoteEntry?.hero_sha256 === hero.sha256;
			const hasRemoteSpecSha = typeof remoteEntry?.spec_sha256 === 'string' && remoteEntry.spec_sha256.length > 0;
			const preloadedSpec = hasRemoteSpecSha ? readBrandSystemSpec(path.join(referencesDir, slug)) : null;
			const specMatches = !hasRemoteSpecSha || remoteEntry.spec_sha256 === preloadedSpec.specSha256;
			const unchanged = Boolean(!force && remoteEntry && heroMatches && specMatches);

			if (unchanged) {
				referencesSkipped += 1;
				processed += 1;
				notify({ stage: 'references', current: processed, total: refs.length, slug, status: 'skipped' });
				return;
			}

			const reference = buildReferencePayload(referencesDir, meta, heroUrl, hero, preloadedSpec);
			await fetchJsonOrThrow(
				fetchImpl,
				`${baseUrl}/api/sora-labs/sync/references`,
				{
					method: 'POST',
					headers: buildAuthHeaders(token, true),
					body: JSON.stringify({ reference }),
				},
				`Reference upload (${slug})`,
			);
			referencesUploaded += 1;
			processed += 1;
			notify({ stage: 'references', current: processed, total: refs.length, slug, status: 'uploaded' });
		} catch (err) {
			processed += 1;
			errors.push({
				stage: 'reference',
				slug,
				error: err instanceof Error ? err.message : String(err),
			});
			notify({ stage: 'references', current: processed, total: refs.length, slug, status: 'error' });
		}
	});

	let tournamentSynced = false;
	if (tournamentsDir) {
		const latestPath = path.join(tournamentsDir, 'latest.json');
		if (fs.existsSync(latestPath)) {
			try {
				const tournament = readJsonSafe(latestPath);
				if (tournament) {
					notify({ stage: 'tournament', status: 'uploading' });
					await fetchJsonOrThrow(
						fetchImpl,
						`${baseUrl}/api/sora-labs/sync/tournament`,
						{
							method: 'POST',
							headers: buildAuthHeaders(token, true),
							body: JSON.stringify({ tournament }),
						},
						'Tournament upload',
					);
					tournamentSynced = true;
					notify({ stage: 'tournament', status: 'uploaded' });
				}
			} catch (err) {
				errors.push({
					stage: 'tournament',
					error: err instanceof Error ? err.message : String(err),
				});
			}
		}
	}

	let votesSent = 0;
	let votesImported = 0;
	let votesSkipped = 0;
	if (votesDir) {
		const allVotes = loadAllVotes(votesDir);
		for (let i = 0; i < allVotes.length; i += VOTES_CHUNK_SIZE) {
			const chunk = allVotes.slice(i, i + VOTES_CHUNK_SIZE);
			votesSent += chunk.length;
			try {
				notify({ stage: 'votes', current: Math.min(i + chunk.length, allVotes.length), total: allVotes.length, status: 'uploading' });
				const res = await fetchJsonOrThrow(
					fetchImpl,
					`${baseUrl}/api/sora-labs/sync/votes`,
					{
						method: 'POST',
						headers: buildAuthHeaders(token, true),
						body: JSON.stringify({ events: chunk }),
					},
					'Votes upload',
				);
				votesImported += Number(res?.imported ?? 0);
				votesSkipped += Number(res?.skipped ?? 0);
			} catch (err) {
				errors.push({
					stage: 'votes',
					offset: i,
					count: chunk.length,
					error: err instanceof Error ? err.message : String(err),
				});
			}
		}
	}

	let lessonsProposed = 0;
	try {
		const lessons = lessonsFile && fs.existsSync(lessonsFile) ? JSON.parse(fs.readFileSync(lessonsFile, 'utf8')).lessons : [];
		for (let i = 0; i < lessons.length; i += LESSONS_CHUNK_SIZE) {
			const answer = await fetchJsonOrThrow(
				fetchImpl,
				`${baseUrl}/api/sora-labs/lessons`,
				{
					method: 'POST',
					headers: buildAuthHeaders(token, true),
					body: JSON.stringify({ lessons: lessons.slice(i, i + LESSONS_CHUNK_SIZE).map(asProposal) }),
				},
				'Lessons upload',
			);
			lessonsProposed += answer.added;
			for (const { summary, problem } of answer.refused) errors.push({ stage: 'lessons', error: `${summary}: ${problem}` });
		}
	} catch (err) {
		errors.push({ stage: 'lessons', error: err instanceof Error ? err.message : String(err) });
	}

	return {
		ok: errors.length === 0,
		references_total: refs.length,
		references_uploaded: referencesUploaded,
		references_skipped: referencesSkipped,
		tournament_synced: tournamentSynced,
		votes_sent: votesSent,
		votes_imported: votesImported,
		votes_skipped: votesSkipped,
		lessons_proposed: lessonsProposed,
		errors,
	};
}

/**
 * Pulls team votes and leaderboard artifacts from Nomi Portal into local storage.
 */
export async function pullFromPortal({ portalUrl, token, votesDir, outDir, lessonsFile, fetchImpl = fetch } = {}) {
	const baseUrl = normalizePortalUrl(portalUrl);
	if (!baseUrl) throw new Error('Portal URL is required (--url, NOMI_PORTAL_URL, or run login).');
	if (!token) throw new Error('Portal token is required (--token, NOMI_PORTAL_TOKEN, or run login).');

	const data = await fetchJsonOrThrow(
		fetchImpl,
		`${baseUrl}/api/sora-labs/sync/pull`,
		{ method: 'GET', headers: buildAuthHeaders(token) },
		'Portal pull',
	);

	const pulledAt = data?.pulled_at || new Date().toISOString();
	const pulledVotes = Array.isArray(data?.votes) ? data.votes : [];
	const existingVotes = votesDir ? loadAllVotes(votesDir) : [];
	const seenIds = new Set(existingVotes.map((v) => v?.event_id).filter(Boolean));

	const newVotes = [];
	for (const event of pulledVotes) {
		const id = event?.event_id;
		if (id && seenIds.has(id)) continue;
		if (id) seenIds.add(id);
		newVotes.push(event);
	}

	if (votesDir && newVotes.length > 0) {
		fs.mkdirSync(votesDir, { recursive: true });
		const targetFile = path.join(votesDir, 'portal-team.votes.jsonl');
		const lines = `${newVotes.map((event) => JSON.stringify(event)).join('\n')}\n`;
		fs.appendFileSync(targetFile, lines, 'utf8');
	}

	const leaderboardDir = outDir || votesDir || process.cwd();
	fs.mkdirSync(leaderboardDir, { recursive: true });
	const leaderboardPath = path.join(leaderboardDir, 'portal-leaderboard.json');
	const leaderboardPayload = {
		pulled_at: pulledAt,
		human_rankings: Array.isArray(data?.human_rankings) ? data.human_rankings : [],
		ai_rankings: Array.isArray(data?.ai_rankings) ? data.ai_rankings : [],
		coach_digest: Array.isArray(data?.coach_digest) ? data.coach_digest : [],
		tournament: data?.tournament ?? null,
	};
	fs.writeFileSync(leaderboardPath, `${JSON.stringify(leaderboardPayload, null, 2)}\n`, 'utf8');

	const approved = Array.isArray(data?.approved_lessons) ? data.approved_lessons : null;
	if (lessonsFile && approved) fs.writeFileSync(lessonsFile, `${JSON.stringify({ lessons: approved }, null, 2)}\n`, 'utf8');

	return {
		ok: true,
		lessons_approved: approved?.length ?? null,
		pulled_at: pulledAt,
		votes_pulled: pulledVotes.length,
		votes_added: newVotes.length,
		votes_skipped: pulledVotes.length - newVotes.length,
		leaderboard_path: leaderboardPath,
	};
}
