import { env } from '$env/dynamic/public';
import { appHref, domainsFrom, landingHome } from '$lib/domains';
import type { LayoutServerLoad } from './$types';

/**
 * The legal pages are public and wear the landing page's nav and footer: home is the landing page,
 * and on the landing's own domain sign in and sign up go to the app's (as /welcome links them).
 */
export const load: LayoutServerLoad = ({ url }) => {
	const domains = domainsFrom(env);
	return { home: landingHome(url.hostname, domains), signIn: appHref('/sign-in', url, domains), register: appHref('/register', url, domains) };
};
