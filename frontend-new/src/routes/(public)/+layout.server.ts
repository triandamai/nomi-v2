import { env } from '$env/dynamic/public';
import { appHref, domainsFrom, waitlistHome } from '$lib/domains';
import { getPlatformStatus } from '$lib/server/platform';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

const demoEnabled = (value: string | undefined) => {
	const normalized = (value ?? '').trim().toLowerCase();
	return normalized === '1' || normalized === 'true';
};

export const load: LayoutServerLoad = async ({ cookies, fetch, locals, url }) => {
	const domains = domainsFrom(env);
	const status = await getPlatformStatus(fetch);
	return {
		theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
		signedIn: Boolean(locals.accessToken),
		signIn: appHref('/sign-in', url, domains),
		play: demoEnabled(env.PUBLIC_SHOW_DEMO) ? appHref('/play', url, domains) : null,
		waitlistHome: waitlistHome(url.hostname, domains, status.beta),
		waitlistActive: status.beta === 'closed',
		turnstileSiteKey: (env.PUBLIC_TURNSTILE_SITE_KEY ?? '').trim(),
	};
};
