import { redirect, type RequestEvent } from '@sveltejs/kit';
import { googleErrorFrom, type Fields } from '$lib/auth/problems';
import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import { readApiError } from '$lib/server/apiError';
import { alertFor, callAuth, emailProblem, offerGoogle, lastMethod, rememberMethod } from '$lib/server/authFlow';
import { startFailure, startWithCode, toCode, type Method } from '$lib/server/codeStart';
import { getAccess, getPlatformStatus } from '$lib/server/platform';
import { completeSignIn, safeRedirect, type TokenPair, type Verification } from '$lib/server/signIn';
import { softwareApplication } from '$lib/seo/seo';
import type { Actions, PageServerLoad } from './$types';

function goingTo(url: URL): string | null {
	const target = safeRedirect(url.searchParams.get('redirect_to'));
	return target === '/' ? null : target;
}

export const load: PageServerLoad = async ({ url, cookies, locals, fetch }) => {
	if (locals.accessToken) redirect(303, safeRedirect(url.searchParams.get('redirect_to')));
	const passwordChanged = url.searchParams.get('reset') === '1';
	const [google, status] = await Promise.all([offerGoogle(fetch), getPlatformStatus(fetch, { fresh: true })]);
	const waitlistActive = status.beta === 'closed';
	return {
		layout: 'split' as const,
		seo: {
			title: m.seo_signin_title(),
			description: m.seo_signin_description(),
			robots: (waitlistActive ? 'noindex' : 'index') as 'index' | 'noindex',
			structured: waitlistActive ? undefined : softwareApplication({ origin: url.origin, description: m.seo_register_description(), locale: getLocale() }),
		},
		method: (url.searchParams.get('with') === 'password' || passwordChanged ? 'password' : 'code') as Method,
		google,
		waitlistActive,
		googleError: googleErrorFrom(url.searchParams.get('google_error')),
		lastUsed: lastMethod(cookies),
		passwordChanged,
		accountClosed: url.searchParams.get('closed') === '1',
		email: url.searchParams.get('email') ?? '',
		redirectTo: goingTo(url),
	};
};

async function withPassword(event: RequestEvent, email: string, password: string) {
	const fields: Fields = {};
	const emailWrong = emailProblem(email);
	if (emailWrong) fields.email = emailWrong;
	if (!password) fields.password = 'password_required';
	if (Object.keys(fields).length) return startFailure(400, email, 'password', fields);

	const response = await callAuth(event.fetch, '/api/auth/login', { email, password });
	if (!response) return startFailure(503, email, 'password', {}, { kind: 'unreachable' });
	if (response.status === 401) return startFailure(401, email, 'password', { password: 'wrong_credentials' });
	if (response.status === 403) {
		const error = await readApiError(response.clone());
		if (error.code === 'beta_closed') redirect(303, `/waitlist?from=sign-in&email=${encodeURIComponent(email)}`);
		if (error.code === 'login_disabled' || error.code === 'auth_restricted') {
			return startFailure(403, email, 'password', {}, { kind: error.code });
		}
	}
	if (!response.ok) return startFailure(response.status, email, 'password', {}, await alertFor(response, 'sign_in_failed'));

	const body = (await response.json()) as TokenPair | { verification: Verification };
	if ('verification' in body) toCode(event, body.verification, 'sign-in');
	await completeSignIn(event, body, false);
	rememberMethod(event.cookies, 'email');
	const access = await getAccess(event);
	if (access?.blocked) redirect(303, '/beta-closed');
	redirect(303, safeRedirect(event.url.searchParams.get('redirect_to')));
}

export const actions: Actions = {
	default: async (event) => {
		const data = await event.request.formData();
		const email = String(data.get('email') ?? '').trim();
		return data.get('method') === 'password' ? withPassword(event, email, String(data.get('password') ?? '')) : startWithCode(event, email, 'sign-in');
	},
};
