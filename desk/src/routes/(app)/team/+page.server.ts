import { error, fail } from '@sveltejs/kit';
import { defaultPassword, isAllowedEmail, normalizeEmail } from '$lib/server/auth';
import { addMember, createInvite, listAccounts, listInvites, log, resetToDefault, revokeInvite, setAccountDisabled, updateMember } from '$lib/server/repo';
import { emailDomain } from '$lib/server/session';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals }) => {
	const admin = locals.user?.role === 'admin';
	const canManageWiki = admin || Boolean(locals.user?.isFounder);
	return {
		admin,
		canManageWiki,
		domain: emailDomain(),
		canReset: admin && !!defaultPassword(),
		accounts: admin ? await listAccounts() : [],
		invites: admin ? await listInvites() : [],
	};
};

const adminOnly = (locals: App.Locals) => {
	if (locals.user?.role !== 'admin') error(403, { message: 'Only admins can manage the team.' });
};
const wikiManagerOnly = (locals: App.Locals) => {
	if (locals.user?.role !== 'admin' && !locals.user?.isFounder) error(403, { message: 'Only founders or admins can manage Wiki edit access.' });
};

export const actions: Actions = {
	invite: async ({ request, locals, url }) => {
		adminOnly(locals);
		const f = await request.formData();
		const email = normalizeEmail(String(f.get('email') ?? ''));
		const memberId = Number(f.get('memberId')) || null;
		const role = f.get('role') === 'admin' ? 'admin' : 'member';
		if (!isAllowedEmail(email, emailDomain())) return fail(400, { inviteError: `Use an @${emailDomain()} address.`, email });
		const token = await createInvite(email, memberId, role, locals.user!.id);
		const origin = process.env.ORIGIN || url.origin;
		return { inviteLink: `${origin}/invite/${token}`, invitedEmail: email };
	},
	revoke: async ({ request, locals }) => {
		adminOnly(locals);
		await revokeInvite(String((await request.formData()).get('id') ?? ''));
		return { revoked: true };
	},
	disable: async ({ request, locals }) => {
		adminOnly(locals);
		const f = await request.formData();
		const id = Number(f.get('id'));
		if (id === locals.user!.id) return fail(400, { accountError: 'You can’t turn off your own account.' });
		await setAccountDisabled(id, f.get('disabled') === 'true');
		return { ok: true };
	},
	reset: async ({ request, locals }) => {
		adminOnly(locals);
		if (!defaultPassword()) return fail(400, { accountError: 'Set DESK_DEFAULT_PASSWORD on the server to reset passwords.' });
		const id = Number((await request.formData()).get('id'));
		if (id === locals.user!.id) return fail(400, { accountError: 'Change your own password by signing out and asking another admin.' });
		await resetToDefault(id);
		return { ok: true };
	},
	member: async ({ request, locals }) => {
		adminOnly(locals);
		const f = await request.formData();
		const name = String(f.get('name') ?? '').trim().slice(0, 40);
		if (!name) return fail(400, { memberError: 'Enter a name.' });
		try {
			await addMember(name, f.get('founder') === 'on');
		} catch {
			return fail(400, { memberError: `${name} is already on the team.` });
		}
		await log(locals.user!.memberId, `${locals.user!.name} added ${name} to the team`, '/team');
		return { ok: true };
	},
	toggle: async ({ request, locals }) => {
		const f = await request.formData();
		const id = Number(f.get('id'));
		if (f.has('founder') || f.has('active')) {
			adminOnly(locals);
			if (f.has('founder')) await updateMember(id, { isFounder: f.get('founder') === 'true' });
			if (f.has('active')) await updateMember(id, { active: f.get('active') === 'true' });
		}
		if (f.has('wiki')) {
			wikiManagerOnly(locals);
			await updateMember(id, { canEditWiki: f.get('wiki') === 'true' });
		}
		return { ok: true };
	},
};
