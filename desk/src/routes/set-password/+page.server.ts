import { fail, redirect } from '@sveltejs/kit';
import { hashPassword, passwordProblem } from '$lib/server/auth';
import { setPassword } from '$lib/server/repo';
import { safeNext, startSession } from '$lib/server/session';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	if (!locals.user?.mustReset) redirect(303, safeNext(url.searchParams.get('next')));
	return { email: locals.user.email };
};

export const actions: Actions = {
	default: async ({ request, locals, cookies, url }) => {
		const user = locals.user;
		if (!user?.mustReset) redirect(303, '/');
		const f = await request.formData();
		const password = String(f.get('password') ?? '');
		const problem = passwordProblem(password);
		if (problem) return fail(400, { error: problem });
		if (password !== String(f.get('confirm') ?? '')) return fail(400, { error: 'The two passwords don’t match.' });
		await setPassword(user.id, await hashPassword(password)); // also ends every session
		await startSession(cookies, user.id);
		redirect(303, safeNext(url.searchParams.get('next')));
	},
};
