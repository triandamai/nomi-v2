import { error, fail } from '@sveltejs/kit';
import { invite, listPeople, setDisabled, type Person } from '$server/accounts';
import { listKeys, makeKey, turnOffKey } from '$server/agent-keys';
import { readForm } from '$server/form';
import { usesPortal } from '$server/portal';
import type { Actions, PageServerLoad } from './$types';

function signedIn(locals: App.Locals): Person {
	if (!locals.person) error(401, 'Sign in first.');
	return locals.person;
}

function adminOf(locals: App.Locals): Person {
	const person = signedIn(locals);
	if (person.role !== 'admin') error(403, 'Only an admin can manage people.');
	return person;
}

export const load: PageServerLoad = async ({ locals, url }) => {
	const person = signedIn(locals);
	return {
		people: person.role === 'admin' ? await listPeople() : null,
		canInvite: !usesPortal(),
		ownId: person.id,
		keys: await listKeys(person),
		mcpAddress: `${url.origin}/api/mcp`,
	};
};

export const actions: Actions = {
	invite: async ({ request, locals, url }) => {
		const admin = adminOf(locals);
		const email = (await readForm(request)).text('email');
		const answer = await invite(email, admin.id);
		if ('problem' in answer) return fail(400, { email, inviteProblem: answer.problem });
		return { invited: answer.email, link: `${url.origin}/invite/${answer.token}` };
	},
	access: async ({ request, locals }) => {
		const admin = adminOf(locals);
		const form = await readForm(request);
		await setDisabled(Number(form.text('id')), form.text('disabled') === 'true', admin.id);
	},
	connect: async ({ request, locals }) => {
		const person = signedIn(locals);
		const form = await readForm(request);
		const agent = form.text('agent');
		const canFill = form.text('can-fill') === 'yes';
		const answer = await makeKey(agent, person, form.text('can-add') === 'yes', canFill);
		return 'problem' in answer ? fail(400, { agent, agentProblem: answer.problem }) : { key: answer.key, canFill };
	},
	disconnect: async ({ request, locals }) => {
		const person = signedIn(locals);
		const id = (await readForm(request)).text('id');
		if (!/^\d{1,9}$/.test(id)) error(400, 'There is no such key.');
		await turnOffKey(Number(id), person);
	},
};
