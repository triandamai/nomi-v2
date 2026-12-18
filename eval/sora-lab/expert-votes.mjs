import { randomUUID } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

const VALID_MODES = new Set(['pairwise', 'single_swipe']);
const VALID_VERDICTS = new Set(['approve', 'reject', 'super_like', 'tie', 'left', 'right']);
const SINGLE_SWIPE_VERDICTS = new Set(['approve', 'reject', 'super_like']);
const VALID_SUBJECT_TYPES = new Set(['sora_gen', 'reference']);

const GLICKO_SCALE = 173.7178;
const DEFAULT_MU = 1500;
const DEFAULT_PHI = 350;
const DEFAULT_SIGMA = 0.06;
const DEFAULT_TAU = 0.5;
const GLICKO_EPSILON = 1e-6;

const COACH_HINTS = {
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

function requireNonEmptyString(value, fieldName) {
	if (typeof value !== 'string' || !value.trim()) {
		throw new Error(`${fieldName} must be a non-empty string`);
	}
	return value.trim();
}

function normalizeOptionalString(value) {
	if (value === undefined || value === null) return null;
	if (typeof value !== 'string') {
		throw new Error('Optional string field must be a string');
	}
	const trimmed = value.trim();
	return trimmed || null;
}

function normalizeReasonTags(tags) {
	if (tags === undefined || tags === null) return [];
	if (!Array.isArray(tags)) {
		throw new Error('reason_tags must be an array of strings');
	}
	const out = [];
	const seen = new Set();
	for (const tag of tags) {
		if (typeof tag !== 'string') {
			throw new Error('reason_tags entries must be strings');
		}
		const trimmed = tag.trim();
		if (trimmed && !seen.has(trimmed)) {
			seen.add(trimmed);
			out.push(trimmed);
		}
	}
	return out;
}

/**
 * Sanitizes an expert identifier into a safe, lowercase filename stem.
 */
export function sanitizeExpertId(id) {
	if (typeof id !== 'string') {
		throw new Error('expert_id must be a non-empty string');
	}
	const trimmed = id.trim().toLowerCase();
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
 * Validates and appends an immutable expert vote event to `<votesDir>/<expert_id>.votes.jsonl`.
 */
export function recordVote(votesDir, voteInput) {
	const dir = requireNonEmptyString(votesDir, 'votesDir');
	if (!voteInput || typeof voteInput !== 'object') {
		throw new Error('voteInput must be an object');
	}

	const expertId = sanitizeExpertId(voteInput.expert_id);
	const mode = requireNonEmptyString(voteInput.mode, 'mode');
	if (!VALID_MODES.has(mode)) {
		throw new Error(`Invalid mode "${mode}"`);
	}

	const verdict = requireNonEmptyString(voteInput.verdict, 'verdict');
	if (!VALID_VERDICTS.has(verdict)) {
		throw new Error(`Invalid verdict "${verdict}"`);
	}

	const subjectType = requireNonEmptyString(voteInput.subject_type, 'subject_type');
	if (!VALID_SUBJECT_TYPES.has(subjectType)) {
		throw new Error(`Invalid subject_type "${subjectType}"`);
	}

	const winnerId = normalizeOptionalString(voteInput.winner_id);
	const loserId = normalizeOptionalString(voteInput.loser_id);
	const candidateId = normalizeOptionalString(voteInput.candidate_id);

	if (mode === 'pairwise') {
		if (!winnerId || !loserId) {
			throw new Error('pairwise mode requires non-empty winner_id and loser_id');
		}
	} else {
		if (!candidateId) {
			throw new Error('single_swipe mode requires non-empty candidate_id');
		}
		if (!SINGLE_SWIPE_VERDICTS.has(verdict)) {
			throw new Error(`Invalid verdict "${verdict}" for single_swipe mode`);
		}
	}

	const comment = voteInput.comment === undefined || voteInput.comment === null
		? ''
		: (() => {
				if (typeof voteInput.comment !== 'string') {
					throw new Error('comment must be a string');
				}
				return voteInput.comment;
			})();

	const event = Object.freeze({
		event_id: randomUUID(),
		timestamp: new Date().toISOString(),
		expert_id: expertId,
		expert_role: normalizeOptionalString(voteInput.expert_role),
		mode,
		subject_type: subjectType,
		scenario_id: normalizeOptionalString(voteInput.scenario_id),
		winner_id: winnerId,
		loser_id: loserId,
		candidate_id: candidateId,
		verdict,
		reason_tags: Object.freeze(normalizeReasonTags(voteInput.reason_tags)),
		comment,
	});

	fs.mkdirSync(dir, { recursive: true });
	const filePath = path.join(dir, `${expertId}.votes.jsonl`);
	fs.appendFileSync(filePath, `${JSON.stringify(event)}\n`, 'utf8');
	return event;
}

function compareVoteOrder(a, b) {
	const tsA = String(a?.timestamp ?? '');
	const tsB = String(b?.timestamp ?? '');
	if (tsA !== tsB) return tsA < tsB ? -1 : 1;
	const idA = String(a?.event_id ?? '');
	const idB = String(b?.event_id ?? '');
	if (idA !== idB) return idA < idB ? -1 : 1;
	return 0;
}

/**
 * Loads all `*.votes.jsonl` events from `votesDir`, sorted by `(timestamp, event_id)`.
 */
export function loadAllVotes(votesDir) {
	if (!votesDir || !fs.existsSync(votesDir)) {
		return [];
	}
	const entries = fs.readdirSync(votesDir, { withFileTypes: true });
	const files = entries
		.filter((entry) => entry.isFile() && entry.name.endsWith('.votes.jsonl'))
		.map((entry) => entry.name)
		.sort();

	const votes = [];
	for (const fileName of files) {
		const raw = fs.readFileSync(path.join(votesDir, fileName), 'utf8');
		const lines = raw.split('\n');
		for (const line of lines) {
			const trimmed = line.trim();
			if (!trimmed) continue;
			votes.push(JSON.parse(trimmed));
		}
	}

	votes.sort(compareVoteOrder);
	return votes;
}

function glickoG(phi) {
	return 1 / Math.sqrt(1 + (3 * phi * phi) / (Math.PI * Math.PI));
}

function glickoE(mu, oppMu, oppPhi) {
	return 1 / (1 + Math.exp(-glickoG(oppPhi) * (mu - oppMu)));
}

function solveVolatility(phi, sigma, v, delta, tau) {
	const a = Math.log(sigma * sigma);
	const phiSq = phi * phi;
	const deltaSq = delta * delta;
	const tauSq = tau * tau;

	const f = (x) => {
		const ex = Math.exp(x);
		const denom = phiSq + v + ex;
		return (ex * (deltaSq - phiSq - v - ex)) / (2 * denom * denom) - (x - a) / tauSq;
	};

	let A = a;
	let B;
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

function updateGlicko2Player(player, encounters, tau) {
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

function getOrCreatePlayer(players, id, subjectType) {
	let entry = players.get(id);
	if (!entry) {
		entry = {
			id,
			subject_type: subjectType ?? null,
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

function assignTasteTier(mu, totalMatches) {
	if (mu >= 1580 && totalMatches >= 2) return 'strong';
	if (mu >= 1500) return 'good';
	if (mu >= 1420) return 'related';
	return 'discovery';
}

/**
 * Computes Glicko-2 ratings, confidence intervals, and Taste tiers from vote events.
 */
export function computeLeaderboard(votes, options = {}) {
	const tau = Number.isFinite(Number(options.tau)) ? Number(options.tau) : DEFAULT_TAU;
	const orderedVotes = [...(votes ?? [])].sort(compareVoteOrder);
	const players = new Map();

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
 * Aggregates rejection and pairwise-loss reason tags into an actionable coach digest.
 */
export function buildRejectionCoachDigest(votes) {
	const groups = new Map();

	for (const vote of votes ?? []) {
		if (!vote || !Array.isArray(vote.reason_tags) || vote.reason_tags.length === 0) continue;

		let affectedSubject = null;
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
				entry = {
					tag,
					count: 0,
					subjects: new Set(),
					scenarios: new Set(),
				};
				groups.set(tag, entry);
			}
			entry.count += 1;
			if (affectedSubject) entry.subjects.add(affectedSubject);
			if (vote.scenario_id) entry.scenarios.add(vote.scenario_id);
		}
	}

	const digest = [...groups.values()].map((entry) => ({
		tag: entry.tag,
		count: entry.count,
		affected_subjects: [...entry.subjects].sort(),
		scenarios: [...entry.scenarios].sort(),
		hint:
			COACH_HINTS[entry.tag] ??
			`Address recurring "${entry.tag}" issues across affected subjects before next generation.`,
	}));

	digest.sort((a, b) => {
		if (b.count !== a.count) return b.count - a.count;
		return a.tag < b.tag ? -1 : a.tag > b.tag ? 1 : 0;
	});

	return digest;
}

function resolveLlmWinner(item) {
	if (!item || typeof item !== 'object') return null;
	if (typeof item.winner_id === 'string' && item.winner_id.trim()) {
		return item.winner_id.trim();
	}
	if (item.winner_side === 'candidate' && item.candidate_id) {
		return String(item.candidate_id);
	}
	if (item.winner_side === 'baseline' && item.baseline_id) {
		return String(item.baseline_id);
	}
	if (item.winner_side === 'tie') {
		return 'tie';
	}
	return null;
}

/**
 * Surfaces scenarios where majority Tier-1 human expert verdict disagrees with Tier-2 LLM judge winner.
 */
export function buildDisagreementSpotlight(votes, llmResults = []) {
	const llmByScenario = new Map();
	for (const item of llmResults ?? []) {
		const key = item?.scenario_id ?? item?.pair_id;
		const llmWinner = resolveLlmWinner(item);
		if (key && llmWinner) {
			llmByScenario.set(key, llmWinner);
		}
	}

	const scenarioBuckets = new Map();
	for (const vote of votes ?? []) {
		if (!vote || vote.mode !== 'pairwise') continue;
		const key = vote.scenario_id ?? vote.pair_id;
		if (!key || !llmByScenario.has(key)) continue;

		let bucket = scenarioBuckets.get(key);
		if (!bucket) {
			bucket = {
				total: 0,
				winCounts: new Map(),
				reasonTags: new Set(),
			};
			scenarioBuckets.set(key, bucket);
		}
		bucket.total += 1;
		if (vote.verdict !== 'tie' && vote.winner_id) {
			bucket.winCounts.set(vote.winner_id, (bucket.winCounts.get(vote.winner_id) ?? 0) + 1);
		}
		if (Array.isArray(vote.reason_tags)) {
			for (const tag of vote.reason_tags) {
				if (typeof tag === 'string' && tag.trim()) {
					bucket.reasonTags.add(tag.trim());
				}
			}
		}
	}

	const disagreements = [];
	for (const [scenarioId, bucket] of scenarioBuckets.entries()) {
		const sortedWinners = [...bucket.winCounts.entries()].sort((a, b) => b[1] - a[1]);
		if (sortedWinners.length === 0) continue;

		const [topWinner, topCount] = sortedWinners[0];
		const secondCount = sortedWinners[1]?.[1] ?? 0;
		if (topCount <= secondCount) continue;

		const llmWinner = llmByScenario.get(scenarioId);
		if (topWinner !== llmWinner) {
			disagreements.push({
				scenario_id: scenarioId,
				expert_winner: topWinner,
				llm_winner: llmWinner,
				expert_votes: {
					total: bucket.total,
					winner_votes: topCount,
					counts: Object.fromEntries(sortedWinners),
				},
				reason_tags: [...bucket.reasonTags].sort(),
			});
		}
	}

	disagreements.sort((a, b) => (a.scenario_id < b.scenario_id ? -1 : a.scenario_id > b.scenario_id ? 1 : 0));
	return disagreements;
}

function voteInvolvesSubject(vote, subjectId) {
	return (
		vote?.candidate_id === subjectId ||
		vote?.winner_id === subjectId ||
		vote?.loser_id === subjectId
	);
}

/**
 * Summarizes Tier-1 human expert Glicko-2 ratings and quorum status for promotion gating.
 */
export function summarizeExpertsForGate(votes, baselineId, candidateId, options = {}) {
	const minVotes = Number.isFinite(Number(options.minExpertVotes))
		? Number(options.minExpertVotes)
		: 3;
	const allVotes = Array.isArray(votes) ? votes : [];
	const relevantVotes = allVotes.filter(
		(v) => voteInvolvesSubject(v, baselineId) || voteInvolvesSubject(v, candidateId),
	);

	const board = computeLeaderboard(allVotes, options);
	const byId = new Map(board.map((row) => [row.id, row]));

	const baseRow = byId.get(baselineId);
	const candRow = byId.get(candidateId);

	const baseline = {
		id: baselineId,
		mu: baseRow ? baseRow.mu : DEFAULT_MU,
		phi: baseRow ? baseRow.phi : DEFAULT_PHI,
		matches: baseRow ? baseRow.total_matches : 0,
	};
	const candidate = {
		id: candidateId,
		mu: candRow ? candRow.mu : DEFAULT_MU,
		phi: candRow ? candRow.phi : DEFAULT_PHI,
		matches: candRow ? candRow.total_matches : 0,
	};

	const totalVotes = relevantVotes.length;
	let passed = true;
	let reason = `Tier-1 expert gate passed (${candidate.mu} >= ${baseline.mu} across ${totalVotes} votes)`;

	if (totalVotes < minVotes) {
		passed = false;
		reason = `Insufficient Tier-1 expert votes (${totalVotes} < ${minVotes})`;
	} else if (candidate.mu < baseline.mu) {
		passed = false;
		reason = `Candidate expert rating (${candidate.mu}) < baseline (${baseline.mu})`;
	}

	return {
		baseline,
		candidate,
		totalVotes,
		passed,
		reason,
	};
}
