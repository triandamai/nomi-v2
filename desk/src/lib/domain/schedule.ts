import { addDays, isDate } from './dates';
import type { Post, Stats, Targets } from './types';

export type PostState = 'posted' | 'missed' | 'draft' | 'scheduled';
export const STATE_LABEL: Record<PostState, string> = { posted: 'Posted', missed: 'Not posted yet', draft: 'Draft', scheduled: 'Scheduled' };

export function postState(p: Post, today: string): PostState {
	if (p.status === 'posted') return 'posted';
	if (isDate(p.date) && p.date < today) return 'missed';
	return p.status === 'draft' ? 'draft' : 'scheduled';
}
const n = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);
export const interactions = (s: Stats | null) => (s ? n(s.likes) + n(s.comments) + n(s.shares) + n(s.saves) : 0);
export const hasStats = (p: Post) => !!p.stats && (n(p.stats.views) > 0 || interactions(p.stats) > 0);
export const engagementRate = (s: Stats | null) => (s && n(s.views) > 0 ? interactions(s) / n(s.views) : 0);
/** Posted at least two days ago and still without numbers. */
export const statsDue = (p: Post, today: string) => p.status === 'posted' && !hasStats(p) && isDate(p.date) && p.date <= addDays(today, -2);
export const isReel = (p: Post) => p.platform === 'Instagram' || p.platform === 'TikTok';

export function weekCounts(posts: Post[], memberId: number, ws: string) {
	const we = addDays(ws, 6);
	const mine = posts.filter((p) => p.account === 'personal' && p.ownerId === memberId && p.status !== 'draft' && isDate(p.date) && p.date >= ws && p.date <= we);
	const c = { reels: { done: 0, planned: 0 }, x: { done: 0, planned: 0 }, days: 0, posts: mine };
	for (const p of mine) {
		const k = isReel(p) ? 'reels' : p.platform === 'X' ? 'x' : null;
		if (k) c[k][p.status === 'posted' ? 'done' : 'planned']++;
	}
	c.days = new Set(mine.map((p) => p.date)).size;
	return c;
}
export function weekNeeds(posts: Post[], memberId: number, ws: string, t: Targets) {
	const c = weekCounts(posts, memberId, ws);
	return Math.max(0, t.reels - c.reels.done - c.reels.planned) + Math.max(0, t.x - c.x.done - c.x.planned);
}
