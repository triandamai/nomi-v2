import { json } from '@sveltejs/kit';
import type { AdminOrganizationList } from '$lib/admin/api';
import { getJson } from '$lib/server/admin';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const query = (event.url.searchParams.get('query') ?? '').trim();
	const params = new URLSearchParams({ active_only: 'true', page_size: '100' });
	if (query) params.set('query', query);
	const loaded = await getJson<AdminOrganizationList>(event, `/api/admin/organizations?${params}`);
	if (!loaded.ok) {
		return json({ error: loaded.problem.message || 'failed to load organizations' }, { status: loaded.problem.status || 500 });
	}
	return json(loaded.data);
};
