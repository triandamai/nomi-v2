import { env } from '$env/dynamic/public';
import { appHref, domainsFrom, waitlistHome } from '$lib/domains';
import { getPlatformStatus } from '$lib/server/platform';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ cookies, fetch, locals, url }) => {
	const domains = domainsFrom(env);
	const status = await getPlatformStatus(fetch);
	return {
		theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
		signedIn: Boolean(locals.accessToken),
		signIn: appHref('/sign-in', url, domains),
		waitlistHome: waitlistHome(url.hostname, domains, status.beta),
	};
};
