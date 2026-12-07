import type { ChatChannelSummary, Member } from './types';

export const QUICK_REACTIONS = ['👀', '✅', '🙌', '🔥', '❤️', '😂', '🚀', '👍'] as const;

export function slugifyChannel(raw: string): string {
	return raw
		.toLowerCase()
		.trim()
		.replace(/^#+/, '')
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')
		.slice(0, 48);
}

export function dmKeyFor(memberIds: number[]): string {
	const uniq = [...new Set(memberIds.filter((n) => Number.isInteger(n) && n > 0))].sort((a, b) => a - b);
	if (uniq.length === 1) return `self:${uniq[0]}`;
	return uniq.join(':');
}

const ISSUE_KEY_RE = /\b([A-Z]{2,8}-\d{1,5})\b/g;

export function extractIssueKeys(body: string): string[] {
	const out = new Set<string>();
	for (const m of body.matchAll(ISSUE_KEY_RE)) {
		out.add(m[1]);
	}
	return [...out];
}

export function extractMentions(body: string, members: Pick<Member, 'id' | 'name'>[]): { memberIds: number[]; mentionChannel: boolean } {
	const lower = body.toLowerCase();
	const mentionChannel = /(^|[\s(])@(channel|here|all)\b/.test(lower);
	const memberIds = new Set<number>();
	for (const m of members) {
		const first = m.name.trim().toLowerCase().split(/\s+/)[0];
		if (!first) continue;
		const fullEsc = m.name.trim().toLowerCase().replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
		const firstEsc = first.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
		if (new RegExp(`(^|[\\s(])@(${fullEsc}|${firstEsc})\\b`, 'i').test(body)) {
			memberIds.add(m.id);
		}
	}
	return { memberIds: [...memberIds], mentionChannel };
}

const URL_RE = /\bhttps?:\/\/[^\s<>()]+/gi;

export function extractUrls(body: string): string[] {
	const out = new Set<string>();
	for (const m of body.matchAll(URL_RE)) {
		const cleaned = m[0].replace(/[.,;:!?)]+$/, '');
		out.add(cleaned);
	}
	return [...out];
}

export type ParsedChatSearch = {
	text: string;
	inChannel: string | null;
	fromMember: string | null;
	hasFile: boolean;
	hasLink: boolean;
};

export function parseChatSearchQuery(raw: string): ParsedChatSearch {
	let inChannel: string | null = null;
	let fromMember: string | null = null;
	let hasFile = false;
	let hasLink = false;

	const tokens = raw.trim().split(/\s+/).filter(Boolean);
	const rest: string[] = [];

	for (const tok of tokens) {
		const lower = tok.toLowerCase();
		if (lower.startsWith('in:')) {
			inChannel = tok.slice(3).replace(/^#/, '').trim() || null;
		} else if (lower.startsWith('from:')) {
			fromMember = tok.slice(5).replace(/^@/, '').trim() || null;
		} else if (lower === 'has:file' || lower === 'has:image' || lower === 'has:attachment') {
			hasFile = true;
		} else if (lower === 'has:link' || lower === 'has:url') {
			hasLink = true;
		} else {
			rest.push(tok);
		}
	}

	return {
		text: rest.join(' ').trim(),
		inChannel,
		fromMember,
		hasFile,
		hasLink,
	};
}

export function channelDisplayName(ch: Pick<ChatChannelSummary, 'kind' | 'name' | 'memberIds'>, members: Pick<Member, 'id' | 'name'>[], meId: number | null): string {
	if (ch.kind === 'public' || ch.kind === 'private') return ch.name;
	const others = ch.memberIds.filter((id) => id !== meId);
	if (others.length === 0) {
		const self = members.find((m) => m.id === meId);
		return self ? `${self.name} (you)` : 'Notes to self';
	}
	const names = others.map((id) => members.find((m) => m.id === id)?.name ?? `Member #${id}`);
	return names.join(', ');
}

export function formatChatTime(iso: string): string {
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '';
	return new Intl.DateTimeFormat('en-US', { hour: 'numeric', minute: '2-digit', hour12: true, timeZone: 'Asia/Jakarta' }).format(d);
}

export function formatChatDateKey(iso: string): string {
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '';
	const parts = new Intl.DateTimeFormat('en-CA', { year: 'numeric', month: '2-digit', day: '2-digit', timeZone: 'Asia/Jakarta' }).format(d);
	return parts;
}

export function formatChatDateLabel(dateKey: string, todayKey: string): string {
	if (dateKey === todayKey) return 'Today';
	const d = new Date(dateKey + 'T12:00:00Z');
	const t = new Date(todayKey + 'T12:00:00Z');
	const diffDays = Math.round((t.getTime() - d.getTime()) / 86_400_000);
	if (diffDays === 1) return 'Yesterday';
	return new Intl.DateTimeFormat('en-US', { weekday: 'long', month: 'long', day: 'numeric', ...(d.getUTCFullYear() !== t.getUTCFullYear() ? { year: 'numeric' } : {}) }).format(d);
}

export function messageSnippet(body: string, attachmentCount = 0): string {
	const cleaned = body
		.replace(/```[\s\S]*?```/g, '[code]')
		.replace(/`([^`]+)`/g, '$1')
		.replace(/\*\*([^*]+)\*\*/g, '$1')
		.replace(/\*([^*]+)\*/g, '$1')
		.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
		.replace(/\s+/g, ' ')
		.trim();
	if (cleaned) return cleaned.length > 110 ? cleaned.slice(0, 109) + '…' : cleaned;
	if (attachmentCount === 1) return 'Shared an attachment';
	if (attachmentCount > 1) return `Shared ${attachmentCount} attachments`;
	return '';
}
