export const SORA_REJECTION_TAGS = [
	'typography_scale',
	'spacing_rhythm',
	'color_slop',
	'contrast',
	'layout_overflow',
	'slop_copy',
	'hierarchy',
	'mobile_fit',
] as const;

export const COACH_HINTS: Record<string, string> = {
	typography_scale:
		'Tighten type hierarchy: separate display/heading scale from body size, enforce tabular numerals on metrics, and cap line lengths.',
	spacing_rhythm:
		'Restore consistent 4/8px spacing cadence across card padding, section gaps, and stack rhythm.',
	color_slop:
		'Eliminate generic purple/cyan neon gradients and keep surface palette grounded in restrained semantic tokens.',
	contrast:
		'Increase foreground-to-surface contrast to meet WCAG AA (>= 4.5:1 body, >= 3:1 UI controls) in both Light and Dark themes.',
	layout_overflow:
		'Fix horizontal overflow, clipped text, or pinched headers using container queries and responsive wrapping.',
	slop_copy:
		'Replace filler marketing buzzwords with concrete product copy, real labels, and concise domain terminology.',
	hierarchy:
		'Establish one clear focal anchor per viewport and demote secondary controls so primary actions read immediately.',
	mobile_fit:
		'Adapt layouts cleanly down to 390px/320px with full-width or equal-width footers and 44px+ touch targets.',
};

export type SoraVoteSource = 'human_expert' | 'ai_judge';
export type SoraVoteMode = 'pairwise' | 'single_swipe';
export type SoraVoteVerdict = 'approve' | 'reject' | 'super_like' | 'tie' | 'left' | 'right';
export type SoraSubjectType = 'reference' | 'sora_gen';

export type SoraVoteEvent = {
	event_id: string;
	voter_user_id: number | null;
	expert_id: string;
	expert_name: string;
	expert_role: string | null;
	vote_source: SoraVoteSource;
	mode: SoraVoteMode;
	subject_type: SoraSubjectType;
	scenario_id: string | null;
	pair_id: string | null;
	winner_id: string | null;
	loser_id: string | null;
	candidate_id: string | null;
	verdict: SoraVoteVerdict;
	reason_tags: string[];
	comment: string;
	voted_at: string;
};

export type SoraReferenceSummary = {
	id: string;
	slug: string;
	name: string;
	title: string;
	source_url: string;
	vertical: string;
	tier: string;
	mode: string;
	summary: string;
	best_for: string;
	ground_hex: string | null;
	surface_hex: string | null;
	ink_hex: string | null;
	accent_hex: string | null;
	tags: string[];
	hero_image_url: string | null;
	is_golden: boolean;
	updated_at: string;
};

export type SoraReferenceDetail = {
	slug: string;
	metadata: Record<string, unknown> | null;
	brand_system: Record<string, unknown>;
	normalized_brand_system: Record<string, unknown>;
	taste_card: string;
	images: string[];
	hero_image_url: string | null;
	is_golden: boolean;
	updated_at: string;
};

export type SoraLeaderboardRow = {
	id: string;
	subject_type: SoraSubjectType | null;
	name: string;
	vertical: string;
	hero_image_url: string | null;
	is_golden: boolean;
	mu: number;
	phi: number;
	sigma: number;
	ci_low: number;
	ci_high: number;
	win_rate: number;
	wins: number;
	losses: number;
	ties: number;
	approvals: number;
	rejections: number;
	super_likes: number;
	total_matches: number;
	tier: 'strong' | 'good' | 'related' | 'discovery';
};

export type SoraCoachItem = {
	tag: string;
	count: number;
	share: number;
	affected_subjects: string[];
	scenarios: string[];
	hint: string;
	recommendation: string;
};

export type SoraDisagreementItem = {
	id: string;
	scenario_id: string;
	expert_winner: string;
	llm_winner: string;
	item_a: string;
	item_b: string;
	expert_split: string;
	expert_votes: {
		total: number;
		winner_votes: number;
		counts: Record<string, number>;
	};
	reason_tags: string[];
	top_reasons: string[];
};

export type SoraExpertStat = {
	expert_id: string;
	expert_name: string;
	expert_role: string | null;
	vote_source: SoraVoteSource;
	votes: number;
	pairwise: number;
	single_swipe: number;
};

export type SoraLeaderboardResponse = {
	total_votes: number;
	human_expert_votes: number;
	ai_judge_votes: number;
	experts: SoraExpertStat[];
	rankings: SoraLeaderboardRow[];
	human_rankings: SoraLeaderboardRow[];
	ai_rankings: SoraLeaderboardRow[];
	coach_digest: SoraCoachItem[];
	disagreements: SoraDisagreementItem[];
};

export type SoraDeckCard = {
	id: string;
	label: string;
	rank?: number;
	generation: string;
	generation_id: string;
	slug: string | null;
	title: string;
	subtitle: string;
	vertical: string;
	tier: string;
	mode: string;
	ground_hex: string | null;
	accent_hex: string | null;
	tags: string[];
	url: string;
	image_url: string | null;
	preview_image_url: string | null;
	hero_image_url: string | null;
	diagnostics_count: number;
	score: number | null;
	subject_type: SoraSubjectType;
	scenario_id: string | null;
};

export type SoraDeckPair = {
	id: string;
	pair_id: string;
	scenario_id: string;
	subject_type: SoraSubjectType;
	scenario_title: string;
	prompt: string;
	modality: string;
	left: SoraDeckCard;
	right: SoraDeckCard;
};

export type SoraDeckResponse = {
	mode: string;
	pool?: string;
	has_tournament?: boolean;
	total: number;
	remaining: number;
	cards: SoraDeckCard[];
	pairs: SoraDeckPair[];
	champion?: SoraDeckCard | null;
};

export type SoraTournamentResponse = {
	has_tournament: boolean;
	tournament_id: string | null;
	judge_mode: string | null;
	total_candidates: number;
	pod_size: number;
	champion_slug: string | null;
	champion: Record<string, unknown> | null;
	human_champion: SoraLeaderboardRow | null;
	golden_winners: Array<Record<string, unknown>>;
	pods: Array<Record<string, unknown>>;
	matches: Array<Record<string, unknown>>;
	updated_at: string | null;
	payload: Record<string, unknown> | null;
};

export type SoraHealthResponse = {
	ok: true;
	status: 'online';
	references_count: number;
	votes_count: number;
	human_votes_count: number;
	ai_votes_count: number;
	has_tournament: boolean;
	latest_tournament_id: string | null;
	golden_count: number;
};

const VALID_MODES = new Set<SoraVoteMode>(['pairwise', 'single_swipe']);
const VALID_VERDICTS = new Set<SoraVoteVerdict>(['approve', 'reject', 'super_like', 'tie', 'left', 'right']);
const SINGLE_SWIPE_VERDICTS = new Set<SoraVoteVerdict>(['approve', 'reject', 'super_like']);
const VALID_SUBJECT_TYPES = new Set<SoraSubjectType>(['reference', 'sora_gen']);

const GLICKO_SCALE = 173.7178;
const DEFAULT_MU = 1500;
const DEFAULT_PHI = 350;
const DEFAULT_SIGMA = 0.06;
const DEFAULT_TAU = 0.5;
const GLICKO_EPSILON = 1e-6;

/**
 * Normalizes an expert identifier into a safe lowercase slug.
 */
export function sanitizeExpertId(raw: string): string {
	if (typeof raw !== 'string') {
		throw new Error('expert_id must be a non-empty string');
	}
	const trimmed = raw.trim().toLowerCase();
	if (!trimmed) {
		throw new Error('expert_id must not be empty');
	}
	const sanitized = trimmed.replace(/[^a-z0-9_-]/g, '-');
	if (!/[a-z0-9]/.test(sanitized)) {
		throw new Error('expert_id must contain at least one alphanumeric character');
	}
	return sanitized;
}

/**
 * Validates that a reference slug contains only safe URL/path characters.
 */
export function isSafeSlug(slug: string): boolean {
	return /^[a-z0-9][a-z0-9_-]{0,120}$/.test(slug);
}

/**
 * Returns true when a hex color has relative luminance above 0.55.
 */
export function isLightHex(hex: string | null | undefined): boolean {
	if (!hex || typeof hex !== 'string') return false;
	const clean = hex.trim().replace(/^#/, '');
	let r: number;
	let g: number;
	let b: number;
	if (/^[0-9a-fA-F]{3}$/.test(clean)) {
		r = parseInt(clean[0] + clean[0], 16);
		g = parseInt(clean[1] + clean[1], 16);
		b = parseInt(clean[2] + clean[2], 16);
	} else if (/^[0-9a-fA-F]{6}$/.test(clean)) {
		r = parseInt(clean.slice(0, 2), 16);
		g = parseInt(clean.slice(2, 4), 16);
		b = parseInt(clean.slice(4, 6), 16);
	} else {
		return false;
	}
	const toLinear = (c: number) => {
		const s = c / 255;
		return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
	};
	const lum = 0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b);
	return lum > 0.55;
}

/**
 * Detects WebP, PNG, or JPEG MIME type strictly from leading magic bytes.
 */
export function detectImageMime(bytes: Uint8Array): 'image/webp' | 'image/png' | 'image/jpeg' | null {
	if (!bytes || bytes.length < 12) return null;
	if (
		bytes[0] === 0x52 &&
		bytes[1] === 0x49 &&
		bytes[2] === 0x46 &&
		bytes[3] === 0x46 &&
		bytes[8] === 0x57 &&
		bytes[9] === 0x45 &&
		bytes[10] === 0x42 &&
		bytes[11] === 0x50
	) {
		return 'image/webp';
	}
	if (bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47) {
		return 'image/png';
	}
	if (bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
		return 'image/jpeg';
	}
	return null;
}

function compareVoteOrder(a: SoraVoteEvent, b: SoraVoteEvent): number {
	const tsA = String(a?.voted_at ?? '');
	const tsB = String(b?.voted_at ?? '');
	if (tsA !== tsB) return tsA < tsB ? -1 : 1;
	const idA = String(a?.event_id ?? '');
	const idB = String(b?.event_id ?? '');
	if (idA !== idB) return idA < idB ? -1 : 1;
	return 0;
}

function glickoG(phi: number): number {
	return 1 / Math.sqrt(1 + (3 * phi * phi) / (Math.PI * Math.PI));
}

function glickoE(mu: number, oppMu: number, oppPhi: number): number {
	return 1 / (1 + Math.exp(-glickoG(oppPhi) * (mu - oppMu)));
}

function solveVolatility(phi: number, sigma: number, v: number, delta: number, tau: number): number {
	const a = Math.log(sigma * sigma);
	const phiSq = phi * phi;
	const deltaSq = delta * delta;
	const tauSq = tau * tau;

	const f = (x: number) => {
		const ex = Math.exp(x);
		const denom = phiSq + v + ex;
		return (ex * (deltaSq - phiSq - v - ex)) / (2 * denom * denom) - (x - a) / tauSq;
	};

	let A = a;
	let B: number;
	if (deltaSq > phiSq + v) {
		B = Math.log(deltaSq - phiSq - v);
	} else {
		let k = 1;
		while (f(a - k * tau) < 0 && k < 100) {
			k += 1;
		}
		B = a - k * tau;
	}

	let fA = f(A);
	let fB = f(B);
	let iter = 0;
	while (Math.abs(B - A) > GLICKO_EPSILON && iter < 100) {
		const C = A + ((A - B) * fA) / (fB - fA);
		const fC = f(C);
		if (fC * fB <= 0) {
			A = B;
			fA = fB;
		} else {
			fA /= 2;
		}
		B = C;
		fB = fC;
		iter += 1;
	}

	return Math.exp(A / 2);
}

type PlayerState = {
	id: string;
	subject_type: SoraSubjectType | null;
	rating: number;
	rd: number;
	sigma: number;
	wins: number;
	losses: number;
	ties: number;
	approvals: number;
	rejections: number;
	super_likes: number;
	total_matches: number;
};

type Encounter = {
	oppMu: number;
	oppPhi: number;
	score: number;
	weight?: number;
};

function updateGlicko2Player(player: PlayerState, encounters: Encounter[], tau: number): void {
	if (encounters.length === 0) return;

	const mu = (player.rating - DEFAULT_MU) / GLICKO_SCALE;
	const phi = player.rd / GLICKO_SCALE;

	let vInv = 0;
	let deltaSum = 0;
	for (const enc of encounters) {
		const weight = enc.weight ?? 1;
		const gPhi = glickoG(enc.oppPhi);
		const eVal = glickoE(mu, enc.oppMu, enc.oppPhi);
		vInv += weight * gPhi * gPhi * eVal * (1 - eVal);
		deltaSum += weight * gPhi * (enc.score - eVal);
	}

	if (vInv <= 0) return;
	const v = 1 / vInv;
	const delta = v * deltaSum;
	const sigmaPrime = solveVolatility(phi, player.sigma, v, delta, tau);
	const phiStar = Math.sqrt(phi * phi + sigmaPrime * sigmaPrime);
	const phiPrime = 1 / Math.sqrt(1 / (phiStar * phiStar) + 1 / v);
	const muPrime = mu + phiPrime * phiPrime * deltaSum;

	player.rating = DEFAULT_MU + GLICKO_SCALE * muPrime;
	player.rd = GLICKO_SCALE * phiPrime;
	player.sigma = sigmaPrime;
}

function getOrCreatePlayer(
	players: Map<string, PlayerState>,
	id: string,
	subjectType: SoraSubjectType | null,
): PlayerState {
	let entry = players.get(id);
	if (!entry) {
		entry = {
			id,
			subject_type: subjectType,
			rating: DEFAULT_MU,
			rd: DEFAULT_PHI,
			sigma: DEFAULT_SIGMA,
			wins: 0,
			losses: 0,
			ties: 0,
			approvals: 0,
			rejections: 0,
			super_likes: 0,
			total_matches: 0,
		};
		players.set(id, entry);
	} else if (subjectType && !entry.subject_type) {
		entry.subject_type = subjectType;
	}
	return entry;
}

function assignTasteTier(mu: number, totalMatches: number): 'strong' | 'good' | 'related' | 'discovery' {
	if (mu >= 1580 && totalMatches >= 2) return 'strong';
	if (mu >= 1500) return 'good';
	if (mu >= 1420) return 'related';
	return 'discovery';
}

/**
 * Computes Glicko-2 ratings, confidence intervals, and taste tiers from vote events.
 */
export function computeGlickoLeaderboard(
	votes: SoraVoteEvent[],
	options?: { tau?: number },
): Array<Omit<SoraLeaderboardRow, 'name' | 'vertical' | 'hero_image_url' | 'is_golden'>> {
	const rawTau = options?.tau;
	const tau = rawTau !== undefined && Number.isFinite(Number(rawTau)) ? Number(rawTau) : DEFAULT_TAU;
	const orderedVotes = [...(votes ?? [])].sort(compareVoteOrder);
	const players = new Map<string, PlayerState>();

	for (const vote of orderedVotes) {
		if (!vote) continue;
		if (vote.mode === 'pairwise' && vote.winner_id && vote.loser_id) {
			const winner = getOrCreatePlayer(players, vote.winner_id, vote.subject_type);
			const loser = getOrCreatePlayer(players, vote.loser_id, vote.subject_type);

			const isTie = vote.verdict === 'tie';
			const scoreW = isTie ? 0.5 : 1.0;
			const scoreL = isTie ? 0.5 : 0.0;

			const wMu = (winner.rating - DEFAULT_MU) / GLICKO_SCALE;
			const wPhi = winner.rd / GLICKO_SCALE;
			const lMu = (loser.rating - DEFAULT_MU) / GLICKO_SCALE;
			const lPhi = loser.rd / GLICKO_SCALE;

			updateGlicko2Player(winner, [{ oppMu: lMu, oppPhi: lPhi, score: scoreW }], tau);
			updateGlicko2Player(loser, [{ oppMu: wMu, oppPhi: wPhi, score: scoreL }], tau);

			if (isTie) {
				winner.ties += 1;
				loser.ties += 1;
			} else {
				winner.wins += 1;
				loser.losses += 1;
			}
			winner.total_matches += 1;
			loser.total_matches += 1;
		} else if (vote.mode === 'single_swipe' && vote.candidate_id) {
			const cand = getOrCreatePlayer(players, vote.candidate_id, vote.subject_type);
			let score = 0.85;
			let weight = 1;
			if (vote.verdict === 'super_like') {
				score = 1.0;
				weight = 1.5;
				cand.super_likes += 1;
			} else if (vote.verdict === 'approve') {
				score = 0.85;
				cand.approvals += 1;
			} else if (vote.verdict === 'reject') {
				score = 0.1;
				cand.rejections += 1;
			} else {
				continue;
			}

			updateGlicko2Player(cand, [{ oppMu: 0, oppPhi: 0, score, weight }], tau);
			cand.total_matches += 1;
		}
	}

	const rows = [...players.values()].map((p) => {
		const mu = Number(p.rating.toFixed(2));
		const phi = Number(p.rd.toFixed(2));
		const positiveCount = p.wins + p.approvals + p.super_likes + 0.5 * p.ties;
		const winRate = p.total_matches > 0 ? Number((positiveCount / p.total_matches).toFixed(4)) : 0;

		return {
			id: p.id,
			subject_type: p.subject_type,
			mu,
			phi,
			sigma: Number(p.sigma.toFixed(6)),
			ci_low: Math.round(mu - 1.96 * phi),
			ci_high: Math.round(mu + 1.96 * phi),
			win_rate: winRate,
			wins: p.wins,
			losses: p.losses,
			ties: p.ties,
			approvals: p.approvals,
			rejections: p.rejections,
			super_likes: p.super_likes,
			total_matches: p.total_matches,
			tier: assignTasteTier(mu, p.total_matches),
		};
	});

	rows.sort((a, b) => {
		if (b.mu !== a.mu) return b.mu - a.mu;
		if (a.phi !== b.phi) return a.phi - b.phi;
		return a.id < b.id ? -1 : a.id > b.id ? 1 : 0;
	});

	return rows;
}

/**
 * Aggregates rejection and pairwise-loss reason tags into a prioritized coach digest.
 */
export function buildRejectionCoach(votes: SoraVoteEvent[]): SoraCoachItem[] {
	const groups = new Map<
		string,
		{ tag: string; count: number; subjects: Set<string>; scenarios: Set<string> }
	>();

	for (const vote of votes ?? []) {
		if (!vote || !Array.isArray(vote.reason_tags) || vote.reason_tags.length === 0) continue;

		let affectedSubject: string | null = null;
		if (vote.mode === 'single_swipe' && vote.verdict === 'reject') {
			affectedSubject = vote.candidate_id ?? null;
		} else if (vote.mode === 'pairwise' && vote.verdict !== 'tie') {
			affectedSubject = vote.loser_id ?? null;
		} else {
			continue;
		}

		for (const rawTag of vote.reason_tags) {
			const tag = typeof rawTag === 'string' ? rawTag.trim() : '';
			if (!tag) continue;

			let entry = groups.get(tag);
			if (!entry) {
				entry = { tag, count: 0, subjects: new Set(), scenarios: new Set() };
				groups.set(tag, entry);
			}
			entry.count += 1;
			if (affectedSubject) entry.subjects.add(affectedSubject);
			if (vote.scenario_id) entry.scenarios.add(vote.scenario_id);
		}
	}

	const totalCount = [...groups.values()].reduce((sum, entry) => sum + entry.count, 0);
	const digest: SoraCoachItem[] = [...groups.values()].map((entry) => {
		const hint =
			COACH_HINTS[entry.tag] ??
			`Address recurring "${entry.tag}" issues across affected subjects before next generation.`;
		return {
			tag: entry.tag,
			count: entry.count,
			share: totalCount > 0 ? Number((entry.count / totalCount).toFixed(4)) : 0,
			affected_subjects: [...entry.subjects].sort(),
			scenarios: [...entry.scenarios].sort(),
			hint,
			recommendation: hint,
		};
	});

	digest.sort((a, b) => {
		if (b.count !== a.count) return b.count - a.count;
		return a.tag < b.tag ? -1 : a.tag > b.tag ? 1 : 0;
	});

	return digest;
}

function prettifyId(raw: string): string {
	const stem = raw.replace(/^ref:/, '').replace(/[-_]+/g, ' ').trim();
	if (!stem) return raw;
	return stem.replace(/\b[a-z]/g, (ch) => ch.toUpperCase());
}

/**
 * Finds pair/scenario keys where the strict majority human expert winner disagrees with the AI judge winner.
 */
export function buildHumanVsAiDisagreements(votes: SoraVoteEvent[]): SoraDisagreementItem[] {
	type Tally = { total: number; winCounts: Map<string, number>; reasonTags: Set<string> };
	const humanBuckets = new Map<string, Tally>();
	const aiBuckets = new Map<string, Tally>();

	const record = (map: Map<string, Tally>, key: string, vote: SoraVoteEvent) => {
		let bucket = map.get(key);
		if (!bucket) {
			bucket = { total: 0, winCounts: new Map(), reasonTags: new Set() };
			map.set(key, bucket);
		}
		bucket.total += 1;
		if (vote.verdict !== 'tie' && vote.winner_id) {
			bucket.winCounts.set(vote.winner_id, (bucket.winCounts.get(vote.winner_id) ?? 0) + 1);
		}
		for (const rawTag of vote.reason_tags ?? []) {
			if (typeof rawTag === 'string' && rawTag.trim()) {
				bucket.reasonTags.add(rawTag.trim());
			}
		}
	};

	for (const vote of votes ?? []) {
		if (!vote || vote.mode !== 'pairwise') continue;
		const key = vote.pair_id || vote.scenario_id;
		if (!key) continue;
		if (vote.vote_source === 'ai_judge') {
			record(aiBuckets, key, vote);
		} else {
			record(humanBuckets, key, vote);
		}
	}

	const majorityWinner = (bucket: Tally | undefined): { winner: string; count: number; sorted: Array<[string, number]> } | null => {
		if (!bucket || bucket.winCounts.size === 0) return null;
		const sorted = [...bucket.winCounts.entries()].sort((a, b) => b[1] - a[1]);
		const [topWinner, topCount] = sorted[0];
		const secondCount = sorted[1]?.[1] ?? 0;
		if (topCount <= secondCount) return null;
		return { winner: topWinner, count: topCount, sorted };
	};

	const items: SoraDisagreementItem[] = [];
	for (const [key, hBucket] of humanBuckets.entries()) {
		const aiMaj = majorityWinner(aiBuckets.get(key));
		const humanMaj = majorityWinner(hBucket);
		if (!aiMaj || !humanMaj) continue;
		if (humanMaj.winner === aiMaj.winner) continue;

		const reasonTags = [...hBucket.reasonTags].sort();
		items.push({
			id: `${key}-${items.length + 1}`,
			scenario_id: key,
			expert_winner: humanMaj.winner,
			llm_winner: aiMaj.winner,
			item_a: humanMaj.winner,
			item_b: aiMaj.winner,
			expert_split: humanMaj.sorted.map(([k, v]) => `${prettifyId(k)}: ${v}`).join(' vs '),
			expert_votes: {
				total: hBucket.total,
				winner_votes: humanMaj.count,
				counts: Object.fromEntries(humanMaj.sorted),
			},
			reason_tags: reasonTags,
			top_reasons: reasonTags,
		});
	}

	items.sort((a, b) => (a.scenario_id < b.scenario_id ? -1 : a.scenario_id > b.scenario_id ? 1 : 0));
	return items;
}

function optionalTrimmed(value: unknown): string | null {
	if (typeof value !== 'string') return null;
	const trimmed = value.trim();
	return trimmed || null;
}

function normalizeReasonTags(raw: unknown): string[] {
	if (!Array.isArray(raw)) return [];
	const seen = new Set<string>();
	const out: string[] = [];
	for (const entry of raw) {
		if (typeof entry !== 'string') continue;
		const tag = entry.trim();
		if (tag && !seen.has(tag)) {
			seen.add(tag);
			out.push(tag);
		}
	}
	return out;
}

function generateEventId(): string {
	if (typeof globalThis.crypto?.randomUUID === 'function') {
		return globalThis.crypto.randomUUID();
	}
	return `ev-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
}

/**
 * Validates and normalizes an incoming REST vote payload into a canonical SoraVoteEvent.
 */
export function normalizeIncomingVote(
	body: Record<string, unknown>,
	actor: {
		userId: number | null;
		expertId: string;
		expertName: string;
		expertRole: string;
		voteSource: SoraVoteSource;
	},
): SoraVoteEvent {
	if (!body || typeof body !== 'object') {
		throw new Error('Vote payload must be an object');
	}

	const rawMode = String(body.mode ?? '').trim().toLowerCase();
	const rawVerdict = String(body.verdict ?? '').trim().toLowerCase();

	let mode: SoraVoteMode;
	if (rawMode === 'duel' || rawMode === 'pairwise') {
		mode = 'pairwise';
	} else if (rawMode === 'triage' || rawMode === 'single' || rawMode === 'single_swipe') {
		mode = 'single_swipe';
	} else if (!rawMode) {
		const hasCandidate = Boolean(optionalTrimmed(body.candidate_id) || optionalTrimmed(body.target_id));
		mode = hasCandidate || SINGLE_SWIPE_VERDICTS.has(rawVerdict as SoraVoteVerdict) ? 'single_swipe' : 'pairwise';
	} else {
		throw new Error(`Invalid mode "${rawMode}"`);
	}

	let verdict: SoraVoteVerdict;
	if (rawVerdict === 'prefer_left' || rawVerdict === 'left') {
		verdict = 'left';
	} else if (rawVerdict === 'prefer_right' || rawVerdict === 'right') {
		verdict = 'right';
	} else if (VALID_VERDICTS.has(rawVerdict as SoraVoteVerdict)) {
		verdict = rawVerdict as SoraVoteVerdict;
	} else {
		throw new Error(`Invalid verdict "${rawVerdict}"`);
	}

	if (!VALID_MODES.has(mode)) {
		throw new Error(`Invalid mode "${mode}"`);
	}

	const rawSubject = String(body.subject_type ?? 'reference').trim().toLowerCase();
	const subjectType: SoraSubjectType = VALID_SUBJECT_TYPES.has(rawSubject as SoraSubjectType)
		? (rawSubject as SoraSubjectType)
		: 'reference';

	const leftId = optionalTrimmed(body.left_id);
	const rightId = optionalTrimmed(body.right_id);
	let winnerId = optionalTrimmed(body.winner_id);
	let loserId = optionalTrimmed(body.loser_id);
	const candidateId = optionalTrimmed(body.candidate_id) ?? optionalTrimmed(body.target_id);

	if (mode === 'pairwise') {
		if (!winnerId || !loserId) {
			if (verdict === 'left' && leftId && rightId) {
				winnerId = leftId;
				loserId = rightId;
			} else if (verdict === 'right' && leftId && rightId) {
				winnerId = rightId;
				loserId = leftId;
			} else if (verdict === 'tie' && leftId && rightId) {
				winnerId = winnerId ?? leftId;
				loserId = loserId ?? rightId;
			}
		}
		if (!winnerId || !loserId) {
			throw new Error('pairwise mode requires winner_id and loser_id (or left_id and right_id)');
		}
	} else {
		if (!candidateId) {
			throw new Error('single_swipe mode requires candidate_id');
		}
		if (!SINGLE_SWIPE_VERDICTS.has(verdict)) {
			throw new Error(`Invalid verdict "${verdict}" for single_swipe mode`);
		}
	}

	const eventId = optionalTrimmed(body.event_id) ?? generateEventId();
	const rawTs = optionalTrimmed(body.timestamp) ?? optionalTrimmed(body.voted_at);
	const parsedMs = rawTs ? Date.parse(rawTs) : NaN;
	const votedAt = Number.isFinite(parsedMs) ? new Date(parsedMs).toISOString() : new Date().toISOString();

	return {
		event_id: eventId,
		voter_user_id: actor.userId,
		expert_id: sanitizeExpertId(actor.expertId),
		expert_name: actor.expertName.trim(),
		expert_role: optionalTrimmed(actor.expertRole),
		vote_source: actor.voteSource,
		mode,
		subject_type: subjectType,
		scenario_id: optionalTrimmed(body.scenario_id),
		pair_id: optionalTrimmed(body.pair_id),
		winner_id: mode === 'pairwise' ? winnerId : null,
		loser_id: mode === 'pairwise' ? loserId : null,
		candidate_id: mode === 'single_swipe' ? candidateId : null,
		verdict,
		reason_tags: normalizeReasonTags(body.reason_tags),
		comment: typeof body.comment === 'string' ? body.comment : '',
		voted_at: votedAt,
	};
}

function formatGoldenSubtitle(entry: Record<string, unknown>, rank: number): string {
	const parts: string[] = [];
	if (typeof entry.vertical === 'string' && entry.vertical.trim()) {
		parts.push(entry.vertical.trim());
	}
	if (typeof entry.score === 'number' && Number.isFinite(entry.score)) {
		parts.push(`score ${entry.score.toFixed(1)}`);
	}
	if (parts.length === 0) {
		parts.push(`Golden #${rank}`);
	}
	return parts.join(' · ');
}

function refToDeckCard(ref: SoraReferenceSummary, scenarioId: string | null = null): SoraDeckCard {
	const title = ref.title || ref.name || prettifyId(ref.slug);
	return {
		id: ref.id || `ref:${ref.slug}`,
		label: title,
		generation: 'reference',
		generation_id: 'reference',
		slug: ref.slug,
		title,
		subtitle: [ref.vertical, ref.mode, ref.tier].filter(Boolean).join(' · '),
		vertical: ref.vertical || 'general',
		tier: ref.tier || 'standard',
		mode: ref.mode || 'dark',
		ground_hex: ref.ground_hex ?? null,
		accent_hex: ref.accent_hex ?? null,
		tags: Array.isArray(ref.tags) ? ref.tags : [],
		url: ref.source_url || '',
		image_url: ref.hero_image_url ?? null,
		preview_image_url: ref.hero_image_url ?? null,
		hero_image_url: ref.hero_image_url ?? null,
		diagnostics_count: 0,
		score: null,
		subject_type: 'reference',
		scenario_id: scenarioId,
	};
}

function resolveSlug(entry: Record<string, unknown>): string | null {
	if (typeof entry.slug === 'string' && entry.slug.trim()) return entry.slug.trim();
	if (typeof entry.id === 'string' && entry.id.startsWith('ref:')) {
		return entry.id.slice(4).trim() || null;
	}
	return null;
}

/**
 * Builds a King-of-the-Hill Golden 10 deck from the latest tournament payload and synced references.
 */
export function buildGolden10DeckFromData(
	tournamentPayload: Record<string, unknown> | null,
	refs: SoraReferenceSummary[],
	votedPairKeys: Set<string>,
	reset: boolean,
): SoraDeckResponse {
	const rawWinners = tournamentPayload?.golden_winners;
	const winners = Array.isArray(rawWinners)
		? rawWinners.filter((w): w is Record<string, unknown> => Boolean(w) && typeof w === 'object')
		: [];

	if (winners.length === 0) {
		return {
			mode: 'golden10',
			pool: 'golden10',
			has_tournament: false,
			total: 0,
			remaining: 0,
			cards: [],
			pairs: [],
			champion: null,
		};
	}

	const refBySlug = new Map<string, SoraReferenceSummary>();
	for (const ref of refs) {
		if (ref.slug) refBySlug.set(ref.slug, ref);
	}

	const cards: SoraDeckCard[] = winners.slice(0, 10).map((entry, idx) => {
		const slug = resolveSlug(entry);
		const refMeta = slug ? refBySlug.get(slug) : undefined;
		const id =
			typeof entry.id === 'string' && entry.id.trim()
				? entry.id.trim()
				: slug
					? `ref:${slug}`
					: `golden-${idx + 1}`;
		const rank = Number.isFinite(Number(entry.rank)) ? Number(entry.rank) : idx + 1;
		const title =
			(typeof entry.title === 'string' && entry.title.trim()) ||
			(typeof entry.name === 'string' && entry.name.trim()) ||
			refMeta?.title ||
			refMeta?.name ||
			prettifyId(slug || id);
		const heroUrl =
			refMeta?.hero_image_url ??
			(typeof entry.hero_image_url === 'string' ? entry.hero_image_url : null) ??
			(typeof entry.image_url === 'string' ? entry.image_url : null);

		return {
			id,
			label: `#${rank} · ${title}`,
			rank,
			generation: 'reference',
			generation_id: 'reference',
			slug,
			title,
			subtitle: formatGoldenSubtitle(entry, rank),
			vertical: (typeof entry.vertical === 'string' && entry.vertical.trim()) || refMeta?.vertical || 'general',
			tier: 'gold',
			mode: (typeof entry.mode === 'string' && entry.mode.trim()) || refMeta?.mode || 'dark',
			ground_hex: (typeof entry.ground_hex === 'string' ? entry.ground_hex : null) ?? refMeta?.ground_hex ?? null,
			accent_hex: (typeof entry.accent_hex === 'string' ? entry.accent_hex : null) ?? refMeta?.accent_hex ?? null,
			tags:
				Array.isArray(entry.tags) && entry.tags.length > 0
					? entry.tags.filter((t): t is string => typeof t === 'string')
					: refMeta?.tags ?? [],
			url: (typeof entry.url === 'string' ? entry.url : '') || refMeta?.source_url || '',
			image_url: heroUrl,
			preview_image_url: heroUrl,
			hero_image_url: heroUrl,
			diagnostics_count: 0,
			score: typeof entry.score === 'number' && Number.isFinite(entry.score) ? entry.score : null,
			subject_type: 'reference',
			scenario_id: 'golden10',
		};
	});

	const pairs: SoraDeckPair[] = [];
	const king = cards[0];
	for (let i = 1; i < cards.length; i++) {
		const challenger = cards[i];
		const pairId = `koth-${king.slug || king.id}-vs-${challenger.slug || challenger.id}`;
		const unordered = [king.id, challenger.id].sort().join('||');
		if (!reset && (votedPairKeys.has(pairId) || votedPairKeys.has(unordered))) continue;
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
		champion: king ?? null,
	};
}

/**
 * Builds a pairwise comparison deck from references, skipping already voted pairs.
 */
export function buildPairwiseDeckFromData(
	refs: SoraReferenceSummary[],
	votedPairKeys: Set<string>,
	limit = 20,
): SoraDeckResponse {
	const pairs: SoraDeckPair[] = [];
	const cards = refs.map((ref) => refToDeckCard(ref, 'pairwise'));
	const cap = Math.max(1, Math.min(100, limit));

	for (let i = 0; i < cards.length && pairs.length < cap; i++) {
		for (let j = i + 1; j < cards.length && pairs.length < cap; j++) {
			const left = cards[i];
			const right = cards[j];
			const unordered = [left.id, right.id].sort().join('||');
			const pairId = `pair-${left.slug || left.id}-vs-${right.slug || right.id}`;
			if (votedPairKeys.has(pairId) || votedPairKeys.has(unordered)) continue;
			const scenarioTitle = `${left.title} vs ${right.title}`;
			pairs.push({
				id: pairId,
				pair_id: pairId,
				scenario_id: 'pairwise',
				subject_type: 'reference',
				scenario_title: scenarioTitle,
				prompt: `Compare ${scenarioTitle}`,
				modality: 'design',
				left,
				right,
			});
		}
	}

	return {
		mode: 'pairwise',
		total: pairs.length,
		remaining: pairs.length,
		cards,
		pairs,
		champion: null,
	};
}

/**
 * Builds a single-card triage deck from references, skipping already voted candidates.
 */
export function buildSingleDeckFromData(
	refs: SoraReferenceSummary[],
	votedSingleIds: Set<string>,
	limit = 50,
): SoraDeckResponse {
	const cap = Math.max(1, Math.min(200, limit));
	const remainingCards = refs
		.map((ref) => refToDeckCard(ref, 'single'))
		.filter((card) => !votedSingleIds.has(card.id) && !(card.slug && votedSingleIds.has(card.slug)));
	const cards = remainingCards.slice(0, cap);

	return {
		mode: 'single',
		total: cards.length,
		remaining: remainingCards.length,
		cards,
		pairs: [],
		champion: null,
	};
}

export const MOOD_SYNONYMS: Record<string, string[]> = {
	fun: ['playful', 'whimsical', 'mascot', 'joyful', 'friendly', 'bouncy', 'colorful'],
	dark: ['obsidian', 'noir', 'night', 'midnight', 'charcoal', 'ink', 'slate', 'moody'],
	light: ['bright', 'daylight', 'paper', 'ivory', 'alabaster', 'airy', 'crisp'],
	minimal: ['quiet', 'calm', 'clean', 'restrained', 'austere', 'serene', 'spacious'],
	editorial: ['serif', 'magazine', 'warm', 'journal', 'typographic', 'prose', 'paper'],
	terminal: ['cli', 'developer', 'devtools', 'infra', 'gpu', 'console', 'code', 'sdk', 'api'],
	fintech: ['bank', 'banking', 'payments', 'crypto', 'finance', 'ledger', 'treasury', 'billing'],
	ai: ['agent', 'llm', 'copilot', 'assistant', 'model', 'prompt', 'chat', 'inference'],
	glass: ['frosted', 'translucent', 'blur', 'acrylic', 'specular', 'glassmorphism'],
	bento: ['grid', 'modular', 'tiles', 'cards', 'mosaic', 'asymmetric'],
	brutalist: ['bold', 'loud', 'expressive', 'raw', 'neo-brutalist', 'poster', 'heavy'],
	luxury: ['premium', 'sleek', 'refined', 'bespoke', 'elegant', 'craft', 'couture'],
	health: ['wellness', 'medical', 'fitness', 'bio', 'clinical', 'sleep', 'recovery'],
	commerce: ['ecommerce', 'retail', 'shop', 'storefront', 'marketplace', 'merch'],
	dashboard: ['analytics', 'data', 'metrics', 'telemetry', 'observability', 'workbench'],
	saas: ['b2b', 'workspace', 'productivity', 'platform', 'workflow', 'enterprise'],
	motion: ['3d', 'webgl', 'interactive', 'kinetic', 'shader', 'canvas', 'animation'],
	mono: ['monospace', 'technical', 'precision', 'tabular', 'schematic', 'engineering'],
};

const MODULE_ALIASES: Record<string, string> = {
	color: 'colours',
	colors: 'colours',
	colour: 'colours',
	colours: 'colours',
	palette: 'colours',
	media: 'media',
	assets: 'media',
	images: 'media',
	logos: 'media',
	section: 'page_sections',
	sections: 'page_sections',
	page_section: 'page_sections',
	page_sections: 'page_sections',
	type: 'typography',
	font: 'typography',
	fonts: 'typography',
	typography: 'typography',
	motion: 'motion_design',
	animation: 'motion_design',
	motion_design: 'motion_design',
	nav: 'navigation',
	navigation: 'navigation',
	brand: 'brand_identity',
	identity: 'brand_identity',
	brand_identity: 'brand_identity',
	data: 'data_display',
	charts: 'data_display',
	data_display: 'data_display',
	interaction: 'interactions',
	interactions: 'interactions',
	buttons: 'interactions',
	surface: 'surfaces',
	surfaces: 'surfaces',
	icon: 'icons',
	icons: 'icons',
	shadow: 'elevation',
	shadows: 'elevation',
	elevation: 'elevation',
};

const PRESERVED_SPEC_META_KEYS = ['schema_version', 'llm_enriched', 'vision_model'] as const;

export type SoraSearchCandidate = {
	slug: string;
	brand_name?: string;
	name?: string;
	title?: string;
	source_url?: string;
	vertical?: string;
	tier?: string;
	mode?: string;
	summary?: string;
	best_for?: string;
	tags?: string[];
	ground_hex?: string | null;
	surface_hex?: string | null;
	ink_hex?: string | null;
	accent_hex?: string | null;
	palette_5?: string[];
	style_primary?: string;
	display_font?: string;
	body_font?: string;
	mono_font?: string;
	hero_image_url?: string | null;
	schema_version?: number;
	llm_enriched?: boolean;
	human_mu?: number | null;
	ai_mu?: number | null;
	is_golden?: boolean;
	search_text?: string;
	richness_score?: number;
	brand_system?: Record<string, unknown> | null;
};

export type SoraSearchMatchTier = 'strong' | 'good' | 'related' | 'discovery';

export type SoraSearchResult = {
	slug: string;
	brand_name: string;
	title: string;
	source_url: string;
	mode: string;
	vertical: string;
	style_primary: string;
	display_font: string;
	body_font: string;
	mono_font: string;
	palette_5: string[];
	why_it_matches: string;
	match_tier: SoraSearchMatchTier;
	score: number;
	glicko_mu: number;
	is_golden: boolean;
	similar_slugs: string[];
	hero_image_url: string | null;
	schema_version: number;
	llm_enriched: boolean;
};

export type SoraSearchResponse = {
	query: string;
	total_indexed: number;
	matched_count: number;
	results: SoraSearchResult[];
	discovery: SoraSearchResult | null;
	groups: {
		strong: SoraSearchResult[];
		good: SoraSearchResult[];
		related: SoraSearchResult[];
		discovery: SoraSearchResult[];
	};
};

export type SoraSearchOptions = {
	mode?: 'dark' | 'light' | null;
	vertical?: string | null;
	targetColor?: string | null;
	similarTo?: string | null;
	limit?: number;
	includeDiscovery?: boolean;
};

function parseHexRgb(hex: string | null | undefined): [number, number, number] | null {
	if (!hex || typeof hex !== 'string') return null;
	let clean = hex.trim().replace(/^#/, '');
	if (/^[0-9a-fA-F]{3,4}$/.test(clean)) {
		clean = clean[0] + clean[0] + clean[1] + clean[1] + clean[2] + clean[2];
	} else if (/^[0-9a-fA-F]{8}$/.test(clean)) {
		clean = clean.slice(0, 6);
	} else if (!/^[0-9a-fA-F]{6}$/.test(clean)) {
		return null;
	}
	return [
		parseInt(clean.slice(0, 2), 16) / 255,
		parseInt(clean.slice(2, 4), 16) / 255,
		parseInt(clean.slice(4, 6), 16) / 255,
	];
}

function srgbToLinear(c: number): number {
	return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

/**
 * Converts a hex color string to perceptual OKLab coordinates.
 */
export function hexToOklab(hex: string): { L: number; a: number; b: number } {
	const rgb = parseHexRgb(hex);
	if (!rgb) return { L: 0, a: 0, b: 0 };

	const r = srgbToLinear(rgb[0]);
	const g = srgbToLinear(rgb[1]);
	const b = srgbToLinear(rgb[2]);

	const l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
	const m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
	const s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

	const lRoot = Math.cbrt(l);
	const mRoot = Math.cbrt(m);
	const sRoot = Math.cbrt(s);

	return {
		L: 0.2104542553 * lRoot + 0.793617785 * mRoot - 0.0040720468 * sRoot,
		a: 1.9779984951 * lRoot - 2.428592205 * mRoot + 0.4505937099 * sRoot,
		b: 0.0259040371 * lRoot + 0.7827717662 * mRoot - 0.808675766 * sRoot,
	};
}

/**
 * Computes perceptual OKLab similarity in [0, 1] between two hex colors.
 */
export function computePaletteSimilarity(hexA: string | null | undefined, hexB: string | null | undefined): number {
	const rgbA = parseHexRgb(hexA);
	const rgbB = parseHexRgb(hexB);
	if (!rgbA || !rgbB) return 0;
	const labA = hexToOklab(hexA!);
	const labB = hexToOklab(hexB!);
	const dL = labA.L - labB.L;
	const dA = labA.a - labB.a;
	const dB = labA.b - labB.b;
	const dist = Math.sqrt(dL * dL + dA * dA + dB * dB);
	return Number(Math.max(0, Math.min(1, Math.exp(-3 * dist))).toFixed(4));
}

/**
 * Returns a full or selectively sliced brand_system object preserving schema metadata keys.
 */
export function pickBrandSystemModules(
	brandSystem: Record<string, unknown>,
	modules?: string[] | null,
): Record<string, unknown> {
	if (!brandSystem || typeof brandSystem !== 'object') return {};
	if (!modules || modules.length === 0) return brandSystem;

	const normalized = modules
		.map((m) => (typeof m === 'string' ? m.trim().toLowerCase() : ''))
		.filter(Boolean);
	if (normalized.length === 0 || normalized.includes('all') || normalized.includes('*')) {
		return brandSystem;
	}

	const out: Record<string, unknown> = {};
	for (const metaKey of PRESERVED_SPEC_META_KEYS) {
		if (Object.prototype.hasOwnProperty.call(brandSystem, metaKey)) {
			out[metaKey] = brandSystem[metaKey];
		}
	}
	for (const rawKey of normalized) {
		const key = MODULE_ALIASES[rawKey] ?? rawKey;
		if (Object.prototype.hasOwnProperty.call(brandSystem, key)) {
			out[key] = brandSystem[key];
		}
	}
	return out;
}

const SYNONYM_LOOKUP: Map<string, Set<string>> = (() => {
	const map = new Map<string, Set<string>>();
	for (const [root, syns] of Object.entries(MOOD_SYNONYMS)) {
		const group = new Set([root, ...syns]);
		for (const term of group) {
			let existing = map.get(term);
			if (!existing) {
				existing = new Set();
				map.set(term, existing);
			}
			for (const member of group) {
				if (member !== term) existing.add(member);
			}
		}
	}
	return map;
})();

const STOP_WORDS = new Set(['a', 'an', 'the', 'for', 'with', 'and', 'or', 'of', 'to', 'in', 'on', 'like', 'style', 'ui', 'app', 'page', 'site']);

function tokenizeQuery(text: string): string[] {
	const cleaned = text.toLowerCase().replace(/[^a-z0-9#+-]+/g, ' ').trim();
	if (!cleaned) return [];
	const seen = new Set<string>();
	const out: string[] = [];
	for (const raw of cleaned.split(/\s+/)) {
		const token = raw.replace(/^[+-]+|[+-]+$/g, '');
		if (!token || token.length < 2 || STOP_WORDS.has(token) || seen.has(token)) continue;
		seen.add(token);
		out.push(token);
	}
	return out;
}

function asRecord(v: unknown): Record<string, unknown> {
	return v && typeof v === 'object' && !Array.isArray(v) ? (v as Record<string, unknown>) : {};
}

function pickFirstString(...values: unknown[]): string {
	for (const v of values) {
		if (typeof v === 'string' && v.trim()) return v.trim();
	}
	return '';
}

function extractFontField(typo: Record<string, unknown>, key: 'display' | 'body' | 'mono'): string {
	const direct = typo[key];
	if (typeof direct === 'string' && direct.trim()) return direct.trim();
	if (direct && typeof direct === 'object') {
		const obj = direct as Record<string, unknown>;
		const found = pickFirstString(obj.family, obj.name, obj.font);
		if (found) return found;
	}
	const families = typo.families;
	if (Array.isArray(families) && families.length > 0) {
		if (key === 'display') return pickFirstString(typeof families[0] === 'string' ? families[0] : asRecord(families[0]).family);
		if (key === 'body') {
			const item = families[1] ?? families[0];
			return pickFirstString(typeof item === 'string' ? item : asRecord(item).family);
		}
		const monoCandidate = families.find((f) => {
			const name = typeof f === 'string' ? f : pickFirstString(asRecord(f).family, asRecord(f).name);
			return /mono|code|courier|console|jetbrains|berkeley|fira|plex/i.test(name);
		});
		if (monoCandidate) {
			return pickFirstString(typeof monoCandidate === 'string' ? monoCandidate : asRecord(monoCandidate).family);
		}
	}
	const highlights = typo.highlights;
	if (Array.isArray(highlights) && highlights.length > 0 && key === 'display') {
		return pickFirstString(typeof highlights[0] === 'string' ? highlights[0] : asRecord(highlights[0]).family);
	}
	return '';
}

function collectPalette5(c: SoraSearchCandidate): string[] {
	const out: string[] = [];
	const pushHex = (val: unknown) => {
		if (typeof val !== 'string') return;
		const trimmed = val.trim();
		if (!parseHexRgb(trimmed)) return;
		const normalized = trimmed.startsWith('#') ? trimmed.toLowerCase() : `#${trimmed.toLowerCase()}`;
		if (!out.includes(normalized) && out.length < 5) out.push(normalized);
	};

	if (Array.isArray(c.palette_5)) {
		for (const hex of c.palette_5) pushHex(hex);
	}
	pushHex(c.ground_hex);
	pushHex(c.surface_hex);
	pushHex(c.ink_hex);
	pushHex(c.accent_hex);

	const colours = asRecord(c.brand_system?.colours);
	const baseline = asRecord(colours.baseline);
	for (const v of Object.values(baseline)) pushHex(v);
	const families = asRecord(colours.baseline_families);
	for (const arr of Object.values(families)) {
		if (Array.isArray(arr)) {
			for (const hex of arr) pushHex(hex);
		}
	}
	return out;
}

type IndexedCandidate = {
	raw: SoraSearchCandidate;
	slug: string;
	brandName: string;
	title: string;
	sourceUrl: string;
	mode: string;
	vertical: string;
	stylePrimary: string;
	displayFont: string;
	bodyFont: string;
	monoFont: string;
	palette5: string[];
	groundHex: string | null;
	accentHex: string | null;
	tags: string[];
	fontTokens: Set<string>;
	tagTokens: Set<string>;
	brandBlob: string;
	metaBlob: string;
	fontBlob: string;
	detailBlob: string;
	glickoMu: number;
	qualityPrior: number;
	richness: number;
	schemaVersion: number;
	llmEnriched: boolean;
	isGolden: boolean;
	heroImageUrl: string | null;
};

function indexCandidate(c: SoraSearchCandidate): IndexedCandidate {
	const bs = asRecord(c.brand_system);
	const profile = asRecord(bs.profile);
	const overview = asRecord(bs.overview);
	const typo = asRecord(bs.typography);

	const slug = c.slug.trim();
	const brandName = pickFirstString(c.brand_name, c.name, c.title, profile.brand_name, overview.brand_name, prettifyId(slug));
	const title = pickFirstString(c.title, c.brand_name, c.name, brandName);
	const mode = pickFirstString(c.mode, profile.mode, overview.mode, 'dark').toLowerCase();
	const vertical = pickFirstString(c.vertical, profile.vertical, overview.vertical, 'general').toLowerCase();
	const stylePrimary = pickFirstString(c.style_primary, profile.style_primary, overview.archetype, overview.style_primary);
	const displayFont = pickFirstString(c.display_font, extractFontField(typo, 'display'));
	const bodyFont = pickFirstString(c.body_font, extractFontField(typo, 'body'));
	const monoFont = pickFirstString(c.mono_font, extractFontField(typo, 'mono'));
	const palette5 = collectPalette5(c);
	const groundHex = pickFirstString(c.ground_hex, asRecord(asRecord(bs.colours).baseline).ground, palette5[0]) || null;
	const accentHex = pickFirstString(c.accent_hex, asRecord(asRecord(bs.colours).baseline).accent, palette5[palette5.length - 1]) || null;
	const tags = Array.isArray(c.tags)
		? c.tags.map((t) => t.trim().toLowerCase()).filter(Boolean)
		: [];
	const schemaVersion = Number.isFinite(Number(c.schema_version))
		? Number(c.schema_version)
		: Number.isFinite(Number(bs.schema_version))
			? Number(bs.schema_version)
			: 1;
	const llmEnriched = Boolean(c.llm_enriched ?? bs.llm_enriched);
	const isGolden = Boolean(c.is_golden);

	let glickoMu = DEFAULT_MU;
	let qualityPrior = 0.45;
	if (typeof c.human_mu === 'number' && Number.isFinite(c.human_mu)) {
		glickoMu = c.human_mu;
		qualityPrior = Math.max(0, Math.min(1, 0.55 + (c.human_mu - 1400) / 500));
	} else if (isGolden) {
		glickoMu = 1580;
		qualityPrior = 0.85;
	} else if (typeof c.ai_mu === 'number' && Number.isFinite(c.ai_mu)) {
		glickoMu = c.ai_mu;
		qualityPrior = Math.max(0, Math.min(0.82, 0.4 + (c.ai_mu - 1400) / 600));
	}

	let richness = 0;
	if (typeof c.richness_score === 'number' && Number.isFinite(c.richness_score)) {
		richness = Math.max(0, Math.min(1, c.richness_score));
	} else {
		if (schemaVersion >= 2) richness += 0.45;
		if (llmEnriched) richness += 0.25;
		if (palette5.length >= 4) richness += 0.15;
		if (displayFont || bodyFont || monoFont) richness += 0.15;
	}

	const fontList = [displayFont, bodyFont, monoFont].filter(Boolean);
	const fontTokens = new Set(fontList.map((f) => f.toLowerCase()));
	const tagTokens = new Set([
		...tags,
		...tokenizeQuery(stylePrimary),
		vertical,
		mode,
	]);

	return {
		raw: c,
		slug,
		brandName,
		title,
		sourceUrl: pickFirstString(c.source_url),
		mode,
		vertical,
		stylePrimary,
		displayFont,
		bodyFont,
		monoFont,
		palette5,
		groundHex,
		accentHex,
		tags,
		fontTokens,
		tagTokens,
		brandBlob: `${brandName} ${title} ${slug}`.toLowerCase(),
		metaBlob: `${vertical} ${stylePrimary} ${mode} ${tags.join(' ')}`.toLowerCase(),
		fontBlob: fontList.join(' ').toLowerCase(),
		detailBlob: `${c.summary ?? ''} ${c.best_for ?? ''} ${c.search_text ?? ''}`.toLowerCase(),
		glickoMu: Number(glickoMu.toFixed(2)),
		qualityPrior,
		richness,
		schemaVersion,
		llmEnriched,
		isGolden,
		heroImageUrl: c.hero_image_url ?? null,
	};
}

function bestPaletteMatch(targetHex: string, candidate: IndexedCandidate): number {
	let best = 0;
	const pool = [candidate.accentHex, candidate.groundHex, ...candidate.palette5];
	for (const hex of pool) {
		if (!hex) continue;
		const sim = computePaletteSimilarity(targetHex, hex);
		if (sim > best) best = sim;
	}
	return best;
}

function jaccardOverlap(a: Set<string>, b: Set<string>): number {
	if (a.size === 0 || b.size === 0) return 0;
	let inter = 0;
	for (const item of a) {
		if (b.has(item)) inter += 1;
	}
	return inter / (a.size + b.size - inter);
}

function computeGraphSimilarity(a: IndexedCandidate, b: IndexedCandidate): number {
	const groundSim = computePaletteSimilarity(a.groundHex, b.groundHex);
	const accentSim = computePaletteSimilarity(a.accentHex, b.accentHex);
	const colorSim = groundSim * 0.55 + accentSim * 0.45;
	const modeSim = a.mode === b.mode ? 1 : 0;
	const verticalSim = a.vertical && a.vertical === b.vertical ? 1 : 0;
	const styleTokensA = new Set(tokenizeQuery(a.stylePrimary));
	const styleTokensB = new Set(tokenizeQuery(b.stylePrimary));
	const styleSim = Math.max(verticalSim * 0.7, jaccardOverlap(styleTokensA, styleTokensB));
	const fontSim = jaccardOverlap(a.fontTokens, b.fontTokens);
	const tagSim = jaccardOverlap(a.tagTokens, b.tagTokens);

	return colorSim * 0.45 + modeSim * 0.18 + styleSim * 0.17 + fontSim * 0.1 + tagSim * 0.1;
}

function inferModeFromTokens(tokens: string[]): 'dark' | 'light' | null {
	const darkHits = tokens.filter((t) => t === 'dark' || MOOD_SYNONYMS.dark.includes(t)).length;
	const lightHits = tokens.filter((t) => t === 'light' || MOOD_SYNONYMS.light.includes(t)).length;
	if (darkHits > lightHits) return 'dark';
	if (lightHits > darkHits) return 'light';
	return null;
}

function scoreSemanticMatch(
	candidate: IndexedCandidate,
	query: string,
	tokens: string[],
): { score: number; matchedTerms: string[] } {
	if (tokens.length === 0) return { score: 0.5, matchedTerms: [] };

	const phrase = query.trim().toLowerCase();
	const combinedBlob = `${candidate.brandBlob} ${candidate.metaBlob} ${candidate.fontBlob} ${candidate.detailBlob}`;
	const queryTokenSet = new Set(tokens);
	let total = 0;
	const matchedTerms: string[] = [];

	for (const token of tokens) {
		let best = 0;
		if (candidate.brandBlob.includes(token)) best = Math.max(best, 1.0);
		if (candidate.metaBlob.includes(token)) best = Math.max(best, 0.96);
		if (candidate.fontBlob.includes(token)) best = Math.max(best, 0.9);
		if (candidate.detailBlob.includes(token)) best = Math.max(best, 0.72);

		if (best === 0) {
			const syns = SYNONYM_LOOKUP.get(token);
			if (syns) {
				for (const syn of syns) {
					if (queryTokenSet.has(syn)) continue;
					if (candidate.metaBlob.includes(syn)) {
						best = Math.max(best, 0.56);
						break;
					}
					if (candidate.detailBlob.includes(syn) || candidate.brandBlob.includes(syn)) {
						best = Math.max(best, 0.44);
					}
				}
			}
		}

		if (best > 0) {
			total += best;
			matchedTerms.push(token);
		}
	}

	let score = total / tokens.length;
	if (phrase.length >= 4 && combinedBlob.includes(phrase)) {
		score = Math.min(1, score + 0.15);
	}
	return { score: Math.min(1, score), matchedTerms };
}

function buildWhyItMatches(
	candidate: IndexedCandidate,
	matchedTerms: string[],
	targetColor: string | null,
	anchorName: string | null,
	isDiscovery: boolean,
): string {
	const parts: string[] = [];
	if (isDiscovery && anchorName) {
		parts.push(`Discovery neighbor of ${anchorName}`);
	} else if (anchorName) {
		parts.push(`Style match to ${anchorName}`);
	}
	if (candidate.mode) {
		parts.push(`${candidate.mode[0].toUpperCase()}${candidate.mode.slice(1)} mode`);
	}
	if (matchedTerms.length > 0) {
		parts.push(`${matchedTerms.slice(0, 3).join('/')} tokens`);
	} else if (candidate.vertical && candidate.vertical !== 'general') {
		parts.push(candidate.vertical);
	}
	if (targetColor && bestPaletteMatch(targetColor, candidate) >= 0.7) {
		parts.push(`Palette near ${targetColor}`);
	}
	parts.push(candidate.brandName);
	if (candidate.displayFont) {
		parts.push(candidate.displayFont);
	}
	if (candidate.isGolden) {
		parts.push('Golden 10');
	}
	return parts.slice(0, 5).join(' · ');
}

function toMatchTier(score: number): 'strong' | 'good' | 'related' {
	if (score >= 0.68) return 'strong';
	if (score >= 0.48) return 'good';
	return 'related';
}

function computeTopNeighbors(target: IndexedCandidate, pool: IndexedCandidate[], count = 6): string[] {
	return pool
		.filter((other) => other.slug !== target.slug)
		.map((other) => ({ slug: other.slug, sim: computeGraphSimilarity(target, other) }))
		.sort((a, b) => b.sim - a.sim || a.slug.localeCompare(b.slug))
		.slice(0, count)
		.map((entry) => entry.slug);
}

function buildSearchResult(
	candidate: IndexedCandidate,
	score: number,
	matchTier: SoraSearchMatchTier,
	whyItMatches: string,
	pool: IndexedCandidate[],
): SoraSearchResult {
	return {
		slug: candidate.slug,
		brand_name: candidate.brandName,
		title: candidate.title,
		source_url: candidate.sourceUrl,
		mode: candidate.mode,
		vertical: candidate.vertical,
		style_primary: candidate.stylePrimary,
		display_font: candidate.displayFont,
		body_font: candidate.bodyFont,
		mono_font: candidate.monoFont,
		palette_5: candidate.palette5,
		why_it_matches: whyItMatches,
		match_tier: matchTier,
		score: Number(score.toFixed(4)),
		glicko_mu: candidate.glickoMu,
		is_golden: candidate.isGolden,
		similar_slugs: computeTopNeighbors(candidate, pool, 6),
		hero_image_url: candidate.heroImageUrl,
		schema_version: candidate.schemaVersion,
		llm_enriched: candidate.llmEnriched,
	};
}

/**
 * Ranks Sora reference candidates using weighted semantic, OKLab palette/mode, Glicko quality, and v2 richness signals.
 */
export function searchSoraReferences(
	candidates: SoraSearchCandidate[],
	query: string,
	opts?: SoraSearchOptions,
): SoraSearchResponse {
	const safeQuery = typeof query === 'string' ? query.trim() : '';
	const indexedAll = (candidates ?? []).map(indexCandidate);
	const tokens = tokenizeQuery(safeQuery);
	const explicitMode = opts?.mode === 'dark' || opts?.mode === 'light' ? opts.mode : null;
	const inferredMode = explicitMode ?? inferModeFromTokens(tokens);
	const verticalFilter = opts?.vertical?.trim().toLowerCase() || null;
	const targetColor = opts?.targetColor?.trim() && parseHexRgb(opts.targetColor) ? opts.targetColor.trim() : null;
	const similarToSlug = opts?.similarTo?.trim() || null;
	const anchor = similarToSlug ? indexedAll.find((c) => c.slug === similarToSlug) ?? null : null;
	const limit = Math.max(1, Math.min(50, Math.round(Number(opts?.limit ?? 12) || 12)));
	const includeDiscovery = opts?.includeDiscovery !== false;

	const filtered = indexedAll.filter((c) => {
		if (anchor && c.slug === anchor.slug) return false;
		if (explicitMode && c.mode !== explicitMode) return false;
		if (verticalFilter && c.vertical !== verticalFilter) return false;
		return true;
	});

	const scored = filtered.map((candidate) => {
		const semantic = scoreSemanticMatch(candidate, safeQuery, tokens);
		let colorModeScore = 0.5;
		if (inferredMode && targetColor) {
			const modeMatch = candidate.mode === inferredMode ? 1 : 0;
			colorModeScore = modeMatch * 0.45 + bestPaletteMatch(targetColor, candidate) * 0.55;
		} else if (inferredMode) {
			colorModeScore = candidate.mode === inferredMode ? 1 : 0.1;
		} else if (targetColor) {
			colorModeScore = bestPaletteMatch(targetColor, candidate);
		}

		let score: number;
		if (anchor) {
			const graphSim = computeGraphSimilarity(anchor, candidate);
			score =
				tokens.length > 0
					? 0.58 * graphSim + 0.24 * semantic.score + 0.12 * candidate.qualityPrior + 0.06 * candidate.richness
					: 0.78 * graphSim + 0.14 * candidate.qualityPrior + 0.08 * candidate.richness;
		} else {
			score =
				0.48 * semantic.score +
				0.22 * colorModeScore +
				0.18 * candidate.qualityPrior +
				0.12 * candidate.richness;
		}

		return {
			candidate,
			score,
			matchedTerms: semantic.matchedTerms,
		};
	});

	scored.sort((a, b) => {
		if (b.score !== a.score) return b.score - a.score;
		if (b.candidate.glickoMu !== a.candidate.glickoMu) return b.candidate.glickoMu - a.candidate.glickoMu;
		return a.candidate.slug.localeCompare(b.candidate.slug);
	});

	const topScored = scored.slice(0, limit);
	const selectedSlugs = new Set(topScored.map((entry) => entry.candidate.slug));
	const results = topScored.map((entry) =>
		buildSearchResult(
			entry.candidate,
			entry.score,
			toMatchTier(entry.score),
			buildWhyItMatches(entry.candidate, entry.matchedTerms, targetColor, anchor?.brandName ?? null, false),
			indexedAll,
		),
	);

	let discovery: SoraSearchResult | null = null;
	if (includeDiscovery && topScored.length > 0) {
		const seedPool = topScored.slice(0, Math.min(3, topScored.length)).map((e) => e.candidate);
		const discoveryPool = indexedAll.filter((c) => !selectedSlugs.has(c.slug) && (!anchor || c.slug !== anchor.slug));
		if (discoveryPool.length > 0) {
			const rankedNeighbors = discoveryPool
				.map((cand) => {
					let maxSim = 0;
					let bestAnchor = seedPool[0];
					for (const seed of seedPool) {
						const sim = computeGraphSimilarity(seed, cand);
						if (sim > maxSim) {
							maxSim = sim;
							bestAnchor = seed;
						}
					}
					const diversityBoost = cand.vertical !== bestAnchor.vertical ? 0.06 : 0;
					const combined = maxSim * 0.72 + cand.qualityPrior * 0.2 + diversityBoost;
					return { cand, combined, bestAnchor };
				})
				.sort((a, b) => b.combined - a.combined || a.cand.slug.localeCompare(b.cand.slug));

			const pick = rankedNeighbors[0];
			discovery = buildSearchResult(
				pick.cand,
				Math.min(1, pick.combined),
				'discovery',
				buildWhyItMatches(pick.cand, [], targetColor, pick.bestAnchor.brandName, true),
				indexedAll,
			);
		}
	}

	const groups = {
		strong: results.filter((r) => r.match_tier === 'strong'),
		good: results.filter((r) => r.match_tier === 'good'),
		related: results.filter((r) => r.match_tier === 'related'),
		discovery: discovery ? [discovery] : [],
	};

	const matchedCount = tokens.length > 0
		? scored.filter((entry) => entry.matchedTerms.length > 0 || (targetColor && bestPaletteMatch(targetColor, entry.candidate) >= 0.7)).length
		: scored.length;

	return {
		query: safeQuery,
		total_indexed: indexedAll.length,
		matched_count: matchedCount,
		results,
		discovery,
		groups,
	};
}
