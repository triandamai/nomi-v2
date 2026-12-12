import { m } from '$lib/paraglide/messages';
import { getPlatformStatus } from '$lib/server/platform';
import { launchCalendar } from '$lib/waitlist/calendar';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch, url }) => {
	const status = await getPlatformStatus(fetch);
	const body = launchCalendar({ date: status.launchDate, title: m.waitlist_calendar_title(), details: m.waitlist_calendar_details(), url: `${url.origin}/waitlist` }, new Date());
	return new Response(body, {
		headers: {
			'Content-Type': 'text/calendar; charset=utf-8',
			'Content-Disposition': 'attachment; filename="nomi-launch.ics"',
			'Cache-Control': 'no-store',
		},
	});
};
