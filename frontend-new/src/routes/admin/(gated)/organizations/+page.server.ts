import type { AdminOrganizationList } from '$lib/admin/api';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

const PAGE_SIZE = 20;

export type OrgKind = 'all' | 'team' | 'personal';

function parseKind(value: string | null): OrgKind {
	if (value === 'team' || value === 'personal') return value;
	return 'all';
}

export const load: PageServerLoad = async (event) => {
	const query = (event.url.searchParams.get('query') ?? '').trim();
	const kind = parseKind(event.url.searchParams.get('kind'));
	const asked = Number.parseInt(event.url.searchParams.get('page') ?? '1', 10);
	const page = Number.isFinite(asked) && asked > 0 ? asked : 1;
	const params = new URLSearchParams({ page: String(page), page_size: String(PAGE_SIZE) });
	if (query) params.set('query', query);
	if (kind !== 'all') params.set('kind', kind);
	return {
		list: mustLoad(await getJson<AdminOrganizationList>(event, `/api/admin/organizations?${params}`)),
		query,
		kind,
		page,
		pageSize: PAGE_SIZE,
	};
};
