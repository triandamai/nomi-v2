import { fail, redirect } from '@sveltejs/kit';
import { needsSetup, setUp } from '$server/accounts';
import { readForm } from '$server/form';
import { openSession } from '$server/session-cookie';
import { attempts } from '$server/sign-in-guard';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async () => {
	if (!(await needsSetup())) redirect(303, '/login');
};

export const actions: Actions = {
	default: async ({ request, cookies, getClientAddress }) => {
		const form = await readForm(request);
		const key = `setup:${getClientAddress()}`;
		const [email, name] = [form.text('email'), form.text('name')];
		if (attempts.isBlocked(key)) return fail(429, { email, name, problem: 'Too many tries. Wait 15 minutes and try again.' });
		const answer = await setUp({ email, name, password: form.text('password'), token: form.text('token') });
		if ('problem' in answer) {
			attempts.failed(key);
			return fail(400, { email, name, problem: answer.problem });
		}
		await openSession(cookies, answer.person.id);
		redirect(303, '/');
	},
};
