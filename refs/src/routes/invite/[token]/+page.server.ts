import { fail, redirect } from '@sveltejs/kit';
import { invitedEmail, join } from '$server/accounts';
import { readForm } from '$server/form';
import { openSession } from '$server/session-cookie';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => ({ email: await invitedEmail(params.token) });

export const actions: Actions = {
	default: async ({ request, cookies, params }) => {
		const form = await readForm(request);
		const name = form.text('name');
		const answer = await join(params.token, { name, password: form.text('password') });
		if ('problem' in answer) return fail(400, { name, problem: answer.problem });
		await openSession(cookies, answer.person.id);
		redirect(303, '/');
	},
};
