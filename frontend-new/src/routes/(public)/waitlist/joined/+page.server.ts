import { redirect } from '@sveltejs/kit';
import { env } from '$env/dynamic/public';
import { domainsFrom, waitlistHome } from '$lib/domains';
import { getPlatformStatus } from '$lib/server/platform';
import { JOINED_COOKIE, readJoined } from '$lib/waitlist/join';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ cookies, fetch, url }) => {
	const status = await getPlatformStatus(fetch);
	const home = waitlistHome(url.hostname, domainsFrom(env), status.beta);
	const joined = readJoined(cookies.get(JOINED_COOKIE));
	if (!joined) redirect(307, home);
	return { ...joined, status, origin: url.origin, now: Date.now() };
};
