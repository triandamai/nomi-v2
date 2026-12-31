import { m } from '$lib/paraglide/messages';
import type { AdminModel, PictureTest, Problem } from '$lib/admin/api';
import { act, field, getJson, mustLoad, refuse, send } from '$lib/server/admin';
import { fail, type RequestEvent } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

type RoleChange = [path: string, method: 'PUT', body: unknown];

async function sendUntilRefused(event: RequestEvent, changes: RoleChange[]): Promise<Problem | null> {
	for (const [path, method, body] of changes) {
		const result = await send(event, path, method, body);
		if (!result.ok) return result.problem;
	}
	return null;
}

export const load: PageServerLoad = async (event) => ({ models: mustLoad(await getJson<AdminModel[]>(event, '/api/admin/settings/llm/models')) });

export const actions: Actions = {
	enable: async (event) => {
		const form = await event.request.formData();
		const id = field(form, 'id');
		if (!id) return refuse('enable', m.admin_model_required());
		return act(event, 'enable', `/api/admin/settings/llm/models/${encodeURIComponent(id)}/enabled`, 'PUT', { enabled: form.get('enabled') === 'on' });
	},

	/** Deletes a model, the default too: the oldest model that is on then becomes the default. */
	delete: async (event) => {
		const id = field(await event.request.formData(), 'id');
		if (!id) return refuse('delete', m.admin_model_required());
		return act(event, 'delete', `/api/admin/settings/llm/models/${encodeURIComponent(id)}`, 'DELETE');
	},

	roles: async (event) => {
		const form = await event.request.formData();
		const changes: RoleChange[] = [];
		const defaultId = field(form, 'default_id');
		if (defaultId && defaultId !== field(form, 'was_default')) changes.push([`/api/admin/settings/llm/models/${encodeURIComponent(defaultId)}/default`, 'PUT', undefined]);
		for (const role of ['files', 'coding', 'design', 'design-pictures'] as const) {
			const name = role.replace('-', '_');
			const id = field(form, `${name}_id`);
			if (id !== field(form, `was_${name}`)) changes.push([`/api/admin/settings/llm/${role}-model`, 'PUT', { id: id || null }]);
		}
		const refused = await sendUntilRefused(event, changes);
		if (refused) return fail(refused.status >= 400 ? refused.status : 500, { action: 'roles', ok: false as const, problem: refused });
		return { action: 'roles', ok: true as const, data: null };
	},

	testPicture: async (event) => {
		const form = await event.request.formData();
		const id = field(form, 'design_pictures_id') || field(form, 'files_id');
		if (!id) return refuse('testPicture', m.admin_model_required());
		return act<PictureTest>(event, 'testPicture', `/api/admin/settings/llm/models/${encodeURIComponent(id)}/test-picture`, 'POST');
	},
};
