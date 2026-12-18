import { redirect } from '@sveltejs/kit';
import { googleErrorFrom } from '$lib/auth/problems';
import { inviteCodeFrom } from '$lib/auth/redirects';
import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import { offerGoogle, lastMethod } from '$lib/server/authFlow';
import { startWithCode } from '$lib/server/codeStart';
import { getPlatformStatus } from '$lib/server/platform';
import { safeRedirect } from '$lib/server/signIn';
import { softwareApplication } from '$lib/seo/seo';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ url, cookies, locals, fetch }) => {
	const target = safeRedirect(url.searchParams.get('redirect_to'));
	if (locals.accessToken) redirect(303, target);
	const [status, google] = await Promise.all([getPlatformStatus(fetch, { fresh: true }), offerGoogle(fetch)]);
	if (status.beta === 'closed') redirect(303, '/waitlist?from=register');
	return {
		layout: 'split' as const,
		seo: {
			title: m.seo_register_title(),
			description: m.seo_register_description(),
			robots: 'index' as const,
			structured: softwareApplication({ origin: url.origin, description: m.seo_register_description(), locale: getLocale() }),
		},
		google,
		googleError: googleErrorFrom(url.searchParams.get('google_error')),
		lastUsed: lastMethod(cookies),
		email: url.searchParams.get('email') ?? '',
		invite: inviteCodeFrom(target),
		redirectTo: target === '/' ? null : target,
	};
};

export const actions: Actions = {
	default: async (event) => {
		if ((await getPlatformStatus(event.fetch, { fresh: true })).beta === 'closed') redirect(303, '/waitlist?from=register');
		const data = await event.request.formData();
		return startWithCode(event, String(data.get('email') ?? '').trim(), 'register');
	},
};
