import { isDate } from '$lib/domain/dates';
import { parseVersion } from '$lib/domain/semver';
import { PILLARS, PLATFORMS, type ReleaseCategory, type ReleaseFollowUp, type Stats } from '$lib/domain/types';

type Result<T> = { ok: true; value: T } | { ok: false; errors: Record<string, string> };
type Body = Record<string, unknown>;

const text = (v: unknown, max = 500) => (typeof v === 'string' ? v.trim().slice(0, max) : '');
const oneOf = <T extends string>(v: unknown, list: readonly T[]): T | null => (list.includes(v as T) ? (v as T) : null);
const intOrNull = (v: unknown) => {
	const n = typeof v === 'string' && v.trim() !== '' ? Number(v) : v;
	return typeof n === 'number' && Number.isInteger(n) && n > 0 ? n : null;
};
export function safeUrl(v: unknown): string | null {
	const s = typeof v === 'string' ? v.trim() : '';
	return /^https:\/\/[^\s/]+\.[^\s]+$/.test(s) && s.length <= 2000 ? s : null;
}
function links(v: unknown, errors: Record<string, string>, key: string): string[] {
	const list = (Array.isArray(v) ? v : typeof v === 'string' ? v.split(/\n/) : []).map((x) => text(x, 2000)).filter(Boolean);
	if (list.some((x) => !safeUrl(x))) errors[key] = 'Each link must be a full https:// address.';
	return list.slice(0, 20);
}
function optionalUrl(v: unknown, errors: Record<string, string>, key: string): string {
	const s = text(v, 2000);
	if (s && !safeUrl(s)) errors[key] = 'Paste the full https:// link.';
	return s;
}
const done = <T>(value: T, errors: Record<string, string>): Result<T> => (Object.keys(errors).length ? { ok: false, errors } : { ok: true, value });

const STAT_KEYS = ['views', 'likes', 'comments', 'shares', 'saves'] as const;
function stats(v: unknown): Stats | null {
	if (!v || typeof v !== 'object') return null;
	const out: Stats = {};
	for (const k of STAT_KEYS) {
		const raw = (v as Body)[k];
		const n = typeof raw === 'string' ? (raw.trim() === '' ? NaN : Number(raw)) : typeof raw === 'number' ? raw : NaN;
		if (Number.isFinite(n) && n >= 0) out[k] = Math.round(n);
	}
	return Object.keys(out).length ? out : null;
}

export type PostInput = {
	title: string; account: 'nomi' | 'personal'; ownerId: number | null; platform: string; format: string; pillar: string;
	status: 'draft' | 'scheduled' | 'posted'; date: string | null; time: string; driveUrl: string; postUrl: string; caption: string; refs: string[]; stats: Stats | null; ideaId: number | null;
};
export function parsePost(b: Body): Result<PostInput> {
	const errors: Record<string, string> = {};
	const title = text(b.title, 200);
	if (!title) errors.title = 'Give it a title.';
	const account = oneOf(b.account, ['nomi', 'personal'] as const) ?? 'personal';
	const ownerId = intOrNull(b.ownerId);
	if (account === 'personal' && !ownerId) errors.ownerId = 'Pick whose account this goes on.';
	const platform = oneOf(b.platform, PLATFORMS);
	if (!platform) errors.platform = 'Pick a platform.';
	const status = oneOf(b.status, ['draft', 'scheduled', 'posted'] as const);
	if (!status) errors.status = 'Pick a status.';
	const date = isDate(b.date) ? b.date : null;
	if (status && status !== 'draft' && !date) errors.date = 'Pick a date.';
	const time = typeof b.time === 'string' && /^\d{2}:\d{2}$/.test(b.time) ? b.time : '';
	const pillar = oneOf(b.pillar, PILLARS) ?? '';
	return done(
		{
			title, account, ownerId, platform: platform ?? '', format: text(b.format, 40), pillar, status: status ?? 'draft', date, time,
			driveUrl: optionalUrl(b.driveUrl, errors, 'driveUrl'), postUrl: optionalUrl(b.postUrl, errors, 'postUrl'),
			caption: text(b.caption, 5000), refs: links(b.refs, errors, 'refs'), stats: stats(b.stats), ideaId: intOrNull(b.ideaId),
		},
		errors,
	);
}

export type IdeaInput = { text: string; refs: string[]; pillar: string; platform: string; status: 'open' | 'planned' | 'archived' };
export function parseIdea(b: Body): Result<IdeaInput> {
	const errors: Record<string, string> = {};
	const t = text(b.text, 2000);
	if (!t) errors.text = 'Write the idea first.';
	return done({ text: t, refs: links(b.refs, errors, 'refs'), pillar: oneOf(b.pillar, PILLARS) ?? '', platform: oneOf(b.platform, PLATFORMS) ?? '', status: oneOf(b.status, ['open', 'planned', 'archived'] as const) ?? 'open' }, errors);
}

export type ItemInput = { title: string; area: 'launch' | 'content' | 'tools' | 'ops'; owner: string; status: 'todo' | 'doing' | 'blocked' | 'done'; due: string | null; notes: string };
export function parseItem(b: Body): Result<ItemInput> {
	const errors: Record<string, string> = {};
	const title = text(b.title, 200);
	if (!title) errors.title = 'Name the item.';
	const area = oneOf(b.area, ['launch', 'content', 'tools', 'ops'] as const);
	if (!area) errors.area = 'Pick an area.';
	const status = oneOf(b.status, ['todo', 'doing', 'blocked', 'done'] as const);
	if (!status) errors.status = 'Pick a status.';
	return done({ title, area: area ?? 'ops', owner: text(b.owner, 80) || 'Unassigned', status: status ?? 'todo', due: isDate(b.due) ? b.due : null, notes: text(b.notes, 2000) }, errors);
}

export type BudgetInput = { item: string; forWho: string; qty: number; unit: number; currency: 'IDR' | 'USD'; period: 'month' | 'year' | 'once'; paidBy: string; notes: string; status: 'planned' | 'bought' | 'reimbursed' };
export function parseBudget(b: Body): Result<BudgetInput> {
	const errors: Record<string, string> = {};
	const item = text(b.item, 120);
	if (!item) errors.item = 'Name the cost.';
	const qty = Number(b.qty), unit = Number(b.unit);
	if (!(qty > 0)) errors.qty = 'Use 1 or more.';
	if (!(unit >= 0)) errors.unit = 'Enter a price.';
	return done(
		{ item, forWho: text(b.forWho, 120), qty: qty > 0 ? qty : 1, unit: unit >= 0 ? unit : 0, currency: oneOf(b.currency, ['IDR', 'USD'] as const) ?? 'IDR', period: oneOf(b.period, ['month', 'year', 'once'] as const) ?? 'once', paidBy: text(b.paidBy, 80), notes: text(b.notes, 500), status: oneOf(b.status, ['planned', 'bought', 'reimbursed'] as const) ?? 'planned' },
		errors,
	);
}

const NOTES_MAX = 20000;

export type BranchInput = { kind: 'staging' | 'release'; version: string; source: string };
export function parseBranchInput(b: Body): Result<BranchInput> {
	const errors: Record<string, string> = {};
	const kind = oneOf(b.kind, ['staging', 'release'] as const);
	if (!kind) errors.kind = 'Pick staging or release.';
	const version = text(b.version, 100);
	if (!version) errors.version = 'Enter a version like 0.2.0.';
	const source = text(b.source, 200);
	if (!source) errors.source = 'Pick the branch to cut from.';
	return done({ kind: kind ?? 'staging', version, source }, errors);
}

export type DraftInput = { category: 'platform' | 'desk'; branch: string; followUp?: ReleaseFollowUp } | { category: 'native'; branch: string; version: string; buildType: 'release' | 'debug' };
export function parseDraftInput(b: Body): Result<DraftInput> {
	const errors: Record<string, string> = {};
	const category: ReleaseCategory = oneOf(b.category, ['platform', 'desk', 'native'] as const) ?? 'platform';
	const branch = text(b.branch, 200);
	if (!branch) errors.branch = 'Pick a branch.';
	if (category !== 'native') {
		if (b.followUp !== undefined && b.followUp !== '') {
			const followUp = oneOf(b.followUp, ['patch', 'hotfix'] as const);
			if (!followUp) errors.followUp = 'Pick patch or hotfix.';
			return done(followUp ? { category, branch, followUp } : { category, branch }, errors);
		}
		return done({ category, branch }, errors);
	}
	const version = text(b.version, 100);
	if (!parseVersion(version)) errors.version = 'Use a version like 1.0.1.';
	const rawBuildType = b.buildType === undefined || b.buildType === '' ? 'release' : oneOf(b.buildType, ['release', 'debug'] as const);
	if (!rawBuildType) errors.buildType = 'Pick release or debug.';
	return done({ category, branch, version, buildType: rawBuildType ?? 'release' }, errors);
}

export type NotesInput = { notes: string };
export function parseNotesInput(b: Body): Result<NotesInput> {
	const errors: Record<string, string> = {};
	if (typeof b.notes !== 'string') errors.notes = 'Write the release notes.';
	else if (b.notes.length > NOTES_MAX) errors.notes = `Keep the notes under ${NOTES_MAX.toLocaleString('en-US')} characters.`;
	return done({ notes: typeof b.notes === 'string' ? b.notes : '' }, errors);
}
