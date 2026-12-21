import { fail, redirect, type RequestEvent } from '@sveltejs/kit';
import { displayEmail } from '$lib/auth/format';
import type { Alert, Fields } from '$lib/auth/problems';
import { inviteCodeFrom } from '$lib/auth/redirects';
import { getLocale } from '$lib/paraglide/runtime';
import { readApiError } from '$lib/server/apiError';
import { alertFor, callAuth, emailProblem } from '$lib/server/authFlow';
import { safeRedirect, setPendingSignIn, type Verification } from '$lib/server/signIn';

export type StartFrom = 'sign-in' | 'register';
export type Method = 'code' | 'password';
export type StartFailure = { email: string; method: Method; fields: Fields; alert: Alert | null };

export const startFailure = (status: number, email: string, method: Method, fields: Fields, alert: Alert | null = null) =>
	fail(status, { email, method, fields, alert } satisfies StartFailure);

export function toCode(event: RequestEvent, verification: Verification, from: StartFrom): never {
	setPendingSignIn(event.cookies, {
		challengeId: verification.challenge_id,
		email: displayEmail(verification.email),
		isNew: verification.purpose === 'register',
		redirectTo: safeRedirect(event.url.searchParams.get('redirect_to')),
		from,
	});
	redirect(303, '/verify');
}

export async function startWithCode(event: RequestEvent, email: string, from: StartFrom) {
	const emailWrong = emailProblem(email);
	if (emailWrong) return startFailure(400, email, 'code', { email: emailWrong });

	const invite = inviteCodeFrom(safeRedirect(event.url.searchParams.get('redirect_to')));
	const ask = (invite_code?: string) => callAuth(event.fetch, '/api/auth/start', { email, language: getLocale(), ...(invite_code && { invite_code }) });
	let response = await ask(invite ?? undefined);
	if (!response) return startFailure(503, email, 'code', {}, { kind: 'unreachable' });
	if (response.status === 400) {
		const error = await readApiError(response.clone());
		if (error.code === 'invalid_email') return startFailure(400, email, 'code', { email: 'email_invalid' });
		if (error.code === 'disposable_email') return startFailure(400, email, 'code', { email: 'email_disposable' });
		if (error.code === 'invalid_invite' && invite) {
			response = await ask();
			if (!response) return startFailure(503, email, 'code', {}, { kind: 'unreachable' });
		}
	}
	if (response.status === 403) {
		const error = await readApiError(response.clone());
		if (error.code === 'beta_closed') redirect(303, `/waitlist?from=${from}&email=${encodeURIComponent(email)}`);
		if (error.code === 'auth_restricted' || error.code === 'registration_disabled' || error.code === 'login_disabled') {
			return startFailure(403, email, 'code', {}, { kind: error.code });
		}
	}
	if (!response.ok) {
		const alert = await alertFor(response, 'sign_in_failed');
		return startFailure(response.status, email, 'code', {}, alert.kind === 'email_failed' ? { ...alert, kind: 'code_email_failed' } : alert);
	}
	toCode(event, ((await response.json()) as { verification: Verification }).verification, from);
}
