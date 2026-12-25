import { describe, expect, it } from 'vitest';
import {
	analyticsHref,
	chatIsQuiet,
	crewMascotFor,
	exportHref,
	formatPercent,
	homeIsQuiet,
	overviewIsQuiet,
	parseRange,
	parseSection,
	parseViewport,
	shortDay,
	sortCrewRows,
	waitTime,
} from './analytics';
import type { AdminAnalyticsChat, AdminAnalyticsHome, AdminAnalyticsOverview } from './api';

describe('admin analytics helpers', () => {
	it('parses range, viewport, and section query params safely', () => {
		expect(parseRange('7d')).toBe('7d');
		expect(parseRange('90d')).toBe('90d');
		expect(parseRange('bad')).toBe('30d');

		expect(parseViewport('desktop')).toBe('desktop');
		expect(parseViewport('mobile')).toBe('mobile');
		expect(parseViewport('weird')).toBe('all');

		expect(parseSection('home')).toBe('home');
		expect(parseSection('chat')).toBe('chat');
		expect(parseSection(null)).toBe('overview');
	});

	it('says a wait the short way', () => {
		expect(waitTime(4.2, 'en')).toBe('4 sec');
		expect(waitTime(780, 'en')).toBe('13 min');
		expect(waitTime(9000, 'en')).toBe('2.5 hr');
		expect(waitTime(780, 'id')).toBe('13 mnt');
		expect(waitTime(null, 'en')).toBe('—');
	});

	it('builds canonical analytics and CSV export links', () => {
		expect(analyticsHref({ range: '30d', viewport: 'all', section: 'overview' })).toBe('/admin/analytics?range=30d');
		expect(analyticsHref({ range: '7d', viewport: 'mobile', section: 'chat' })).toBe(
			'/admin/analytics?range=7d&viewport=mobile&section=chat',
		);
		expect(exportHref({ range: '90d', viewport: 'desktop', section: 'home' })).toBe(
			'/admin/analytics/export?section=home&range=90d&viewport=desktop',
		);
	});

	it('formats percentages, dates, and crew mascots cleanly', () => {
		expect(formatPercent(62.5, 'en')).toBe('62.5%');
		expect(formatPercent(null, 'en')).toBe('—');
		expect(shortDay('2026-12-17', 'en')).toBe('17 Dec');
		expect(crewMascotFor('coding')).toBe('koda');
		expect(crewMascotFor('money')).toBe('dana');
		expect(crewMascotFor('dyn_barista')).toBeNull();
	});

	it('sorts crew leaderboard rows deterministically', () => {
		const rows = [
			{ agent_type: 'money', name: 'Dana', is_custom: false, turns: 12, unique_users: 4, group_turns: 3, positive_pct: 90, stop_pct: 2, error_pct: 1 },
			{ agent_type: 'coding', name: 'Koda', is_custom: false, turns: 30, unique_users: 9, group_turns: 8, positive_pct: 80, stop_pct: 5, error_pct: 0 },
		];
		expect(sortCrewRows(rows, 'turns', 'desc').map((r) => r.name)).toEqual(['Koda', 'Dana']);
		expect(sortCrewRows(rows, 'positive_pct', 'desc').map((r) => r.name)).toEqual(['Dana', 'Koda']);
		expect(sortCrewRows(rows, 'name', 'asc').map((r) => r.name)).toEqual(['Dana', 'Koda']);
	});

	it('detects quiet states across overview, home, and chat payloads', () => {
		const emptyOverview: AdminAnalyticsOverview = {
			range: '7d',
			viewport: 'all',
			kpis: { dau: 0, wau: 0, mau: 0, stickiness_pct: 0, home_to_prompt_pct: 0, reply_completion_pct: 0, positive_feedback_pct: null, total_prompts: 0, total_replies: 0, shares_created: 0, shared_views: 0 },
			daily: [],
			funnel: [{ step: 'home_visit', users: 0, pct: 0 }],
		};
		const emptyHome: AdminAnalyticsHome = {
			range: '7d',
			viewport: 'all',
			entry_points: [],
			composer_modes: [],
			top_starters: [],
			community_actions: [],
			palette: { opens: 0, selections: 0, zero_result_pct: 0 },
			custom_crew_funnel: { opened: 0, step1_done: 0, created: 0, abandoned_pct: 0 },
			viewport_split: [],
		};
		const emptyChat: AdminAnalyticsChat = {
			range: '7d',
			viewport: 'all',
			thread_mix: { dm_sessions: 0, group_sessions: 0, project_sessions: 0, avg_turns_per_session: 0 },
			crew_leaderboard: [],
			feature_adoption: { mentions: 0, voice_sends: 0, attachments: 0, vision_switches: 0, made_files_ready: 0, made_files_downloaded: 0, plans_started: 0, approvals_approved: 0, approvals_denied: 0, regenerates: 0, model_switches: 0 },
			feedback_reasons: [],
			attachment_issues: [],
			shares: { created: 0, masked_pct: 0, files_open_pct: 0, total_views: 0, open_reports: 0 },
		};
		expect(overviewIsQuiet(emptyOverview)).toBe(true);
		expect(homeIsQuiet(emptyHome)).toBe(true);
		expect(chatIsQuiet(emptyChat)).toBe(true);
	});
});
