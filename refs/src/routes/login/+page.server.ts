import { fail, redirect } from '@sveltejs/kit';
import { needsSetup, signIn } from '$server/accounts';
import { readForm } from '$server/form';
import { PORTAL_PROBLEMS, portalSettings } from '$server/portal-sign-in';
import { openSession } from '$server/session-cookie';
import { attempts, safeNext } from '$server/sign-in-guard';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	if (locals.person) redirect(303, safeNext(url.searchParams.get('next')));
	if (await needsSetup()) redirect(303, '/setup');
	if (!portalSettings(process.env) || url.searchParams.has('password')) return { portal: null };
	const next = new URLSearchParams({ next: safeNext(url.searchParams.get('next')) });
	const refused = url.searchParams.get('portal');
	return {
		portal: {
			address: `/login/portal?${next}`,
			passwordAddress: `/login?password&${next}`,
			problem: Object.entries(PORTAL_PROBLEMS).find(([key]) => key === refused)?.[1],
		},
	};
};

export const actions: Actions = {
	default: async ({ request, cookies, url, getClientAddress }) => {
		const form = await readForm(request);
		const email = form.text('email').trim().toLowerCase();
		const keys = [`email:${email}`, `address:${getClientAddress()}`];
		if (attempts.isBlocked(...keys)) return fail(429, { email, problem: 'Too many tries. Wait 15 minutes and try again.' });
		const answer = await signIn(email, form.text('password'));
		if ('problem' in answer) {
			attempts.failed(...keys);
			return fail(400, { email, problem: answer.problem });
		}
		attempts.succeeded(...keys);
		await openSession(cookies, answer.person.id);
		redirect(303, safeNext(url.searchParams.get('next')));
	},
};
