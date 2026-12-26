import { m } from '$lib/paraglide/messages';
import { audienceFrom, type Campaign } from '$lib/admin/waitlist';
import { act, field, getJson, mustLoad, refuse, send } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ campaigns: mustLoad(await getJson<Campaign[]>(event, '/api/admin/waitlist/campaigns')) });

const DRAFT_PROBLEMS: Record<string, () => string> = {
	subject_required: m.admin_waitlist_subject_required,
	body_required: m.admin_waitlist_body_required,
	link_is_a_page_or_https: m.admin_waitlist_link_invalid,
};

export const actions: Actions = {
	draft: async (event) => {
		const form = await event.request.formData();
		const draft = {
			subject: field(form, 'subject'),
			body: field(form, 'body'),
			action_label: field(form, 'action_label'),
			action_url: field(form, 'action_url'),
			sender: field(form, 'sender') === 'ceo' ? 'ceo' : 'nomi',
			audience: audienceFrom(form),
			opens_nomi: field(form, 'opens_nomi') === 'on',
		};
		if (!draft.subject) return refuse('draft', m.admin_waitlist_subject_required());
		if (!draft.body) return refuse('draft', m.admin_waitlist_body_required());
		const result = await send<Campaign & { reach: number }>(event, '/api/admin/waitlist/campaigns', 'POST', draft);
		if (result.ok) return { action: 'draft', ok: true as const, data: result.data };
		const said = result.problem.code ? DRAFT_PROBLEMS[result.problem.code] : undefined;
		return refuse('draft', said ? said() : m.admin_waitlist_action_failed());
	},
	test: async (event) => act(event, 'test', `/api/admin/waitlist/campaigns/${encodeURIComponent(field(await event.request.formData(), 'id'))}/test`, 'POST'),
	send: async (event) => act<{ queued: number }>(event, 'send', `/api/admin/waitlist/campaigns/${encodeURIComponent(field(await event.request.formData(), 'id'))}/send`, 'POST'),
};
