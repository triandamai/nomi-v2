import type { Dashboard, HowBusy } from '$lib/admin/api';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [dashboard, now] = await Promise.all([getJson<Dashboard>(event, '/api/admin/dashboard'), getJson<HowBusy>(event, '/api/admin/metrics')]);
	return { dashboard: mustLoad(dashboard), now: now.ok ? now.data : null };
};
