import { error, fail } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import {
	createGenUiSource,
	deleteGenUiSource,
	loadGenUiSource,
	loadGenUiSources,
	refreshGenUiSource,
	selectGenUiSource,
	updateGenUiSource,
	type GenUiSourceKind,
} from '$lib/server/genUiSources';
import type { Actions, PageServerLoad } from './$types';

const VALID_KINDS: GenUiSourceKind[] = ['markdown', 'url', 'llms_txt'];

const field = (form: FormData, name: string) => String(form.get(name) ?? '').trim();

function parseKind(raw: string): GenUiSourceKind | null {
	return VALID_KINDS.includes(raw as GenUiSourceKind) ? (raw as GenUiSourceKind) : null;
}

function mapErrorMessage(code: string | undefined, fallback: string): { field?: string; message: string } {
	switch (code) {
		case 'name_required':
			return { field: 'name', message: m.gen_ui_err_name_required() };
		case 'name_too_long':
			return { field: 'name', message: m.gen_ui_err_name_too_long() };
		case 'content_required':
			return { field: 'content', message: m.gen_ui_err_content_required() };
		case 'content_too_large':
			return { field: 'content', message: m.gen_ui_err_content_too_large() };
		case 'invalid_url':
			return { field: 'source_url', message: m.gen_ui_err_invalid_url() };
		case 'private_address':
			return { field: 'source_url', message: m.gen_ui_err_private_address() };
		case 'fetch_failed':
			return { field: 'source_url', message: m.gen_ui_err_fetch_failed() };
		case 'empty_content':
			return { field: 'source_url', message: m.gen_ui_err_empty_content() };
		case 'unsupported_content':
			return { field: 'source_url', message: m.gen_ui_err_unsupported_content() };
		case 'too_many_sources':
			return { message: m.gen_ui_err_too_many() };
		default:
			return { message: fallback || m.action_failed() };
	}
}

export const load: PageServerLoad = async (event) => {
	event.depends('app:gen-ui');
	const data = await loadGenUiSources(event);
	if (!data) error(503, { message: m.gen_ui_load_failed() });
	const active = data.sources.find((s) => s.selected);
	return {
		title: m.settings_gen_ui(), v4: true,
		meta: active ? active.name : m.gen_ui_default_name(),
		...data,
	};
};

export const actions: Actions = {
	create: async (event) => {
		const form = await event.request.formData();
		const name = field(form, 'name');
		const kind = parseKind(field(form, 'kind'));
		if (!name) return fail(400, { field: 'name', message: m.gen_ui_err_name_required() });
		if (!kind) return fail(400, { message: m.action_failed() });

		const select = form.get('select') === 'true';
		if (kind === 'markdown') {
			const content = String(form.get('content') ?? '').trim();
			if (!content) return fail(400, { field: 'content', message: m.gen_ui_err_content_required() });
			const done = await createGenUiSource(event, { name, kind, content, select });
			if (done.ok) return { created: done.data };
			return fail(done.status, mapErrorMessage(done.code, done.message));
		}

		const sourceUrl = field(form, 'source_url');
		if (!sourceUrl) return fail(400, { field: 'source_url', message: m.gen_ui_err_invalid_url() });
		const done = await createGenUiSource(event, { name, kind, source_url: sourceUrl, select });
		if (done.ok) return { created: done.data };
		return fail(done.status, mapErrorMessage(done.code, done.message));
	},

	select: async (event) => {
		const form = await event.request.formData();
		const rawId = field(form, 'source_id');
		const done = await selectGenUiSource(event, rawId ? rawId : null);
		if (done.ok) return { selected_id: done.data.selected_id };
		return fail(done.status, { message: done.message || m.action_failed() });
	},

	refresh: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return fail(400, { message: m.action_failed() });
		const done = await refreshGenUiSource(event, id);
		if (done.ok) return { refreshed: done.data };
		return fail(done.status, mapErrorMessage(done.code, done.message));
	},

	loadDetail: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return fail(400, { message: m.action_failed() });
		const done = await loadGenUiSource(event, id);
		if (done.ok) return { detail: done.data };
		return fail(done.status, { message: done.message || m.action_failed() });
	},

	update: async (event) => {
		const form = await event.request.formData();
		const id = field(form, 'id');
		const name = field(form, 'name');
		if (!id) return fail(400, { message: m.action_failed() });
		if (!name) return fail(400, { field: 'name', message: m.gen_ui_err_name_required() });
		const content = form.has('content') ? String(form.get('content') ?? '').trim() : undefined;
		const sourceUrl = form.has('source_url') ? field(form, 'source_url') : undefined;
		if (content !== undefined && !content) {
			return fail(400, { field: 'content', message: m.gen_ui_err_content_required() });
		}
		if (sourceUrl !== undefined && !sourceUrl) {
			return fail(400, { field: 'source_url', message: m.gen_ui_err_invalid_url() });
		}
		const done = await updateGenUiSource(event, id, {
			name,
			...(content !== undefined && { content }),
			...(sourceUrl !== undefined && { source_url: sourceUrl }),
		});
		if (done.ok) return { updated: done.data };
		return fail(done.status, mapErrorMessage(done.code, done.message));
	},

	remove: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return fail(400, { message: m.action_failed() });
		const done = await deleteGenUiSource(event, id);
		if (done.ok) return { removed: id };
		return fail(done.status, { message: done.message || m.action_failed() });
	},
};
