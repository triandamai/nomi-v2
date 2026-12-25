import { fail } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import * as inbox from '$lib/server/inbox';
import type { Outcome } from '$lib/server/chat';
import type { Actions, PageServerLoad, RequestEvent } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:shell', 'app:inbox');
	const data = await inbox.loadInbox(event, Number(event.url.searchParams.get('shown')) || 1);
	return { v4: true, now: new Date().toISOString(), inbox: data };
};

const NO_LONGER_OPEN = [404, 409, 410];

const idsIn = (value: string) => value.split(',').filter(Boolean);
const field = (form: FormData, name: string) => String(form.get(name) ?? '').trim();
const refused = (outcome: Extract<Outcome<unknown>, { ok: false }>) => fail(outcome.status, { message: outcome.message });

async function answered(event: RequestEvent, answer: string, notices: string, sent: Promise<Outcome<unknown>>) {
	const outcome = await sent;
	if (!outcome.ok) return fail(outcome.status, { message: NO_LONGER_OPEN.includes(outcome.status) ? m.inbox_request_gone() : m.inbox_action_failed() });
	await Promise.all(idsIn(notices).map((id) => inbox.markRead(event, id)));
	return { answered: answer };
}

const unknownAnswer = () => fail(400, { message: m.inbox_action_failed() });

export const actions: Actions = {
	approval: async (event) => {
		const form = await event.request.formData();
		const [answer, session, message] = [field(form, 'do'), field(form, 'session'), field(form, 'id')];
		if (answer === 'undo') return answered(event, answer, '', inbox.undoDeny(event, session, message));
		if (answer !== 'approve' && answer !== 'deny') return unknownAnswer();
		return answered(event, answer, '', inbox.decideApproval(event, session, message, answer));
	},
	invite: async (event) => {
		const form = await event.request.formData();
		const answer = field(form, 'do');
		if (answer !== 'accept' && answer !== 'decline') return unknownAnswer();
		return answered(event, answer, field(form, 'notices'), inbox.answerInvite(event, field(form, 'id'), answer));
	},
	move: async (event) => {
		const form = await event.request.formData();
		const answer = field(form, 'do');
		if (answer !== 'approve' && answer !== 'decline') return unknownAnswer();
		return answered(event, answer, field(form, 'notices'), inbox.answerMove(event, field(form, 'id'), answer));
	},
	publish: async (event) => {
		const form = await event.request.formData();
		const answer = field(form, 'do');
		if (answer !== 'approve' && answer !== 'decline') return unknownAnswer();
		return answered(event, answer, field(form, 'notices'), inbox.answerPublish(event, field(form, 'project'), field(form, 'id'), answer));
	},
	read: async (event) => {
		const id = field(await event.request.formData(), 'id');
		const done = await Promise.all(idsIn(id).map((one) => inbox.markRead(event, one)));
		const failed = done.find((one) => !one.ok);
		return failed && !failed.ok ? refused(failed) : { read: id };
	},
	readAll: async (event) => {
		const done = await inbox.markAllRead(event);
		return done.ok ? { readAll: true } : refused(done);
	},
	preferences: async (event) => {
		const form = await event.request.formData();
		const done = await inbox.savePreferences(event, { email_account: field(form, 'email_account') === 'true', email_promos: field(form, 'email_promos') === 'true' });
		return done.ok ? { preferences: done.data } : refused(done);
	},
};
