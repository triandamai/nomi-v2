import { fail, redirect } from '@sveltejs/kit';
import { defaultPassword, isAllowedEmail, matchesDefault, normalizeEmail, verifyPassword } from '$lib/server/auth';
import { claimAccount, findAccount, log, userCount } from '$lib/server/repo';
import { clearFailures, emailDomain, recordFailure, safeNext, startSession, tooManyAttempts } from '$lib/server/session';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	if (locals.user) redirect(303, safeNext(url.searchParams.get('next')));
	const firstTime = !!defaultPassword();
	if (!firstTime && (await userCount()) === 0) redirect(303, '/setup');
	return { domain: emailDomain(), firstTime };
};

export const actions: Actions = {
	default: async ({ request, cookies, url, getClientAddress }) => {
		const f = await request.formData();
		const email = normalizeEmail(String(f.get('email') ?? ''));
		const password = String(f.get('password') ?? '');
		const ip = getClientAddress();
		if (!isAllowedEmail(email, emailDomain())) return fail(400, { email, error: `Use your @${emailDomain()} address.` });
		if (tooManyAttempts(email, ip)) return fail(429, { email, error: 'Too many tries. Wait 15 minutes, or ask an admin to reset your password.' });
		// An account with its own password signs in with it. A new address, or an account an admin
		// reset, signs in with the team's default password and then has to choose its own.
		const found = await findAccount(email);
		const ok = found?.disabled ? false : found && !found.mustReset ? await verifyPassword(password, found.hash) : matchesDefault(password);
		if (!ok) {
			recordFailure(email, ip);
			return fail(400, { email, error: found?.disabled ? 'This account is turned off. Ask an admin.' : 'That email and password don’t match.' });
		}
		let user = found?.user ?? (await claimAccount(email));
		if (!user) user = (await findAccount(email))!.user; // claimed by a parallel sign-in a moment ago
		if (!found) await log(user.memberId, `${user.name} joined the desk`);
		clearFailures(email);
		await startSession(cookies, user.id);
		const next = safeNext(url.searchParams.get('next'));
		redirect(303, user.mustReset ? `/set-password${next !== '/' ? `?next=${encodeURIComponent(next)}` : ''}` : next);
	},
};
