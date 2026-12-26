import type { AdminAnalyticsChat, AdminAnalyticsHome, AdminAnalyticsOverview, AdminJourneys } from '$lib/admin/api';
import { parseRange, parseSection, parseViewport } from '$lib/admin/analytics';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const range = parseRange(event.url.searchParams.get('range'));
	const viewport = parseViewport(event.url.searchParams.get('viewport'));
	const section = parseSection(event.url.searchParams.get('section'));
	const query = `?range=${range}&viewport=${viewport}`;

	const [overviewRes, homeRes, chatRes, journeysRes] = await Promise.all([
		getJson<AdminAnalyticsOverview>(event, `/api/admin/analytics/overview${query}`),
		getJson<AdminAnalyticsHome>(event, `/api/admin/analytics/home${query}`),
		getJson<AdminAnalyticsChat>(event, `/api/admin/analytics/chat${query}`),
		getJson<AdminJourneys>(event, `/api/admin/journeys?days=${parseInt(range, 10)}`),
	]);

	return {
		range,
		viewport,
		section,
		overview: mustLoad(overviewRes),
		home: mustLoad(homeRes),
		chat: mustLoad(chatRes),
		journeys: mustLoad(journeysRes),
	};
};
