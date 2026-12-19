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
