import type { AdminScaffoldsListResponse } from '$lib/admin/api';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const loaded = mustLoad(await getJson<AdminScaffoldsListResponse>(event, '/api/admin/scaffolds'));
	return { scaffolds: loaded };
};
