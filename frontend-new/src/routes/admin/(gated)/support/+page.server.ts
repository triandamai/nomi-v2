import { m } from '$lib/paraglide/messages';
import type { HelpThread } from '$lib/settings/help';
import type { AppReport, Article, Draft, SupportKey } from '$lib/admin/api';
import { articleFromForm } from '$lib/admin/support';
import { act, field, getJson, mustLoad, refuse } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const query = (event.url.searchParams.get('q') ?? '').trim();
	const [messages, reports, drafts, keys, articles] = await Promise.all([
		getJson<HelpThread[]>(event, '/api/admin/support/messages?status=open'),
		getJson<{ reports: AppReport[] }>(event, '/api/admin/preview-share-reports'),
		getJson<Draft[]>(event, '/api/admin/support/drafts?status=open'),
		getJson<SupportKey[]>(event, '/api/admin/support/keys'),
		getJson<Article[]>(event, `/api/admin/support/articles${query ? `?q=${encodeURIComponent(query)}` : ''}`),
	]);
	return { query, messages, reports, drafts: mustLoad(drafts), keys, articles };
};

export const actions: Actions = {
	replyMessage: async (event) => {
		const form = await event.request.formData();
		const [id, body] = [field(form, 'id'), field(form, 'body')];
		if (!id || !body) return refuse('replyMessage', m.help_error_length());
		return act<HelpThread>(event, 'replyMessage', `/api/admin/support/messages/${encodeURIComponent(id)}/reply`, 'POST', { body });
	},

	closeMessage: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return refuse('closeMessage', m.help_error());
		return act<HelpThread>(event, 'closeMessage', `/api/admin/support/messages/${encodeURIComponent(id)}/close`, 'POST');
	},

	closeApp: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return refuse('closeApp', m.admin_reported_close_failed());
		return act(event, 'closeApp', `/api/admin/preview-shares/${encodeURIComponent(id)}`, 'DELETE');
	},

	publishDraft: async (event) => {
		const form = await event.request.formData();
		const id = field(form, 'id');
		const read = articleFromForm(form, { published: true });
		if (!id) return refuse('publishDraft', m.admin_draft_required());
		if (!read.ok) return refuse('publishDraft', read.message);
		return act<Article>(event, 'publishDraft', `/api/admin/support/drafts/${encodeURIComponent(id)}/publish`, 'POST', read.body);
	},

	dismissDraft: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return refuse('dismissDraft', m.admin_draft_required());
		return act(event, 'dismissDraft', `/api/admin/support/drafts/${encodeURIComponent(id)}/dismiss`, 'POST');
	},

	createKey: async (event) => {
		const form = await event.request.formData();
		const name = field(form, 'name');
		if (!name) return refuse('createKey', m.admin_key_name_required());
		// The new key comes back with its secret beside its fields, shown this once.
		return act<SupportKey & { secret: string }>(event, 'createKey', '/api/admin/support/keys', 'POST', { name, product_name: field(form, 'product_name') });
	},

	revokeKey: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return refuse('revokeKey', m.admin_key_required());
		return act(event, 'revokeKey', `/api/admin/support/keys/${encodeURIComponent(id)}`, 'DELETE');
	},
};
