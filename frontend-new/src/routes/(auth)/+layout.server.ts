import { env } from '$env/dynamic/public';
import { domainsFrom, LANDING_ROUTE, landingUrl, waitlistHome } from '$lib/domains';
import { getPlatformStatus } from '$lib/server/platform';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ cookies, fetch, url }) => {
	const domains = domainsFrom(env);
	const status = fetch ? await getPlatformStatus(fetch) : { beta: 'open' as const };
	const waitlistActive = status.beta === 'closed';
	return {
		theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
		home: waitlistActive ? waitlistHome(url.hostname, domains, status.beta) : landingUrl(url, domains, LANDING_ROUTE),
	};
};
