import { audienceFrom, audienceQuery, type EntryPage } from '$lib/admin/waitlist';
import { getJson, mustLoad } from '$lib/server/admin';
import type { PageServerLoad } from './$types';

const PER_PAGE = 50;

export const load: PageServerLoad = async (event) => {
	const filter = audienceFrom(event.url.searchParams);
	const page = Math.max(1, Math.floor(Number(event.url.searchParams.get('page')) || 1));
	const query = audienceQuery({ ...filter, limit: undefined });
	const entries = mustLoad(await getJson<EntryPage>(event, `/api/admin/waitlist/entries?${query}${query ? '&' : ''}page=${page}&per_page=${PER_PAGE}`));
	return { filter, page, query, entries };
};
