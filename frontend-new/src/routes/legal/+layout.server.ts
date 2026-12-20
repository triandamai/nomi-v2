import { env } from '$env/dynamic/public';
import { appHref, domainsFrom, landingHome, waitlistHome } from '$lib/domains';
import { getPlatformStatus } from '$lib/server/platform';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

/**
 * The legal pages are public and wear the public site's nav and footer: home is the landing page,
 * and on the landing's own domain sign in and sign up go to the app's (as /welcome links them).
 */
export const load: LayoutServerLoad = async ({ url, fetch, cookies, locals }) => {
	const domains = domainsFrom(env);
	const status = await getPlatformStatus(fetch);
	return {
		home: landingHome(url.hostname, domains),
		signIn: appHref('/sign-in', url, domains),
		register: appHref('/register', url, domains),
		waitlist: waitlistHome(url.hostname, domains, status.beta),
		waitlistActive: status.beta === 'closed',
		theme: cookies?.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
		signedIn: Boolean(locals?.accessToken),
	};
};
