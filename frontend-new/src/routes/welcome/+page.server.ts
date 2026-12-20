import { redirect } from '@sveltejs/kit';
import { env } from '$env/dynamic/public';
import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import { getPlatformStatus } from '$lib/server/platform';
import { appHref, domainsFrom, landingHome, onLanding, waitlistHome } from '$lib/domains';
import { organizationAndApp, type PageSeo } from '$lib/seo/seo';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url, fetch }) => {
	if (locals.accessToken) redirect(307, '/');
	const domains = domainsFrom(env);
	if ((await getPlatformStatus(fetch, { fresh: !onLanding(url.hostname, domains) })).beta === 'closed') {
		redirect(307, waitlistHome(url.hostname, domains, 'closed'));
	}
	const description = m.landing_description();
	const seo: PageSeo = {
		title: m.landing_title(),
		description,
		robots: 'index',
		structured: organizationAndApp({ origin: url.origin, description, locale: getLocale() }),
	};
	return { home: landingHome(url.hostname, domains), signIn: appHref('/sign-in', url, domains), register: appHref('/register', url, domains), seo };
};

export const actions: Actions = {
	/**
	 * The hero's composer: what was typed opens a new chat with it in the field (unsent), by way of
	 * sign in for someone who isn't signed in yet (sign in comes back to `redirect_to`).
	 */
	start: async ({ request, locals, url }) => {
		const text = String((await request.formData()).get('text') ?? '')
			.trim()
			.slice(0, 2000);
		const chat = text ? `/chat/new?q=${encodeURIComponent(text)}` : '/chat/new';
		redirect(303, appHref(locals.accessToken ? chat : `/sign-in?redirect_to=${encodeURIComponent(chat)}`, url, domainsFrom(env)));
	},
};
