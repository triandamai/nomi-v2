import { fail, redirect } from '@sveltejs/kit';
import { documentFromForm, type LegalListItem } from '$lib/admin/legal';
import { getJson, mustLoad, refuse, send } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

/** Admin › Legal (legal: view): every document, what's public and what's in draft. */
export const load: PageServerLoad = async (event) => ({ documents: mustLoad(await getJson<LegalListItem[]>(event, '/api/admin/legal/documents')) });

export const actions: Actions = {
	/** A new document (legal: write), opened at once to write its first version. */
	create: async (event) => {
		const read = documentFromForm(await event.request.formData());
		if (!read.ok) return refuse('create', read.message);
		const created = await send(event, '/api/admin/legal/documents', 'POST', read.input);
		if (!created.ok) return fail(created.problem.status >= 400 ? created.problem.status : 500, { action: 'create', ok: false as const, problem: created.problem });
		redirect(303, `/admin/legal/${read.input.slug}`);
	},
};
