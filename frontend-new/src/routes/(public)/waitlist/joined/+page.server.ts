import { redirect } from '@sveltejs/kit';
import { getPlatformStatus } from '$lib/server/platform';
import { JOINED_COOKIE, readJoined } from '$lib/waitlist/join';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ cookies, fetch, url }) => {
	const joined = readJoined(cookies.get(JOINED_COOKIE));
	if (!joined) redirect(307, '/waitlist');
	return { ...joined, status: await getPlatformStatus(fetch), origin: url.origin, now: Date.now() };
};
