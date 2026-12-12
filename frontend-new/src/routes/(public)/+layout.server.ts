import { env } from '$env/dynamic/public';
import { appHref, domainsFrom } from '$lib/domains';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ cookies, locals, url }) => ({
	theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
	signedIn: Boolean(locals.accessToken),
	signIn: appHref('/sign-in', url, domainsFrom(env)),
});
