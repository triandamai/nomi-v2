import { fail } from '@sveltejs/kit';
import type { AdminScaffoldFile, AdminScaffoldTemplate } from '$lib/admin/api';
import { act, getJson, mustLoad } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

const endpoint = (stack: string) => `/api/admin/scaffolds/${encodeURIComponent(stack)}`;

export const load: PageServerLoad = async (event) => {
	const loaded = mustLoad(await getJson<AdminScaffoldTemplate>(event, endpoint(event.params.stack)));
	return { scaffold: loaded };
};

export const actions: Actions = {
	save: async (event) => {
		const form = await event.request.formData();
		const name = String(form.get('name') ?? '').trim();
		const description = String(form.get('description') ?? '').trim();
		const rawFiles = String(form.get('files_json') ?? '[]');
		let files: AdminScaffoldFile[];
		try {
			files = JSON.parse(rawFiles) as AdminScaffoldFile[];
		} catch {
			return fail(400, { action: 'save', error: 'Invalid files payload' });
		}
		return act(event, 'save', endpoint(event.params.stack), 'PUT', { name, description, files });
	},
	reset: async (event) => act(event, 'reset', `${endpoint(event.params.stack)}/reset`, 'POST'),
};
