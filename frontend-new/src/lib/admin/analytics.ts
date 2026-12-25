import type {
	AdminAnalyticsChat,
	AdminAnalyticsCrewStat,
	AdminAnalyticsHome,
	AdminAnalyticsOverview,
	AnalyticsRange,
	AnalyticsSection,
	AnalyticsViewport,
} from './api';
import type { CrewId } from '$lib/ds/agents/crew';

export type CrewSortKey = 'name' | 'turns' | 'unique_users' | 'group_turns' | 'positive_pct' | 'stop_pct' | 'error_pct';
export type SortDirection = 'asc' | 'desc';

export function parseRange(raw: string | null | undefined): AnalyticsRange {
	if (raw === '7d' || raw === '90d') return raw;
	return '30d';
}

export function parseViewport(raw: string | null | undefined): AnalyticsViewport {
	if (raw === 'desktop' || raw === 'tablet' || raw === 'mobile') return raw;
	return 'all';
}

export function parseSection(raw: string | null | undefined): AnalyticsSection {
	if (raw === 'home' || raw === 'chat') return raw;
	return 'overview';
}

export function analyticsHref(params: {
	range: AnalyticsRange;
	viewport: AnalyticsViewport;
	section: AnalyticsSection;
}): string {
	const sp = new URLSearchParams();
	sp.set('range', params.range);
	if (params.viewport !== 'all') sp.set('viewport', params.viewport);
	if (params.section !== 'overview') sp.set('section', params.section);
	return `/admin/analytics?${sp.toString()}`;
}

export function exportHref(params: {
	range: AnalyticsRange;
	viewport: AnalyticsViewport;
	section: AnalyticsSection;
}): string {
	const sp = new URLSearchParams();
	sp.set('section', params.section);
	sp.set('range', params.range);
	sp.set('viewport', params.viewport);
	return `/admin/analytics/export?${sp.toString()}`;
}

export function formatPercent(value: number | null | undefined, language: string): string {
	if (value === null || value === undefined || !Number.isFinite(value)) return '—';
	return `${new Intl.NumberFormat(language === 'id' ? 'id-ID' : 'en-US', { maximumFractionDigits: 1 }).format(value)}%`;
}

export function formatDecimal(value: number | null | undefined, language: string): string {
	if (value === null || value === undefined || !Number.isFinite(value)) return '—';
	return new Intl.NumberFormat(language === 'id' ? 'id-ID' : 'en-US', { maximumFractionDigits: 1 }).format(value);
}

export function waitTime(seconds: number | null, language: string): string {
	if (seconds === null || !Number.isFinite(seconds)) return '—';
	const [value, unit] = seconds < 90 ? [seconds, 'second'] : seconds < 5400 ? [seconds / 60, 'minute'] : [seconds / 3600, 'hour'];
	return new Intl.NumberFormat(language === 'id' ? 'id-ID' : 'en-US', { style: 'unit', unit, unitDisplay: 'short', maximumFractionDigits: unit === 'hour' ? 1 : 0 }).format(value);
}

export function shortDay(isoDate: string, language: string): string {
	const [y, mo, d] = isoDate.split('-').map(Number);
	if (!y || !mo || !d) return isoDate;
	return new Intl.DateTimeFormat(language === 'id' ? 'id-ID' : 'en-GB', {
		day: 'numeric',
		month: 'short',
		timeZone: 'UTC',
	}).format(new Date(Date.UTC(y, mo - 1, d)));
}

export function overviewIsQuiet(data: AdminAnalyticsOverview): boolean {
	return (
		data.kpis.mau === 0 &&
		data.kpis.total_prompts === 0 &&
		data.kpis.total_replies === 0 &&
		data.kpis.shares_created === 0 &&
		data.funnel.every((step) => step.users === 0)
	);
}

export function homeIsQuiet(data: AdminAnalyticsHome): boolean {
	return (
		data.entry_points.length === 0 &&
		data.composer_modes.length === 0 &&
		data.top_starters.length === 0 &&
		data.community_actions.length === 0 &&
		data.palette.opens === 0 &&
		data.custom_crew_funnel.opened === 0 &&
		data.viewport_split.length === 0
	);
}

export function chatIsQuiet(data: AdminAnalyticsChat): boolean {
	const tm = data.thread_mix;
	const fa = data.feature_adoption;
	return (
		tm.dm_sessions === 0 &&
		tm.group_sessions === 0 &&
		tm.project_sessions === 0 &&
		data.crew_leaderboard.length === 0 &&
		fa.mentions === 0 &&
		fa.attachments === 0 &&
		fa.made_files_ready === 0 &&
		data.shares.created === 0
	);
}

export function sortCrewRows(
	rows: AdminAnalyticsCrewStat[],
	key: CrewSortKey,
	dir: SortDirection,
): AdminAnalyticsCrewStat[] {
	const mult = dir === 'asc' ? 1 : -1;
	return [...rows].sort((a, b) => {
		if (key === 'name') {
			return a.name.localeCompare(b.name) * mult;
		}
		const av = a[key] ?? -1;
		const bv = b[key] ?? -1;
		if (av === bv) return b.turns - a.turns;
		return (av - bv) * mult;
	});
}

const BUILTIN_CREW_MAP: Record<string, CrewId> = {
	chitchat: 'nomi',
	nomi: 'nomi',
	coding: 'koda',
	koda: 'koda',
	money: 'dana',
	dana: 'dana',
	design: 'sora',
	sora: 'sora',
	planning: 'rena',
	rena: 'rena',
	reminders: 'kala',
	kala: 'kala',
	files: 'maya',
	maya: 'maya',
	health: 'raga',
	raga: 'raga',
	workspace: 'tara',
	tara: 'tara',
};

export function crewMascotFor(agentType: string): CrewId | null {
	return BUILTIN_CREW_MAP[agentType.toLowerCase()] ?? null;
}
