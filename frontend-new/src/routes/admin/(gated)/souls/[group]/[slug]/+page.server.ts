import { m } from '$lib/paraglide/messages';
import type { AdminSoulDetail } from '$lib/admin/api';
import { act, field, getJson, mustLoad, refuse } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

const soulPath = (group: string, slug: string) =>
	`/api/admin/souls/${encodeURIComponent(group)}/${encodeURIComponent(slug)}`;

export const load: PageServerLoad = async (event) => {
	const loaded = mustLoad(await getJson<AdminSoulDetail>(event, soulPath(event.params.group, event.params.slug)));
	return {
		soul: loaded,
		title: loaded.ok ? loaded.data.name : m.admin_page_souls(),
	};
};

export const actions: Actions = {
	save: async (event) => {
		const form = await event.request.formData();
		const rawMarkdown = field(form, 'raw_markdown').replace(/\r\n/g, '\n');
		if (!rawMarkdown) return refuse('save', m.admin_souls_empty_markdown());
		return act(event, 'save', soulPath(event.params.group, event.params.slug), 'PUT', {
			raw_markdown: rawMarkdown,
		});
	},
	reset: async (event) =>
		act(event, 'reset', `${soulPath(event.params.group, event.params.slug)}/reset`, 'POST'),
	rollback: async (event) => {
		const form = await event.request.formData();
		const version = Number.parseInt(field(form, 'version'), 10);
		if (!Number.isFinite(version) || version <= 0) {
			return refuse('rollback', m.admin_souls_restore_failed());
		}
		return act(event, 'rollback', `${soulPath(event.params.group, event.params.slug)}/rollback`, 'POST', {
			version,
		});
	},
};
