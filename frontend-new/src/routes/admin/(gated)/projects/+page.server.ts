import { m } from '$lib/paraglide/messages';
import type { AdminProject } from '$lib/admin/api';
import { act, field, getJson, mustLoad, refuse } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const query = (event.url.searchParams.get('query') ?? '').trim();
	const org = (event.url.searchParams.get('org') ?? '').trim();
	const params = new URLSearchParams();
	if (query) params.set('q', query);
	if (org) params.set('org', org);
	const search = params.size > 0 ? `?${params}` : '';
	const loaded = mustLoad(await getJson<{ projects: AdminProject[] }>(event, `/api/admin/projects${search}`));
	return {
		query,
		...(org ? { org } : {}),
		projects: loaded.ok ? { ok: true as const, data: loaded.data?.projects ?? [] } : loaded,
	};
};

export const actions: Actions = {
	transfer: async (event) => {
		const form = await event.request.formData();
		const projectId = field(form, 'project_id');
		const targetOrgId = field(form, 'target_org_id');
		if (!projectId) return refuse('transfer', m.admin_user_project_required());
		if (!targetOrgId) return refuse('transfer', m.admin_projects_transfer_required());
		return act(event, 'transfer', `/api/admin/projects/${encodeURIComponent(projectId)}/transfer`, 'POST', {
			target_org_id: targetOrgId,
		});
	},
};
