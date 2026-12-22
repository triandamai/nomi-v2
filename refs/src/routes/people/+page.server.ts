import { error, fail } from '@sveltejs/kit';
import { invite, listPeople, setDisabled, type Person } from '$server/accounts';
import { readForm } from '$server/form';
import type { Actions, PageServerLoad } from './$types';

function adminOf(locals: App.Locals): Person {
	if (locals.person?.role !== 'admin') error(403, 'Only an admin can manage people.');
	return locals.person;
}

export const load: PageServerLoad = async ({ locals }) => {
	const admin = adminOf(locals);
	return { people: await listPeople(), ownId: admin.id };
};

export const actions: Actions = {
	invite: async ({ request, locals, url }) => {
		const admin = adminOf(locals);
		const email = (await readForm(request)).text('email');
		const answer = await invite(email, admin.id);
		if ('problem' in answer) return fail(400, { email, problem: answer.problem });
		return { invited: answer.email, link: `${url.origin}/invite/${answer.token}` };
	},
	access: async ({ request, locals }) => {
		const admin = adminOf(locals);
		const form = await readForm(request);
		await setDisabled(Number(form.text('id')), form.text('disabled') === 'true', admin.id);
	},
};
