import { fail, redirect } from '@sveltejs/kit';
import { isAllowedEmail, normalizeEmail, verifyPassword } from '$lib/server/auth';
import { findUserForLogin, userCount } from '$lib/server/repo';
import { clearFailures, emailDomain, recordFailure, safeNext, startSession, tooManyAttempts } from '$lib/server/session';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	if (locals.user) redirect(303, safeNext(url.searchParams.get('next')));
	if ((await userCount()) === 0) redirect(303, '/setup');
	return { domain: emailDomain() };
};

export const actions: Actions = {
	default: async ({ request, cookies, url, getClientAddress }) => {
		const f = await request.formData();
		const email = normalizeEmail(String(f.get('email') ?? ''));
		const password = String(f.get('password') ?? '');
		const ip = getClientAddress();
		if (!isAllowedEmail(email, emailDomain())) return fail(400, { email, error: `Use your @${emailDomain()} address.` });
		if (tooManyAttempts(email, ip)) return fail(429, { email, error: 'Too many tries. Wait 15 minutes, or ask an admin to reset your password.' });
		const found = await findUserForLogin(email);
		if (!found || !(await verifyPassword(password, found.hash))) {
			recordFailure(email, ip);
			return fail(400, { email, error: 'That email and password don’t match.' });
		}
		clearFailures(email);
		await startSession(cookies, found.user.id);
		redirect(303, safeNext(url.searchParams.get('next')));
	},
};
