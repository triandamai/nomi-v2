import { createHash } from 'node:crypto';
import {
	buildGolden10DeckFromData,
	buildHumanVsAiDisagreements,
	buildPairwiseDeckFromData,
	buildRejectionCoach,
	buildSingleDeckFromData,
	computeGlickoLeaderboard,
	detectImageMime,
	isSafeSlug,
	normalizeIncomingVote,
	pickBrandSystemModules,
	sanitizeExpertId,
	searchSoraReferences,
	type SoraDeckResponse,
	type SoraExpertStat,
	type SoraHealthResponse,
	type SoraLeaderboardResponse,
	type SoraLeaderboardRow,
	type SoraReferenceDetail,
	type SoraReferenceSummary,
	type SoraSearchCandidate,
	type SoraSearchResponse,
	type SoraSubjectType,
	type SoraTournamentResponse,
	type SoraVoteEvent,
	type SoraVoteMode,
	type SoraVoteSource,
	type SoraVoteVerdict,
} from '$lib/domain/sora-labs';
import type { User } from '$lib/domain/types';
import { sql } from './db';

const MAX_HERO_BYTES = 3 * 1024 * 1024;

type Row = Record<string, unknown>;

export class SoraLabsError extends Error {
	constructor(
		public status: number,
		message: string,
	) {
		super(message);
	}
}

const iso = (v: unknown): string => (v instanceof Date ? v.toISOString() : v ? String(v) : '');
const str = (v: unknown): string => (typeof v === 'string' ? v : v === null || v === undefined ? '' : String(v));
const strNull = (v: unknown): string | null => {
	if (typeof v !== 'string') return null;
	const trimmed = v.trim();
	return trimmed || null;
};

function asObject(v: unknown): Record<string, unknown> {
	if (v && typeof v === 'object' && !Array.isArray(v)) return v as Record<string, unknown>;
	if (typeof v === 'string') {
		try {
			const parsed = JSON.parse(v);
			if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) return parsed as Record<string, unknown>;
		} catch {
			return {};
		}
	}
	return {};
}

function asStringArray(v: unknown): string[] {
	if (Array.isArray(v)) return v.filter((x): x is string => typeof x === 'string' && x.trim().length > 0);
	if (typeof v === 'string') {
		try {
			const parsed = JSON.parse(v);
			if (Array.isArray(parsed)) return parsed.filter((x): x is string => typeof x === 'string' && x.trim().length > 0);
		} catch {
			return [];
		}
	}
	return [];
}

function heroUrlFor(slug: string, sha256: string | null | undefined): string | null {
	if (!sha256) return null;
	return `/api/sora-labs/media/${encodeURIComponent(slug)}?v=${sha256.slice(0, 8)}`;
}

function resolveGoldenSlugSet(payload: Record<string, unknown> | null): Set<string> {
	const out = new Set<string>();
	const winners = payload?.golden_winners;
	if (!Array.isArray(winners)) return out;
	for (const entry of winners) {
		if (!entry || typeof entry !== 'object') continue;
		const rec = entry as Record<string, unknown>;
		if (typeof rec.slug === 'string' && rec.slug.trim()) out.add(rec.slug.trim());
		else if (typeof rec.id === 'string' && rec.id.startsWith('ref:')) out.add(rec.id.slice(4).trim());
	}
	return out;
}

function mapRefSummary(r: Row, goldenSlugs: Set<string>): SoraReferenceSummary {
	const slug = str(r.slug);
	const sha = strNull(r.hero_sha256);
	return {
		id: `ref:${slug}`,
		slug,
		name: str(r.name),
		title: str(r.title) || str(r.name),
		source_url: str(r.source_url),
		vertical: str(r.vertical) || 'general',
		tier: str(r.tier) || 'standard',
		mode: str(r.mode) || 'dark',
		summary: str(r.summary),
		best_for: str(r.best_for),
		ground_hex: strNull(r.ground_hex),
		surface_hex: strNull(r.surface_hex),
		ink_hex: strNull(r.ink_hex),
		accent_hex: strNull(r.accent_hex),
		tags: asStringArray(r.tags),
		hero_image_url: heroUrlFor(slug, sha),
		is_golden: goldenSlugs.has(slug),
		updated_at: iso(r.updated_at),
	};
}

function mapVoteRow(r: Row): SoraVoteEvent {
	return {
		event_id: str(r.event_id),
		voter_user_id: r.voter_user_id === null || r.voter_user_id === undefined ? null : Number(r.voter_user_id),
		expert_id: str(r.expert_id),
		expert_name: str(r.expert_name),
		expert_role: strNull(r.expert_role),
		vote_source: (str(r.vote_source) === 'ai_judge' ? 'ai_judge' : 'human_expert') as SoraVoteSource,
		mode: (str(r.mode) === 'single_swipe' ? 'single_swipe' : 'pairwise') as SoraVoteMode,
		subject_type: (str(r.subject_type) === 'sora_gen' ? 'sora_gen' : 'reference') as SoraSubjectType,
		scenario_id: strNull(r.scenario_id),
		pair_id: strNull(r.pair_id),
		winner_id: strNull(r.winner_id),
		loser_id: strNull(r.loser_id),
		candidate_id: strNull(r.candidate_id),
		verdict: str(r.verdict) as SoraVoteVerdict,
		reason_tags: asStringArray(r.reason_tags),
		comment: str(r.comment),
		voted_at: iso(r.voted_at),
	};
}

function prettifyId(raw: string): string {
	const stem = raw.replace(/^ref:/, '').replace(/[-_]+/g, ' ').trim();
	if (!stem) return raw;
	return stem.replace(/\b[a-z]/g, (ch) => ch.toUpperCase());
}

function actorFromUser(user: User) {
	const stem = (user.email || '').split('@')[0] || user.name || `user-${user.id}`;
	return {
		userId: user.id,
		expertId: sanitizeExpertId(stem),
		expertName: user.name || stem,
		expertRole: user.isFounder ? 'founder' : user.role,
		voteSource: 'human_expert' as const,
	};
}

function decodeBase64Hero(rawInput: string): Uint8Array {
	let clean = rawInput.trim();
	const commaIdx = clean.indexOf(',');
	if (clean.startsWith('data:') && commaIdx !== -1) {
		clean = clean.slice(commaIdx + 1);
	}
	clean = clean.replace(/\s+/g, '');
	if (!clean) {
		throw new SoraLabsError(400, 'Empty hero_base64 payload.');
	}
	const buf = Buffer.from(clean, 'base64');
	if (buf.length === 0) {
		throw new SoraLabsError(400, 'Invalid base64 image payload.');
	}
	if (buf.length > MAX_HERO_BYTES) {
		throw new SoraLabsError(413, 'Hero image exceeds 3 MB limit.');
	}
	return new Uint8Array(buf);
}

async function loadLatestTournamentRow(): Promise<Row | null> {
	const [row] = await sql()`
		SELECT * FROM sora_tournaments
		WHERE is_latest = true
		ORDER BY updated_at DESC
		LIMIT 1`;
	return (row as Row) ?? null;
}

function deriveExperts(votes: SoraVoteEvent[]): SoraExpertStat[] {
	const map = new Map<string, SoraExpertStat>();
	for (const v of votes) {
		const key = `${v.vote_source}:${v.expert_id}`;
		let entry = map.get(key);
		if (!entry) {
			entry = {
				expert_id: v.expert_id,
				expert_name: v.expert_name || prettifyId(v.expert_id),
				expert_role: v.expert_role,
				vote_source: v.vote_source,
				votes: 0,
				pairwise: 0,
				single_swipe: 0,
			};
			map.set(key, entry);
		}
		entry.votes += 1;
		if (v.mode === 'pairwise') entry.pairwise += 1;
		else entry.single_swipe += 1;
	}
	return [...map.values()].sort((a, b) => b.votes - a.votes || a.expert_id.localeCompare(b.expert_id));
}

function enrichRankings(
	rawRows: ReturnType<typeof computeGlickoLeaderboard>,
	refById: Map<string, SoraReferenceSummary>,
): SoraLeaderboardRow[] {
	return rawRows.map((row) => {
		const ref = refById.get(row.id) ?? refById.get(`ref:${row.id}`);
		return {
			...row,
			name: ref?.title || ref?.name || prettifyId(row.id),
			vertical: ref?.vertical || 'general',
			hero_image_url: ref?.hero_image_url ?? null,
			is_golden: ref?.is_golden ?? false,
		};
	});
}

async function loadRefSummaries(goldenSlugs: Set<string>): Promise<SoraReferenceSummary[]> {
	const rows = await sql()`
		SELECT slug, name, title, source_url, vertical, tier, mode, summary, best_for,
		       ground_hex, surface_hex, ink_hex, accent_hex, tags, hero_sha256, updated_at
		FROM sora_references
		ORDER BY tier = 'gold' DESC, title ASC, slug ASC`;
	return rows.map((r) => mapRefSummary(r as Row, goldenSlugs));
}

/**
 * Returns live counts and latest tournament metadata for Sora Labs.
 */
export async function getSoraHealth(): Promise<SoraHealthResponse> {
	const db = sql();
	const [refCount] = await db`SELECT COUNT(*)::int AS count FROM sora_references`;
	const [voteCounts] = await db`
		SELECT
			COUNT(*)::int AS total,
			COUNT(*) FILTER (WHERE vote_source = 'human_expert')::int AS human,
			COUNT(*) FILTER (WHERE vote_source = 'ai_judge')::int AS ai
		FROM sora_votes`;
	const latest = await loadLatestTournamentRow();
	const payload = latest ? asObject(latest.payload) : null;
	const goldenCount = Array.isArray(payload?.golden_winners) ? payload.golden_winners.length : 0;

	return {
		ok: true,
		status: 'online',
		references_count: Number(refCount?.count ?? 0),
		votes_count: Number(voteCounts?.total ?? 0),
		human_votes_count: Number(voteCounts?.human ?? 0),
		ai_votes_count: Number(voteCounts?.ai ?? 0),
		has_tournament: Boolean(latest),
		latest_tournament_id: latest ? str(latest.id) : null,
		golden_count: goldenCount,
	};
}

/**
 * Lists reference summaries with optional search, vertical, tier, mode, and Golden 10 filters.
 */
export async function listSoraReferences(filter?: {
	q?: string;
	vertical?: string;
	tier?: string;
	mode?: string;
	goldenOnly?: boolean;
}): Promise<{ total: number; verticals: string[]; tiers: string[]; references: SoraReferenceSummary[] }> {
	const latest = await loadLatestTournamentRow();
	const goldenSlugs = resolveGoldenSlugSet(latest ? asObject(latest.payload) : null);
	const allRefs = await loadRefSummaries(goldenSlugs);

	const verticals = [...new Set(allRefs.map((r) => r.vertical).filter(Boolean))].sort((a, b) => a.localeCompare(b));
	const tiers = [...new Set(allRefs.map((r) => r.tier).filter(Boolean))].sort((a, b) => a.localeCompare(b));

	const q = (filter?.q ?? '').trim().toLowerCase();
	const vertical = (filter?.vertical ?? '').trim().toLowerCase();
	const tier = (filter?.tier ?? '').trim().toLowerCase();
	const mode = (filter?.mode ?? '').trim().toLowerCase();
	const goldenOnly = Boolean(filter?.goldenOnly);

	let references = allRefs;
	if (q) {
		references = references.filter((r) =>
			[r.slug, r.name, r.title, r.vertical, r.summary, r.best_for, r.source_url, ...r.tags]
				.join(' ')
				.toLowerCase()
				.includes(q),
		);
	}
	if (vertical) references = references.filter((r) => r.vertical.toLowerCase() === vertical);
	if (tier) references = references.filter((r) => r.tier.toLowerCase() === tier);
	if (mode) references = references.filter((r) => r.mode.toLowerCase() === mode);
	if (goldenOnly) references = references.filter((r) => r.is_golden);

	return { total: references.length, verticals, tiers, references };
}

const V2_PASSTHROUGH_KEYS = [
	'schema_version',
	'llm_enriched',
	'vision_model',
	'profile',
	'data_display',
	'colours',
	'typography',
	'surfaces',
	'elevation',
	'interactions',
	'icons',
	'page_sections',
	'media',
] as const;

function mergeV2Normalized(
	baseNormalized: Record<string, unknown>,
	brandSystem: Record<string, unknown>,
): Record<string, unknown> {
	const out: Record<string, unknown> = { ...baseNormalized };
	for (const key of V2_PASSTHROUGH_KEYS) {
		if (!Object.prototype.hasOwnProperty.call(brandSystem, key)) continue;
		const bsVal = brandSystem[key];
		const normVal = out[key];
		if (
			bsVal &&
			typeof bsVal === 'object' &&
			!Array.isArray(bsVal) &&
			normVal &&
			typeof normVal === 'object' &&
			!Array.isArray(normVal)
		) {
			out[key] = { ...(bsVal as Record<string, unknown>), ...(normVal as Record<string, unknown>) };
		} else if (normVal === undefined) {
			out[key] = bsVal;
		}
	}
	return out;
}

/**
 * Loads the brand system (optionally module-sliced), taste card, and metadata for one reference slug.
 */
export async function getSoraReferenceDetail(
	slug: string,
	opts?: { modules?: string[] | null },
): Promise<SoraReferenceDetail | null> {
	if (!isSafeSlug(slug)) return null;
	const [row] = await sql()`
		SELECT slug, name, title, source_url, vertical, tier, mode, summary, best_for,
		       ground_hex, surface_hex, ink_hex, accent_hex, tags, metadata, brand_system,
		       normalized_brand_system, taste_card, hero_sha256, updated_at
		FROM sora_references
		WHERE slug = ${slug}`;
	if (!row) return null;

	const latest = await loadLatestTournamentRow();
	const goldenSlugs = resolveGoldenSlugSet(latest ? asObject(latest.payload) : null);
	const sha = strNull(row.hero_sha256);
	const heroUrl = heroUrlFor(slug, sha);
	const fullBrandSystem = asObject(row.brand_system);
	const rawNormalized = asObject(row.normalized_brand_system);
	const requestedModules = Array.isArray(opts?.modules) ? opts.modules.filter((m) => typeof m === 'string' && m.trim()) : [];
	const brandSystem =
		requestedModules.length > 0 ? pickBrandSystemModules(fullBrandSystem, requestedModules) : fullBrandSystem;
	const normalized =
		requestedModules.length > 0
			? pickBrandSystemModules(mergeV2Normalized(rawNormalized, fullBrandSystem), requestedModules)
			: mergeV2Normalized(rawNormalized, fullBrandSystem);
	if (heroUrl) normalized.hero_image_url = heroUrl;

	const summary = mapRefSummary(row as Row, goldenSlugs);
	const rawMeta = asObject(row.metadata);
	const brandName = str(rawMeta.brand_name) || summary.name || summary.title;

	return {
		slug,
		metadata: {
			...rawMeta,
			...summary,
			brand_name: brandName,
		},
		brand_system: brandSystem,
		normalized_brand_system: normalized,
		taste_card: str(row.taste_card),
		images: heroUrl ? [heroUrl] : [],
		hero_image_url: heroUrl,
		is_golden: goldenSlugs.has(slug),
		updated_at: iso(row.updated_at),
	};
}

/**
 * Fetches stored hero image bytes and metadata for HTTP caching/serving.
 */
export async function getSoraReferenceHero(
	slug: string,
): Promise<{ bytes: Uint8Array; mimeType: string; sha256: string } | null> {
	if (!isSafeSlug(slug)) return null;
	const [row] = await sql()`
		SELECT hero_bytes, hero_mime, hero_sha256
		FROM sora_references
		WHERE slug = ${slug} AND hero_bytes IS NOT NULL`;
	if (!row || !row.hero_bytes) return null;
	return {
		bytes: row.hero_bytes as Uint8Array,
		mimeType: str(row.hero_mime) || 'image/webp',
		sha256: str(row.hero_sha256),
	};
}

/**
 * Upserts a reference record and optional base64 hero image, preserving existing media when omitted.
 */
export async function upsertSoraReference(
	input: Record<string, unknown>,
	userId: number | null,
): Promise<{ slug: string; hero_sha256: string | null }> {
	const slug = str(input.slug).trim().toLowerCase();
	if (!isSafeSlug(slug)) {
		throw new SoraLabsError(400, `Invalid reference slug "${slug}".`);
	}

	const db = sql();
	const rawHero = typeof input.hero_base64 === 'string' && input.hero_base64.trim() ? input.hero_base64 : null;
	let heroBytes: Buffer | null = null;
	let heroMime: string | null = null;
	let heroSha: string | null = null;

	if (rawHero) {
		const decoded = decodeBase64Hero(rawHero);
		const detected = detectImageMime(decoded);
		if (!detected) {
			throw new SoraLabsError(400, 'Hero image must be a valid WebP, PNG, or JPEG.');
		}
		heroBytes = Buffer.from(decoded);
		heroMime = detected;
		heroSha = createHash('sha256').update(decoded).digest('hex');
	} else {
		const [existing] = await db`SELECT hero_sha256 FROM sora_references WHERE slug = ${slug}`;
		heroSha = existing ? strNull(existing.hero_sha256) : null;
	}

	const heroUrl = heroUrlFor(slug, heroSha);
	const normalizedBrand = { ...asObject(input.normalized_brand_system) };
	if (heroUrl) normalizedBrand.hero_image_url = heroUrl;

	const tags = asStringArray(input.tags);
	const metadata = { ...asObject(input.metadata) };
	const specSha = strNull(input.spec_sha256);
	if (specSha) metadata.spec_sha256 = specSha;
	const brandSystem = asObject(input.brand_system);

	const name = str(input.name) || str(metadata.name) || prettifyId(slug);
	const title = str(input.title) || str(metadata.title) || name;
	const sourceUrl = str(input.source_url) || str(input.url) || str(metadata.source_url) || str(metadata.url);
	const vertical = str(input.vertical) || str(metadata.vertical) || 'general';
	const tier = str(input.tier) || str(metadata.tier) || 'standard';
	const mode = str(input.mode) || str(metadata.mode) || 'dark';
	const summary = str(input.summary) || str(metadata.summary) || str(metadata.tagline);
	const bestFor = str(input.best_for) || str(metadata.best_for);
	const groundHex = strNull(input.ground_hex ?? metadata.ground_hex);
	const surfaceHex = strNull(input.surface_hex ?? metadata.surface_hex);
	const inkHex = strNull(input.ink_hex ?? metadata.ink_hex);
	const accentHex = strNull(input.accent_hex ?? metadata.accent_hex);
	const tasteCard = str(input.taste_card);

	await db`
		INSERT INTO sora_references (
			slug, name, title, source_url, vertical, tier, mode, summary, best_for,
			ground_hex, surface_hex, ink_hex, accent_hex,
			tags, metadata, brand_system, normalized_brand_system, taste_card,
			hero_mime, hero_sha256, hero_bytes, updated_by, updated_at
		) VALUES (
			${slug}, ${name}, ${title}, ${sourceUrl}, ${vertical}, ${tier}, ${mode}, ${summary}, ${bestFor},
			${groundHex}, ${surfaceHex}, ${inkHex}, ${accentHex},
			${db.json(tags as never)}, ${db.json(metadata as never)}, ${db.json(brandSystem as never)}, ${db.json(normalizedBrand as never)}, ${tasteCard},
			${heroMime}, ${heroSha}, ${heroBytes}, ${userId}, now()
		)
		ON CONFLICT (slug) DO UPDATE SET
			name = EXCLUDED.name,
			title = EXCLUDED.title,
			source_url = EXCLUDED.source_url,
			vertical = EXCLUDED.vertical,
			tier = EXCLUDED.tier,
			mode = EXCLUDED.mode,
			summary = EXCLUDED.summary,
			best_for = EXCLUDED.best_for,
			ground_hex = EXCLUDED.ground_hex,
			surface_hex = EXCLUDED.surface_hex,
			ink_hex = EXCLUDED.ink_hex,
			accent_hex = EXCLUDED.accent_hex,
			tags = EXCLUDED.tags,
			metadata = EXCLUDED.metadata,
			brand_system = EXCLUDED.brand_system,
			normalized_brand_system = EXCLUDED.normalized_brand_system,
			taste_card = EXCLUDED.taste_card,
			hero_mime = COALESCE(EXCLUDED.hero_mime, sora_references.hero_mime),
			hero_sha256 = COALESCE(EXCLUDED.hero_sha256, sora_references.hero_sha256),
			hero_bytes = COALESCE(EXCLUDED.hero_bytes, sora_references.hero_bytes),
			updated_by = EXCLUDED.updated_by,
			updated_at = now()`;

	return { slug, hero_sha256: heroSha };
}

/**
 * Returns a hash manifest so the local sync CLI can push only changed references and assets.
 */
export async function getSyncManifest(): Promise<{
	references: Record<string, { hero_sha256: string | null; updated_at: string }>;
	tournament_id: string | null;
	vote_count: number;
}> {
	const db = sql();
	const refs = await db`SELECT slug, hero_sha256, updated_at FROM sora_references ORDER BY slug ASC`;
	const [voteCount] = await db`SELECT COUNT(*)::int AS count FROM sora_votes`;
	const latest = await loadLatestTournamentRow();

	const references: Record<string, { hero_sha256: string | null; updated_at: string }> = {};
	for (const r of refs) {
		references[str(r.slug)] = {
			hero_sha256: strNull(r.hero_sha256),
			updated_at: iso(r.updated_at),
		};
	}

	return {
		references,
		tournament_id: latest ? str(latest.id) : null,
		vote_count: Number(voteCount?.count ?? 0),
	};
}

/**
 * Lists vote events ordered chronologically, optionally filtered by source and timestamp.
 */
export async function listSoraVotes(opts?: { source?: SoraVoteSource; since?: string }): Promise<SoraVoteEvent[]> {
	const db = sql();
	const source = opts?.source;
	const since = opts?.since && Number.isFinite(Date.parse(opts.since)) ? new Date(opts.since) : null;

	const rows =
		source && since
			? await db`SELECT * FROM sora_votes WHERE vote_source = ${source} AND voted_at >= ${since} ORDER BY voted_at ASC, event_id ASC`
			: source
				? await db`SELECT * FROM sora_votes WHERE vote_source = ${source} ORDER BY voted_at ASC, event_id ASC`
				: since
					? await db`SELECT * FROM sora_votes WHERE voted_at >= ${since} ORDER BY voted_at ASC, event_id ASC`
					: await db`SELECT * FROM sora_votes ORDER BY voted_at ASC, event_id ASC`;

	return rows.map((r) => mapVoteRow(r as Row));
}

/**
 * Records a live human expert vote bound strictly to the authenticated Portal user.
 */
export async function recordSoraVote(
	body: Record<string, unknown>,
	user: User,
): Promise<{
	ok: true;
	recorded_id: string;
	inserted: boolean;
	total_votes: number;
	event: SoraVoteEvent;
	leaderboard: SoraLeaderboardRow[];
}> {
	let event: SoraVoteEvent;
	try {
		event = normalizeIncomingVote(body, actorFromUser(user));
	} catch (err) {
		throw new SoraLabsError(400, err instanceof Error ? err.message : 'Invalid vote payload.');
	}

	const db = sql();
	const res = await db`
		INSERT INTO sora_votes (
			event_id, voter_user_id, expert_id, expert_name, expert_role, vote_source,
			mode, subject_type, scenario_id, pair_id, winner_id, loser_id, candidate_id,
			verdict, reason_tags, comment, voted_at
		) VALUES (
			${event.event_id}, ${event.voter_user_id}, ${event.expert_id}, ${event.expert_name}, ${event.expert_role}, 'human_expert',
			${event.mode}, ${event.subject_type}, ${event.scenario_id}, ${event.pair_id}, ${event.winner_id}, ${event.loser_id}, ${event.candidate_id},
			${event.verdict}, ${db.json(event.reason_tags as never)}, ${event.comment}, ${new Date(event.voted_at)}
		)
		ON CONFLICT (event_id) DO NOTHING`;

	const lb = await getSoraLeaderboard('human_expert');
	return {
		ok: true,
		recorded_id: event.event_id,
		inserted: res.count > 0,
		total_votes: lb.human_expert_votes,
		event,
		leaderboard: lb.human_rankings,
	};
}

/**
 * Bulk imports historical human_expert and ai_judge votes idempotently by event_id.
 */
export async function importSoraVotes(
	events: Array<Record<string, unknown>>,
	user: User,
): Promise<{ imported: number; skipped: number; total_votes: number }> {
	const db = sql();
	let imported = 0;
	let skipped = 0;

	for (const raw of events) {
		if (!raw || typeof raw !== 'object') {
			skipped += 1;
			continue;
		}
		const rawSource = str(raw.vote_source).trim().toLowerCase();
		const rawRole = str(raw.expert_role).trim().toLowerCase();
		const voteSource: SoraVoteSource =
			rawSource === 'ai_judge' || rawRole === 'ai_judge' ? 'ai_judge' : 'human_expert';

		const rawExpert = str(raw.expert_id).trim() || (voteSource === 'ai_judge' ? 'forensic' : actorFromUser(user).expertId);
		const expertName = str(raw.expert_name).trim() || (voteSource === 'ai_judge' ? 'AI Judge' : prettifyId(rawExpert));
		const expertRole = strNull(raw.expert_role) ?? (voteSource === 'ai_judge' ? 'ai_judge' : 'expert');

		let event: SoraVoteEvent;
		try {
			event = normalizeIncomingVote(raw, {
				userId: voteSource === 'human_expert' ? user.id : null,
				expertId: rawExpert,
				expertName,
				expertRole,
				voteSource,
			});
		} catch {
			skipped += 1;
			continue;
		}

		const res = await db`
			INSERT INTO sora_votes (
				event_id, voter_user_id, expert_id, expert_name, expert_role, vote_source,
				mode, subject_type, scenario_id, pair_id, winner_id, loser_id, candidate_id,
				verdict, reason_tags, comment, voted_at
			) VALUES (
				${event.event_id}, ${event.voter_user_id}, ${event.expert_id}, ${event.expert_name}, ${event.expert_role}, ${event.vote_source},
				${event.mode}, ${event.subject_type}, ${event.scenario_id}, ${event.pair_id}, ${event.winner_id}, ${event.loser_id}, ${event.candidate_id},
				${event.verdict}, ${db.json(event.reason_tags as never)}, ${event.comment}, ${new Date(event.voted_at)}
			)
			ON CONFLICT (event_id) DO NOTHING`;

		if (res.count > 0) imported += 1;
		else skipped += 1;
	}

	const [countRow] = await db`SELECT COUNT(*)::int AS count FROM sora_votes`;
	return { imported, skipped, total_votes: Number(countRow?.count ?? 0) };
}

/**
 * Stores a tournament snapshot and marks it as the latest active bracket.
 */
export async function upsertSoraTournament(
	payload: Record<string, unknown>,
	userId: number | null,
): Promise<{ id: string; golden_count: number; champion_slug: string | null }> {
	const id = str(payload.tournament_id || payload.id).trim() || `tour-${Date.now()}`;
	const judgeMode = str(payload.judge_mode || payload.judge).trim() || 'forensic';
	const totalCandidates = Number.isFinite(Number(payload.total_candidates)) ? Number(payload.total_candidates) : 0;
	const podSize = Number.isFinite(Number(payload.pod_size)) ? Number(payload.pod_size) : 10;

	const rawChampion = payload.champion && typeof payload.champion === 'object' ? (payload.champion as Record<string, unknown>) : null;
	const championSlug =
		strNull(payload.champion_slug) ??
		strNull(rawChampion?.slug) ??
		(typeof rawChampion?.id === 'string' && rawChampion.id.startsWith('ref:') ? rawChampion.id.slice(4) : null);

	const goldenCount = Array.isArray(payload.golden_winners) ? payload.golden_winners.length : 0;
	const db = sql();

	await db.begin(async (tx) => {
		const q = tx as unknown as typeof db;
		await q`UPDATE sora_tournaments SET is_latest = false WHERE is_latest = true AND id <> ${id}`;
		await q`
			INSERT INTO sora_tournaments (
				id, is_latest, judge_mode, total_candidates, pod_size, champion_slug, payload, created_by, updated_at
			) VALUES (
				${id}, true, ${judgeMode}, ${totalCandidates}, ${podSize}, ${championSlug}, ${db.json(payload as never)}, ${userId}, now()
			)
			ON CONFLICT (id) DO UPDATE SET
				is_latest = true,
				judge_mode = EXCLUDED.judge_mode,
				total_candidates = EXCLUDED.total_candidates,
				pod_size = EXCLUDED.pod_size,
				champion_slug = EXCLUDED.champion_slug,
				payload = EXCLUDED.payload,
				created_by = EXCLUDED.created_by,
				updated_at = now()`;
	});

	return { id, golden_count: goldenCount, champion_slug: championSlug };
}

/**
 * Computes separated human_expert and ai_judge Glicko-2 rankings, coach digest, and disagreements.
 */
export async function getSoraLeaderboard(
	scope: 'all' | 'human_expert' | 'ai_judge' = 'all',
): Promise<SoraLeaderboardResponse> {
	const [latest, votes] = await Promise.all([loadLatestTournamentRow(), listSoraVotes()]);
	const goldenSlugs = resolveGoldenSlugSet(latest ? asObject(latest.payload) : null);
	const refs = await loadRefSummaries(goldenSlugs);
	const refById = new Map<string, SoraReferenceSummary>();
	for (const ref of refs) {
		refById.set(ref.id, ref);
		refById.set(ref.slug, ref);
	}

	const humanVotes = votes.filter((v) => v.vote_source === 'human_expert');
	const aiVotes = votes.filter((v) => v.vote_source === 'ai_judge');

	const humanRankings = enrichRankings(computeGlickoLeaderboard(humanVotes), refById);
	const aiRankings = enrichRankings(computeGlickoLeaderboard(aiVotes), refById);
	const allRankings =
		scope === 'human_expert'
			? humanRankings
			: scope === 'ai_judge'
				? aiRankings
				: enrichRankings(computeGlickoLeaderboard(votes), refById);

	return {
		total_votes: votes.length,
		human_expert_votes: humanVotes.length,
		ai_judge_votes: aiVotes.length,
		experts: deriveExperts(votes),
		rankings: allRankings,
		human_rankings: humanRankings,
		ai_rankings: aiRankings,
		coach_digest: buildRejectionCoach(humanVotes.length > 0 ? humanVotes : votes),
		disagreements: buildHumanVsAiDisagreements(votes),
	};
}

/**
 * Returns the latest tournament enriched with live hero URLs and human/AI Glicko ratings.
 */
export async function getSoraTournament(): Promise<SoraTournamentResponse> {
	const latest = await loadLatestTournamentRow();
	if (!latest) {
		return {
			has_tournament: false,
			tournament_id: null,
			judge_mode: null,
			total_candidates: 0,
			pod_size: 10,
			champion_slug: null,
			champion: null,
			human_champion: null,
			golden_winners: [],
			pods: [],
			matches: [],
			updated_at: null,
			payload: null,
		};
	}

	const payload = asObject(latest.payload);
	const goldenSlugs = resolveGoldenSlugSet(payload);
	const [refs, lb] = await Promise.all([loadRefSummaries(goldenSlugs), getSoraLeaderboard('all')]);
	const refBySlug = new Map(refs.map((r) => [r.slug, r]));
	const humanById = new Map(lb.human_rankings.map((r) => [r.id, r]));
	const aiById = new Map(lb.ai_rankings.map((r) => [r.id, r]));

	const enrichEntry = (entry: Record<string, unknown>): Record<string, unknown> => {
		const slug =
			strNull(entry.slug) ??
			(typeof entry.id === 'string' && entry.id.startsWith('ref:') ? entry.id.slice(4) : null);
		const ref = slug ? refBySlug.get(slug) : undefined;
		const id = strNull(entry.id) ?? (slug ? `ref:${slug}` : null);
		const humanRow = id ? humanById.get(id) : undefined;
		const aiRow = id ? aiById.get(id) : undefined;
		const heroUrl = ref?.hero_image_url ?? strNull(entry.hero_image_url) ?? strNull(entry.image_url);
		return {
			...entry,
			slug,
			id,
			hero_image_url: heroUrl,
			image_url: heroUrl,
			human_mu: humanRow?.mu ?? null,
			ai_mu: aiRow?.mu ?? null,
		};
	};

	const rawWinners = Array.isArray(payload.golden_winners) ? payload.golden_winners : [];
	const goldenWinners = rawWinners
		.filter((w): w is Record<string, unknown> => Boolean(w) && typeof w === 'object')
		.map(enrichEntry);

	const rawChampion =
		payload.champion && typeof payload.champion === 'object' ? (payload.champion as Record<string, unknown>) : goldenWinners[0] ?? null;
	const champion = rawChampion ? enrichEntry(rawChampion) : null;

	const pods = Array.isArray(payload.pods)
		? payload.pods.filter((p): p is Record<string, unknown> => Boolean(p) && typeof p === 'object')
		: [];
	const matches = Array.isArray(payload.matches)
		? payload.matches.filter((m): m is Record<string, unknown> => Boolean(m) && typeof m === 'object')
		: [];

	return {
		has_tournament: true,
		tournament_id: str(latest.id),
		judge_mode: str(latest.judge_mode),
		total_candidates: Number(latest.total_candidates ?? 0),
		pod_size: Number(latest.pod_size ?? 10),
		champion_slug: strNull(latest.champion_slug),
		champion,
		human_champion: lb.human_rankings[0] ?? null,
		golden_winners: goldenWinners,
		pods,
		matches,
		updated_at: iso(latest.updated_at),
		payload,
	};
}

/**
 * Builds the voting deck for a user, excluding items they have already voted on unless reset.
 */
export async function getSoraDeck(opts: {
	mode: string;
	pool?: string;
	vertical?: string;
	reset?: boolean;
	user: User;
}): Promise<SoraDeckResponse> {
	const rawMode = (opts.mode || '').trim().toLowerCase();
	const rawPool = (opts.pool || '').trim().toLowerCase();
	const vertical = (opts.vertical || '').trim().toLowerCase();

	const db = sql();
	const [latest, userVotes] = await Promise.all([
		loadLatestTournamentRow(),
		db`
			SELECT mode, pair_id, winner_id, loser_id, candidate_id
			FROM sora_votes
			WHERE voter_user_id = ${opts.user.id}`,
	]);

	const votedPairKeys = new Set<string>();
	const votedSingleIds = new Set<string>();
	for (const r of userVotes) {
		const m = str(r.mode);
		if (m === 'pairwise') {
			const pid = strNull(r.pair_id);
			const wid = strNull(r.winner_id);
			const lid = strNull(r.loser_id);
			if (pid) votedPairKeys.add(pid);
			if (wid && lid) votedPairKeys.add([wid, lid].sort().join('||'));
		} else {
			const cid = strNull(r.candidate_id);
			if (cid) {
				votedSingleIds.add(cid);
				if (cid.startsWith('ref:')) votedSingleIds.add(cid.slice(4));
			}
		}
	}

	const payload = latest ? asObject(latest.payload) : null;
	const goldenSlugs = resolveGoldenSlugSet(payload);
	let refs = await loadRefSummaries(goldenSlugs);
	if (vertical) refs = refs.filter((r) => r.vertical.toLowerCase() === vertical);

	if (rawMode === 'golden10' || rawPool === 'golden10') {
		return buildGolden10DeckFromData(payload, refs, votedPairKeys, Boolean(opts.reset));
	}
	if (rawMode === 'single' || rawMode === 'triage' || rawMode === 'single_swipe') {
		return buildSingleDeckFromData(refs, votedSingleIds);
	}
	return buildPairwiseDeckFromData(refs, votedPairKeys);
}

function extractPaletteFromRow(r: Row): string[] {
	const out: string[] = [];
	const pushHex = (val: unknown) => {
		if (typeof val !== 'string') return;
		const trimmed = val.trim().toLowerCase();
		if (!trimmed || !/^#[0-9a-f]{3,8}$/i.test(trimmed)) return;
		if (!out.includes(trimmed) && out.length < 5) out.push(trimmed);
	};

	pushHex(r.ground_hex);
	pushHex(r.surface_hex);
	pushHex(r.ink_hex);
	pushHex(r.accent_hex);

	const baseline = asObject(r.bs_colours_baseline);
	for (const v of Object.values(baseline)) pushHex(v);
	const families = asObject(r.bs_colours_families);
	for (const arr of Object.values(families)) {
		if (Array.isArray(arr)) {
			for (const hex of arr) pushHex(hex);
		}
	}
	return out;
}

function extractFontString(raw: unknown): string {
	if (typeof raw === 'string') return raw.trim();
	const obj = asObject(raw);
	return str(obj.family) || str(obj.name) || str(obj.font);
}

/**
 * Searches synced Sora references using semantic mood expansion, OKLab color matching, live Glicko scores, and Style-Graph neighbors.
 */
export async function searchSoraMoodboard(opts: {
	prompt: string;
	mode?: string | null;
	vertical?: string | null;
	targetColor?: string | null;
	similarTo?: string | null;
	limit?: number;
	includeDiscovery?: boolean;
}): Promise<SoraSearchResponse> {
	const db = sql();
	const [latest, votes, rows] = await Promise.all([
		loadLatestTournamentRow(),
		listSoraVotes(),
		db`
			SELECT slug, name, title, source_url, vertical, tier, mode, summary, best_for,
			       ground_hex, surface_hex, ink_hex, accent_hex, tags, hero_sha256,
			       brand_system->>'schema_version' AS bs_schema_version,
			       brand_system->>'llm_enriched' AS bs_llm_enriched,
			       brand_system->'profile' AS bs_profile,
			       brand_system->'overview' AS bs_overview,
			       brand_system->'brand_identity'->'keywords' AS bs_keywords,
			       brand_system->'brand_identity'->'style_classification'->>'primary' AS bs_style_primary,
			       brand_system->'brand_identity'->>'executive_synthesis' AS bs_exec_synthesis,
			       brand_system->'typography'->'highlights' AS bs_typo_highlights,
			       brand_system->'typography'->'titles'->0->>'font_family' AS bs_title_font,
			       brand_system->'typography'->'display' AS bs_font_display,
			       brand_system->'typography'->'body' AS bs_font_body,
			       brand_system->'typography'->'mono' AS bs_font_mono,
			       brand_system->'typography'->'families' AS bs_font_families,
			       brand_system->'colours'->'baseline' AS bs_colours_baseline,
			       brand_system->'colours'->'baseline_families' AS bs_colours_families,
			       CASE
			         WHEN jsonb_typeof(brand_system->'page_sections') = 'array'
			         THEN jsonb_array_length(brand_system->'page_sections')
			         ELSE 0
			       END AS bs_sections_count
			FROM sora_references
			ORDER BY tier = 'gold' DESC, title ASC, slug ASC`,
	]);

	const goldenSlugs = resolveGoldenSlugSet(latest ? asObject(latest.payload) : null);
	const humanVotes = votes.filter((v) => v.vote_source === 'human_expert');
	const aiVotes = votes.filter((v) => v.vote_source === 'ai_judge');

	const humanById = new Map(computeGlickoLeaderboard(humanVotes).map((r) => [r.id, r.mu]));
	const aiById = new Map(computeGlickoLeaderboard(aiVotes).map((r) => [r.id, r.mu]));

	const candidates: SoraSearchCandidate[] = rows.map((rawRow) => {
		const r = rawRow as Row;
		const slug = str(r.slug);
		const refId = `ref:${slug}`;
		const profile = asObject(r.bs_profile);
		const overview = asObject(r.bs_overview);
		const typoHighlights = asObject(r.bs_typo_highlights);
		const families = Array.isArray(r.bs_font_families) ? r.bs_font_families : [];
		const displayFont =
			extractFontString(typoHighlights.display_font) ||
			extractFontString(r.bs_font_display) ||
			str(r.bs_title_font) ||
			extractFontString(families[0]);
		const bodyFont =
			extractFontString(typoHighlights.body_font) ||
			extractFontString(r.bs_font_body) ||
			extractFontString(families[1] ?? families[0]);
		const monoCandidate = families.find((f) =>
			/mono|code|courier|console|jetbrains|berkeley|fira|plex/i.test(extractFontString(f)),
		);
		const monoFont =
			extractFontString(typoHighlights.mono_font) ||
			extractFontString(r.bs_font_mono) ||
			extractFontString(monoCandidate);
		const schemaVersion = Number.isFinite(Number(r.bs_schema_version)) ? Number(r.bs_schema_version) : 1;
		const llmEnriched = str(r.bs_llm_enriched).toLowerCase() === 'true';
		const moodTags = Array.isArray(profile.mood)
			? profile.mood.filter((m): m is string => typeof m === 'string')
			: [];
		const keywordTags = Array.isArray(r.bs_keywords)
			? r.bs_keywords.filter((k): k is string => typeof k === 'string')
			: [];
		const palette5 = extractPaletteFromRow(r);
		const sectionsCount = Number(r.bs_sections_count ?? 0);

		let richness = 0;
		if (schemaVersion >= 2) richness += 0.4;
		if (llmEnriched) richness += 0.25;
		if (sectionsCount >= 3) richness += 0.15;
		if (palette5.length >= 4) richness += 0.1;
		if (displayFont || bodyFont || monoFont) richness += 0.1;

		return {
			slug,
			brand_name: str(r.name) || str(r.title) || str(profile.brand_name) || prettifyId(slug),
			title: str(r.title) || str(r.name) || prettifyId(slug),
			source_url: str(r.source_url),
			vertical: str(r.vertical) || str(profile.vertical) || 'general',
			tier: str(r.tier) || 'standard',
			mode: str(r.mode) || str(profile.mode) || str(overview.mode) || 'dark',
			summary: str(r.summary) || str(r.bs_exec_synthesis),
			best_for: str(r.best_for),
			tags: [...new Set([...asStringArray(r.tags), ...moodTags, ...keywordTags])],
			ground_hex: strNull(r.ground_hex),
			surface_hex: strNull(r.surface_hex),
			ink_hex: strNull(r.ink_hex),
			accent_hex: strNull(r.accent_hex),
			palette_5: palette5,
			style_primary:
				str(r.bs_style_primary) ||
				str(profile.style_primary) ||
				str(overview.archetype) ||
				str(overview.style_primary),
			display_font: displayFont,
			body_font: bodyFont,
			mono_font: monoFont,
			hero_image_url: heroUrlFor(slug, strNull(r.hero_sha256)),
			schema_version: schemaVersion,
			llm_enriched: llmEnriched,
			human_mu: humanById.get(refId) ?? humanById.get(slug) ?? null,
			ai_mu: aiById.get(refId) ?? aiById.get(slug) ?? null,
			is_golden: goldenSlugs.has(slug),
			richness_score: Math.min(1, richness),
		};
	});

	const rawMode = (opts.mode ?? '').trim().toLowerCase();
	const mode: 'dark' | 'light' | null = rawMode === 'dark' || rawMode === 'light' ? rawMode : null;

	return searchSoraReferences(candidates, opts.prompt, {
		mode,
		vertical: opts.vertical ?? null,
		targetColor: opts.targetColor ?? null,
		similarTo: opts.similarTo ?? null,
		limit: opts.limit,
		includeDiscovery: opts.includeDiscovery,
	});
}
