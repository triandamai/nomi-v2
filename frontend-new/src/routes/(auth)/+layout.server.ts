import { env } from '$env/dynamic/public';
import { domainsFrom, LANDING_ROUTE, landingUrl } from '$lib/domains';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ cookies, url }) => ({
	theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
	home: landingUrl(url, domainsFrom(env), LANDING_ROUTE),
});
