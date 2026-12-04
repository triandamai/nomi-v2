import { fail, redirect } from '@sveltejs/kit';
import { hashPassword, passwordProblem } from '$lib/server/auth';
import { createUser, findInvite, findUserForLogin, log, useInvite } from '$lib/server/repo';
import { startSession } from '$lib/server/session';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
	const invite = await findInvite(params.token);
	return { invite: invite ? { email: invite.email, name: invite.memberName } : null };
};

export const actions: Actions = {
	default: async ({ params, request, cookies }) => {
		const invite = await findInvite(params.token);
		if (!invite) return fail(400, { error: 'This invite link has expired or was already used. Ask an admin for a new one.' });
		const f = await request.formData();
		const password = String(f.get('password') ?? '');
		const name = String(f.get('name') ?? '').trim().slice(0, 60) || invite.memberName || invite.email.split('@')[0];
		const problem = passwordProblem(password);
		if (problem) return fail(400, { error: problem });
		if (password !== String(f.get('confirm') ?? '')) return fail(400, { error: 'The two passwords don’t match.' });
		if (await findUserForLogin(invite.email)) return fail(400, { error: 'This address already has an account. Sign in instead.' });
		if (!(await useInvite(params.token))) return fail(400, { error: 'This invite link was just used. Ask an admin for a new one.' });
		const user = await createUser(invite.email, name, await hashPassword(password), invite.role, invite.memberId);
		await log(invite.memberId, `${name} joined the desk`);
		await startSession(cookies, user.id);
		redirect(303, '/');
	},
};
