import type { Configuration } from '$lib/admin/api';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const configuration = await getJson<Configuration>(event, '/api/admin/configuration');
	return { configuration: mustLoad(configuration) };
};
