import { extractIssueKeys } from './projects';
import type { IssueStatus, IssueType } from './types';

export type MatchCard = {
	id: number;
	key: string;
	title: string;
	status: IssueStatus;
	type: IssueType;
	assigneeId: number | null;
	projectId?: number;
};

export type MatchCandidate = MatchCard & { score: number };

export type MatchReason = 'key' | 'branch' | 'title';

export type TaskResolution =
	| { kind: 'claim'; card: MatchCard; reason: MatchReason }
	| { kind: 'choose'; candidates: MatchCandidate[] }
	| { kind: 'missing'; key: string }
	| { kind: 'create' };

const STOP = new Set(
	(
		'a an the and or of to for in on at by with from into onto as is are be it its this that these those when then than so ' +
		'add adds adding fix fixes fixing update updates make makes create build implement improve support new use allow ' +
		'feat feature chore refactor wip task todo please ' +
		'dan atau yang di ke dari untuk dengan pada ini itu agar supaya bisa ' +
		'tambah tambahkan buat bikin perbaiki ubah ganti benerin'
	).split(' '),
);

const CLAIM_SCORE = 0.6;
const CLAIM_LEAD = 0.2;
const CANDIDATE_SCORE = 0.34;
const MIN_SHARED = 2;
const MAX_CANDIDATES = 5;
const MATCHABLE: ReadonlySet<IssueStatus> = new Set(['idea', 'todo', 'in_progress', 'review', 'blocked']);

function stem(word: string): string {
	if (word.length > 3 && word.endsWith('s') && !/(ss|us|is)$/.test(word)) return word.slice(0, -1);
	return word;
}

export function meaningfulWords(text: string): string[] {
	const words = text
		.replace(/\[[^\]]*\]/g, ' ')
		.toLowerCase()
		.split(/[^a-z0-9]+/)
		.filter((w) => w.length > 1 && !/^\d+$/.test(w) && !STOP.has(w))
		.map(stem);
	return [...new Set(words)];
}

function scoreCard(queryWords: Set<string>, title: string): { score: number; shared: number } {
	const words = meaningfulWords(title);
	if (!words.length) return { score: 0, shared: 0 };
	const shared = words.filter((w) => queryWords.has(w)).length;
	return { score: shared / words.length, shared };
}

export function resolveTaskCard(input: {
	cards: MatchCard[];
	callerMemberId: number | null;
	title: string;
	issueKey?: string | null;
	branch?: string | null;
	projectId?: number | null;
	createNew?: boolean;
}): TaskResolution {
	const byKey = new Map(input.cards.map((c) => [c.key.toUpperCase(), c]));

	const explicit = input.issueKey?.trim().toUpperCase();
	if (explicit) {
		const c = byKey.get(explicit);
		return c ? { kind: 'claim', card: c, reason: 'key' } : { kind: 'missing', key: explicit };
	}
	if (input.createNew) return { kind: 'create' };

	for (const key of extractIssueKeys(input.branch ?? '')) {
		const c = byKey.get(key);
		if (c) return { kind: 'claim', card: c, reason: 'branch' };
	}
	for (const key of extractIssueKeys(input.title)) {
		const c = byKey.get(key);
		if (c) return { kind: 'claim', card: c, reason: 'key' };
	}

	const query = new Set(meaningfulWords(`${input.title} ${input.branch ?? ''}`));
	if (!query.size) return { kind: 'create' };

	const scored: MatchCandidate[] = input.cards
		.filter((c) => MATCHABLE.has(c.status) && c.type !== 'epic')
		.filter((c) => input.projectId == null || c.projectId === input.projectId)
		.map((c) => ({ c, ...scoreCard(query, c.title) }))
		.filter((s) => s.shared >= MIN_SHARED && s.score >= CANDIDATE_SCORE)
		.sort((a, b) => b.score - a.score || b.shared - a.shared)
		.map((s) => ({ ...s.c, score: Math.round(s.score * 100) / 100 }));

	if (!scored.length) return { kind: 'create' };
	const [best, next] = scored;
	const clear = best.score >= CLAIM_SCORE && best.score - (next?.score ?? 0) >= CLAIM_LEAD;
	const free = best.assigneeId == null || best.assigneeId === input.callerMemberId;
	if (clear && free) {
		const { score: _score, ...card } = best;
		return { kind: 'claim', card, reason: 'title' };
	}
	return { kind: 'choose', candidates: scored.slice(0, MAX_CANDIDATES) };
}
