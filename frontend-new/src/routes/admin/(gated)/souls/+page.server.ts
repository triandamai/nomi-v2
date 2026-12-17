import type { AdminSoulsListResponse } from '$lib/admin/api';
import { act, getJson, mustLoad } from '$lib/server/admin';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const loaded = mustLoad(await getJson<AdminSoulsListResponse>(event, '/api/admin/souls'));
	return { souls: loaded };
};

export const actions: Actions = {
	sync: async (event) => act(event, 'sync', '/api/admin/souls/sync', 'POST'),
};
