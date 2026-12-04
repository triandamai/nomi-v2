import { addDays, weekStart } from '$lib/domain/dates';
import { postState, statsDue, weekNeeds } from '$lib/domain/schedule';
import type { Member, Post } from '$lib/domain/types';
import type { Workspace } from '$lib/server/repo';
import type { Tone } from './Pill.svelte';

export type { Workspace };

export const memberName = (ws: Workspace, id: number | null | undefined) => ws.members.find((m) => m.id === id)?.name ?? null;
export const founders = (ws: Workspace): Member[] => ws.members.filter((m) => m.isFounder && m.active);
export const TBD = '@nomibuild post (topic TBD)';
export const isTbd = (p: Post) => p.title === TBD;

export const STATE_TONE: Record<string, Tone> = { posted: 'go', missed: 'stop', draft: 'muted', scheduled: 'info' };
export const STATE_TEXT: Record<string, string> = { posted: 'Posted', missed: 'Not posted', draft: 'Draft', scheduled: 'Scheduled' };
export const ITEM_TONE: Record<string, Tone> = { todo: 'muted', doing: 'info', blocked: 'stop', done: 'go' };
export const ITEM_TEXT: Record<string, string> = { todo: 'To do', doing: 'Doing', blocked: 'Blocked', done: 'Done' };

export function compact(n: number | undefined | null): string {
	const v = Number(n) || 0;
	if (v >= 1e6) return (v / 1e6).toFixed(v >= 1e7 ? 0 : 1) + 'M';
	if (v >= 1e4) return Math.round(v / 1e3) + 'K';
	if (v >= 1e3) return (v / 1e3).toFixed(1) + 'K';
	return String(Math.round(v));
}
export function money(n: number, cur: 'IDR' | 'USD') {
	return cur === 'IDR' ? 'Rp' + Math.round(n).toLocaleString('id-ID') : '$' + (Math.round(n * 100) / 100).toLocaleString('en-US');
}
export function timeAgo(isoTs: string, now = Date.now()) {
	const s = Math.max(0, Math.round((now - new Date(isoTs).getTime()) / 1000));
	if (s < 60) return 'just now';
	if (s < 3600) return `${Math.floor(s / 60)}m ago`;
	if (s < 86400) return `${Math.floor(s / 3600)}h ago`;
	return `${Math.floor(s / 86400)}d ago`;
}
export const dmFor = (ws: Workspace, memberId: number, date: string) => ws.dms.find((d) => d.memberId === memberId && d.date === date)?.count ?? 0;

export type Attention = { tone: Tone; text: string; sub: string; post?: Post; href?: string };
/** What someone should look at now, most urgent first. */
export function attention(ws: Workspace): Attention[] {
	const t = ws.today, ws0 = weekStart(t), out: Attention[] = [];
	for (const p of ws.posts.filter((p) => postState(p, t) === 'missed'))
		out.push({ tone: 'stop', text: `Not marked posted: ${isTbd(p) ? '@nomibuild slot' : p.title}`, sub: `${memberName(ws, p.ownerId) ?? 'Unassigned'} · ${p.date}`, post: p });
	for (const p of ws.posts.filter((p) => isTbd(p) && p.date && p.date >= t && p.date <= addDays(t, 2) && p.status !== 'posted'))
		out.push({ tone: 'warn', text: `${memberName(ws, p.ownerId) ?? 'Someone'} hasn’t set a topic for @nomibuild`, sub: `${p.date} · ${p.time}`, post: p });
	for (const p of ws.posts.filter((p) => statsDue(p, t))) out.push({ tone: 'warn', text: `Add stats: ${p.title}`, sub: `${memberName(ws, p.ownerId) ?? ''} · posted ${p.date}`, post: p });
	for (const m of founders(ws)) {
		const now = weekNeeds(ws.posts, m.id, ws0, ws.settings.targets), next = weekNeeds(ws.posts, m.id, addDays(ws0, 7), ws.settings.targets);
		if (now) out.push({ tone: 'warn', text: `${m.name}: ${now} personal post${now > 1 ? 's' : ''} not scheduled this week`, sub: 'Founder schedule', href: `/calendar?who=${m.id}` });
		else if (next) out.push({ tone: 'muted', text: `${m.name}: next week needs ${next} more`, sub: 'Due before Sunday', href: `/calendar?who=${m.id}` });
	}
	for (const i of ws.items.filter((i) => i.status === 'blocked')) out.push({ tone: 'stop', text: `Blocked: ${i.title}`, sub: i.owner, href: '/plan' });
	for (const i of ws.items.filter((i) => i.status !== 'done' && i.due && i.due < t)) out.push({ tone: 'stop', text: `Overdue: ${i.title}`, sub: `${i.owner} · due ${i.due}`, href: '/plan' });
	return out;
}
