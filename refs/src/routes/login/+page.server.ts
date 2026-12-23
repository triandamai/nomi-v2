import { fail, redirect } from '@sveltejs/kit';
import { needsSetup, signIn, signInWithPortal } from '$server/accounts';
import { readForm } from '$server/form';
import { portalSettings, usesPortal } from '$server/portal';
import { openSession } from '$server/session-cookie';
import { attempts, safeNext } from '$server/sign-in-guard';
import type { Actions, PageServerLoad } from './$types';

const PORTAL_SESSION_DAYS = 7;

export const load: PageServerLoad = async ({ locals, url }) => {
	if (locals.person) redirect(303, safeNext(url.searchParams.get('next')));
	if (await needsSetup()) redirect(303, '/setup');
	return { usesPortal: usesPortal() };
};

export const actions: Actions = {
	default: async ({ request, cookies, url, getClientAddress }) => {
		const form = await readForm(request);
		const email = form.text('email').trim().toLowerCase();
		const keys = [`email:${email}`, `address:${getClientAddress()}`];
		if (attempts.isBlocked(...keys)) return fail(429, { email, problem: 'Too many tries. Wait 15 minutes and try again.' });
		const portal = portalSettings(process.env);
		attempts.failed(...keys);
		const answer = portal ? await signInWithPortal(portal, email, form.text('password')) : await signIn(email, form.text('password'));
		if ('problem' in answer) {
			if (!answer.isWrongPassword) attempts.undo(...keys);
			return fail(400, { email, problem: answer.problem });
		}
		attempts.succeeded(...keys);
		await openSession(cookies, answer.person.id, portal ? PORTAL_SESSION_DAYS : undefined);
		redirect(303, safeNext(url.searchParams.get('next')));
	},
};
