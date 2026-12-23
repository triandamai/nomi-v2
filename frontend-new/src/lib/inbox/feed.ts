import { m } from '$lib/paraglide/messages';
import type { InboxRequests, NotificationItem } from '$lib/adapters/api';
import { crewOf } from '$lib/adapters/shell';
import { clock, dayKey, dayLabel } from '$lib/chat/dates';
import { CREW, type CrewId } from '$lib/ds/agents/crew';

export type UpdateEntry = { kind: 'notification'; id: string; title: string; body: string; type: string; link: string | null; read: boolean; at: string };
export type ApprovalEntry = { kind: 'approval'; id: string; sessionId: string; chat: string | null; agent: string; name: string | null; tool: string; description: string | null; input: unknown; at: string };
export type PublishEntry = { kind: 'publish'; id: string; projectId: string; project: string; who: string; note: string | null; files: number; at: string };
export type InviteEntry = { kind: 'invite'; id: string; org: string; who: string; role: string; project: { id: string; name: string } | null; at: string };
export type MoveEntry = { kind: 'move'; id: string; project: string; from: string; to: string; who: string; at: string };

export type RequestEntry = ApprovalEntry | PublishEntry | InviteEntry | MoveEntry;
export type InboxEntry = RequestEntry | UpdateEntry;

export type Filter = 'all' | 'needs' | 'unread';
export type UpdateGroup = { latest: UpdateEntry; repeats: UpdateEntry[]; unread: string[] };
export type Feed = { needs: RequestEntry[]; updates: UpdateGroup[]; earlier: UpdateEntry[] };

const DAY = 24 * 60 * 60_000;
const RECENT = 7 * DAY;
const NOTICE_FOLLOWS_WITHIN = 60_000;

const sentWith = (notice: NotificationItem, at: string) => Math.abs(Date.parse(notice.created_at) - Date.parse(at)) < NOTICE_FOLLOWS_WITHIN;

function isNoticeOf(entry: RequestEntry, notice: NotificationItem): boolean {
	if (entry.kind === 'invite') return notice.link === `/invite/${entry.id}`;
	if (entry.kind === 'move') return notice.kind === 'project' && notice.link === '/projects' && sentWith(notice, entry.at);
	if (entry.kind === 'publish') return notice.kind === 'deploy' && !!notice.link?.startsWith(`/projects/${entry.projectId}/`) && sentWith(notice, entry.at);
	return false;
}

export const isRequest = (entry: InboxEntry): entry is RequestEntry => entry.kind === 'approval' || entry.kind === 'publish' || entry.kind === 'invite' || entry.kind === 'move';

export const noticesOf = (entry: InboxEntry, notifications: NotificationItem[]): string[] =>
	isRequest(entry) ? [...new Set(notifications.filter((notice) => isNoticeOf(entry, notice)).map((notice) => notice.id))] : [];

function requestEntries(requests: InboxRequests | null): RequestEntry[] {
	if (!requests) return [];
	return [
		...requests.approvals.map((item): RequestEntry => ({
			kind: 'approval',
			id: item.message_id,
			sessionId: item.session_id,
			chat: item.chat,
			agent: item.agent,
			name: item.agent_name,
			tool: item.tool_name ?? '',
			description: item.description,
			input: item.input,
			at: item.at,
		})),
		...requests.publish_requests.map((item): RequestEntry => ({
			kind: 'publish',
			id: item.id,
			projectId: item.project_id,
			project: item.project_name,
			who: item.requested_by_name,
			note: item.note,
			files: item.files.length,
			at: item.created_at,
		})),
		...requests.invites.map((item): RequestEntry => ({ kind: 'invite', id: item.code, org: item.org_name, who: item.inviter, role: item.role, project: item.project, at: item.created_at })),
		...requests.transfers.map((item): RequestEntry => ({
			kind: 'move',
			id: item.id,
			project: item.project_name,
			from: item.from_org_name,
			to: item.to_org_name,
			who: item.requested_by_name,
			at: item.created_at,
		})),
	];
}

export function inboxEntries(notifications: NotificationItem[], requests: InboxRequests | null): InboxEntry[] {
	const asked = requestEntries(requests);
	const entries: InboxEntry[] = [...asked];
	const seen = new Set<string>();
	for (const item of notifications) {
		if (seen.has(item.id)) continue;
		seen.add(item.id);
		if (asked.some((entry) => isNoticeOf(entry, item))) continue;
		entries.push({ kind: 'notification', id: item.id, title: item.title, body: item.body, type: item.kind, link: item.link, read: item.read, at: item.created_at });
	}
	return entries;
}

const newestFirst = (a: { at: string }, b: { at: string }) => Date.parse(b.at) - Date.parse(a.at);

export function groupUpdates(updates: UpdateEntry[]): UpdateGroup[] {
	const groups = new Map<string, UpdateEntry[]>();
	for (const update of [...updates].sort(newestFirst)) {
		const about = JSON.stringify([update.type, update.link, update.title]);
		groups.set(about, [...(groups.get(about) ?? []), update]);
	}
	return [...groups.values()].map(([latest, ...repeats]) => ({ latest, repeats, unread: [latest, ...repeats].filter((one) => !one.read).map((one) => one.id) }));
}

export function inboxFeed(entries: InboxEntry[], filter: Filter, now: Date): Feed {
	const updates = entries.filter((entry) => entry.kind === 'notification');
	const isCurrent = (update: UpdateEntry) => !update.read || now.getTime() - Date.parse(update.at) < RECENT;
	if (filter === 'unread') return { needs: [], updates: groupUpdates(updates.filter((update) => !update.read)), earlier: [] };
	const needs = entries.filter(isRequest).sort(newestFirst);
	if (filter === 'needs') return { needs, updates: [], earlier: [] };
	return { needs, updates: groupUpdates(updates.filter(isCurrent)), earlier: updates.filter((update) => !isCurrent(update)).sort(newestFirst) };
}

export function filterCounts(entries: InboxEntry[], counts: { all: number; unread: number }, notifications: NotificationItem[], requests: InboxRequests | null): Record<Filter, number> {
	const asked = requestEntries(requests);
	const shownAsRequests = [...new Map(notifications.filter((notice) => asked.some((entry) => isNoticeOf(entry, notice))).map((notice) => [notice.id, notice])).values()];
	const needs = entries.filter(isRequest).length;
	return {
		all: needs + Math.max(0, counts.all - shownAsRequests.length),
		needs,
		unread: Math.max(0, counts.unread - shownAsRequests.filter((notice) => !notice.read).length),
	};
}

export function entryCrew(entry: InboxEntry): CrewId {
	if (entry.kind === 'approval') return crewOf(entry.agent) ?? 'nomi';
	if (entry.kind === 'notification' && entry.type === 'routine') return 'kala';
	if (entry.kind === 'notification') return entry.type === 'deploy' || entry.type === 'project' ? 'koda' : 'nomi';
	return entry.kind === 'publish' ? 'koda' : 'nomi';
}

const intlLocale = (language: string) => (language === 'id' ? 'id-ID' : 'en-GB');

function crewName(entry: InboxEntry): string {
	const id = entryCrew(entry);
	return CREW.find((member) => member.id === id)?.name ?? '';
}

export const approvalFrom = (entry: ApprovalEntry): string => entry.name || crewName(entry);

export function entryTitle(entry: InboxEntry): string {
	if (entry.kind === 'approval') return m.inbox_approval_title({ name: approvalFrom(entry) });
	if (entry.kind === 'publish') return m.inbox_publish_title({ who: entry.who, project: entry.project });
	if (entry.kind === 'invite') return m.inbox_invite_title({ inviter: entry.who, place: entry.project?.name ?? entry.org });
	if (entry.kind === 'move') return m.inbox_move_title({ who: entry.who, project: entry.project, to: entry.to });
	return entry.title;
}

const JOIN_WORKSPACE: Record<string, () => string> = { owner: m.inbox_invite_owner, admin: m.inbox_invite_admin };
const JOIN_FOR_PROJECT: Record<string, (org: { org: string }) => string> = { owner: m.inbox_invite_project_owner, admin: m.inbox_invite_project_admin };

function inviteDetail(entry: InviteEntry): string {
	if (entry.project) return (JOIN_FOR_PROJECT[entry.role] ?? m.inbox_invite_project_member)({ org: entry.org });
	return (JOIN_WORKSPACE[entry.role] ?? m.inbox_invite_member)();
}

function publishDetail(entry: PublishEntry): string {
	if (entry.note) return entry.note;
	if (entry.files === 0) return m.inbox_publish_preview();
	return entry.files === 1 ? m.inbox_publish_files_one() : m.inbox_publish_files({ count: entry.files });
}

function serviceName(tool: string): string {
	const service = tool.split(/[./:_]/)[0] ?? '';
	return service.charAt(0).toUpperCase() + service.slice(1);
}

export const fieldLabel = (key: string) => {
	const words = key.replace(/[_-]+/g, ' ').trim();
	return words.charAt(0).toUpperCase() + words.slice(1);
};

const isHostingLog = (body: string) => /\n|\bERR!|\berrors?\b|exit code/i.test(body);

export function entryDetail(entry: InboxEntry, language: string): string {
	switch (entry.kind) {
		case 'approval':
			return entry.description || m.inbox_approval_tool({ tool: serviceName(entry.tool) });
		case 'publish':
			return publishDetail(entry);
		case 'invite':
			return inviteDetail(entry);
		case 'move':
			return m.inbox_move_detail({ from: entry.from, to: entry.to });
		case 'notification':
			return entry.type === 'deploy' && isHostingLog(entry.body) ? '' : entry.body;
	}
}

const READS_FIRST = ['to', 'cc', 'subject', 'title'];
const readingOrder = (key: string) => (READS_FIRST.includes(key) ? READS_FIRST.indexOf(key) : READS_FIRST.length);

export function approvalFields(input: unknown): { key: string; value: string }[] {
	if (!input || typeof input !== 'object' || Array.isArray(input)) return [];
	return Object.entries(input).sort(([one], [other]) => readingOrder(one) - readingOrder(other)).flatMap(([key, value]) => {
		if (value === null || value === undefined || value === '') return [];
		return [{ key, value: typeof value === 'string' ? value : JSON.stringify(value) }];
	});
}

export function entryTime(entry: InboxEntry, now: Date, timeZone: string | undefined, language: string): string {
	if (dayKey(entry.at, timeZone) >= dayKey(now, timeZone)) return clock(entry.at, timeZone);
	return new Intl.DateTimeFormat(intlLocale(language), { day: 'numeric', month: 'short', timeZone: timeZone ?? 'UTC' }).format(new Date(entry.at));
}

export function dueLabel(entry: { at: string }, now: Date, timeZone: string | undefined, language: string): string {
	const time = clock(entry.at, timeZone);
	const isTomorrow = dayKey(entry.at, timeZone) === dayKey(new Date(now.getTime() + DAY), timeZone);
	if (!isTomorrow) return `${dayLabel(entry.at, language, now, timeZone)} ${time}`;
	const word = new Intl.RelativeTimeFormat(language, { numeric: 'auto' }).format(1, 'day');
	return `${word.charAt(0).toLocaleUpperCase(language)}${word.slice(1)} ${time}`;
}
