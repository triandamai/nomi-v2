import { error, fail, redirect } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { OrgList } from '$lib/adapters/api';
import { apiFetch } from '$lib/server/api';
import { chooseProjectsWorkspace, createWorkspace } from '$lib/server/account';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const response = await apiFetch(event, '/api/orgs').catch(() => null);
	if (!response?.ok) error(503, { message: m.workspaces_load_failed() });
	const { orgs, project_org_id } = (await response.json()) as OrgList;
	const shown = orgs.find((org) => org.id === project_org_id) ?? orgs[0];
	if (!shown) error(404, { message: m.workspace_not_found() });
	redirect(303, `/settings/workspaces/${shown.id}${event.url.search}`);
};

export const actions: Actions = {
	create: async (event) => {
		const made = await createWorkspace(event, String((await event.request.formData()).get('name') ?? ''));
		if (made.ok) return { created: made.org };
		const message = made.field === 'required' ? m.workspace_name_required() : made.field === 'long' ? m.workspace_name_long() : made.message || m.workspace_create_failed();
		return fail(made.status, { field: 'name', message });
	},
	/** Where projects come from (the backend's one choice of workspace). */
	use: async (event) => {
		const id = String((await event.request.formData()).get('id') ?? '');
		if (!id) return fail(400, { message: m.workspace_choose_failed() });
		const chosen = await chooseProjectsWorkspace(event, id);
		return chosen.ok ? { used: id } : fail(chosen.status, { message: chosen.message || m.workspace_choose_failed() });
	},
};
