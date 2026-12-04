import { error, fail, redirect } from '@sveltejs/kit';
import { timingSafeEqual } from 'node:crypto';
import { hashPassword, isAllowedEmail, normalizeEmail, passwordProblem } from '$lib/server/auth';
import { createUser, loadWorkspace, log, userCount } from '$lib/server/repo';
import { emailDomain, startSession } from '$lib/server/session';
import type { Actions, PageServerLoad } from './$types';

function tokenMatches(given: string) {
	const want = process.env.DESK_SETUP_TOKEN ?? '';
	if (want.length < 12) return false;
	const a = Buffer.from(given), b = Buffer.from(want);
	return a.length === b.length && timingSafeEqual(a, b);
}

export const load: PageServerLoad = async () => {
	if ((await userCount()) > 0) redirect(303, '/login');
	if ((process.env.DESK_SETUP_TOKEN ?? '').length < 12) error(503, { message: 'Set DESK_SETUP_TOKEN (12+ characters) on the server to create the first account.' });
	const ws = await loadWorkspace();
	return { domain: emailDomain(), members: ws.members.map((m) => ({ id: m.id, name: m.name })) };
};

export const actions: Actions = {
	default: async ({ request, cookies }) => {
		if ((await userCount()) > 0) redirect(303, '/login');
		const f = await request.formData();
		const email = normalizeEmail(String(f.get('email') ?? ''));
		const memberId = Number(f.get('memberId')) || null;
		const password = String(f.get('password') ?? '');
		const values = { email, memberId };
		if (!tokenMatches(String(f.get('token') ?? ''))) return fail(400, { ...values, error: 'The setup token is wrong.' });
		if (!isAllowedEmail(email, emailDomain())) return fail(400, { ...values, error: `Use an @${emailDomain()} address.` });
		const problem = passwordProblem(password);
		if (problem) return fail(400, { ...values, error: problem });
		const ws = await loadWorkspace();
		const m = ws.members.find((x) => x.id === memberId);
		if (!m) return fail(400, { ...values, error: 'Pick who you are on the team.' });
		const user = await createUser(email, m.name, await hashPassword(password), 'admin', m.id);
		await log(m.id, `${m.name} set up Nomi Desk`);
		await startSession(cookies, user.id);
		redirect(303, '/team');
	},
};
