import { error, fail, redirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { documentFromForm, versionFromForm, type LegalDocument } from '$lib/admin/legal';
import { act, field, getJson, mustLoad, refuse, send } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

// Admin › Legal › a document (legal: view; write for drafts and settings; manage to publish and
// withdraw). `?v=` picks the version shown, else the newest. A published version is read only:
// a change is a new version, copied from the one shown.

const path = (slug: string, rest = '') => `/api/admin/legal/documents/${encodeURIComponent(slug)}${rest}`;

export const load: PageServerLoad = async (event) => {
	const loaded = mustLoad(await getJson<LegalDocument>(event, path(event.params.slug)));
	if (!loaded.ok && loaded.problem.status === 404) error(404, { message: m.admin_legal_missing() });
	const wanted = event.url.searchParams.get('v');
	const selected = loaded.ok ? (loaded.data.versions.find((v) => v.version === wanted) ?? loaded.data.versions[0] ?? null) : null;
	return { document: loaded, selected: selected?.version ?? null };
};

const failed = (action: string, problem: { status: number; message: string }) => fail(problem.status >= 400 ? problem.status : 500, { action, ok: false as const, problem });

export const actions: Actions = {
	saveDocument: async (event) => {
		const read = documentFromForm(await event.request.formData());
		if (!read.ok) return refuse('saveDocument', read.message);
		return act(event, 'saveDocument', path(event.params.slug), 'PATCH', { ...read.input, slug: event.params.slug });
	},

	withdraw: async (event) => {
		const done = await send(event, path(event.params.slug), 'DELETE');
		if (!done.ok) return failed('withdraw', done.problem);
		redirect(303, '/admin/legal');
	},

	/** A new draft: `version` and `material`, its texts copied from `from` (or empty). */
	newVersion: async (event) => {
		const form = await event.request.formData();
		const version = field(form, 'version');
		const from = field(form, 'from');
		const loaded = await getJson<LegalDocument>(event, path(event.params.slug));
		if (!loaded.ok) return failed('newVersion', loaded.problem);
		const source = loaded.data.versions.find((v) => v.version === from) ?? loaded.data.versions[0];
		const body = {
			version,
			effective_at: null,
			material: form.get('material') === 'on',
			id: source?.texts.id ?? { title: m.admin_legal_untitled(), summary: '', body_md: '## 1.\n' },
			en: source?.texts.en ?? null,
		};
		const created = await send(event, path(event.params.slug, '/versions'), 'POST', body);
		if (!created.ok) return failed('newVersion', created.problem);
		redirect(303, `/admin/legal/${event.params.slug}?v=${encodeURIComponent(version)}`);
	},

	saveVersion: async (event) => {
		const read = versionFromForm(await event.request.formData());
		if (!read.ok) return refuse('saveVersion', read.message);
		return act(event, 'saveVersion', path(event.params.slug, `/versions/${encodeURIComponent(read.input.version)}`), 'PUT', read.input);
	},

	publish: async (event) => {
		const version = field(await event.request.formData(), 'version');
		return act(event, 'publish', path(event.params.slug, `/versions/${encodeURIComponent(version)}/publish`), 'POST');
	},

	deleteVersion: async (event) => {
		const version = field(await event.request.formData(), 'version');
		const done = await send(event, path(event.params.slug, `/versions/${encodeURIComponent(version)}`), 'DELETE');
		if (!done.ok) return failed('deleteVersion', done.problem);
		redirect(303, `/admin/legal/${event.params.slug}`);
	},
};
