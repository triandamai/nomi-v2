import { wallSize } from '$refs/search-query';
import { searchFrom } from '$server/read-search';
import { countCategories, searchRefs } from '$server/search';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ url }) => {
	const input = searchFrom(url.searchParams);
	const [{ refs, total, wider }, counts] = await Promise.all([searchRefs({ ...input, page: 1 }, wallSize(input.page)), countCategories(input)]);
	return { input, refs, total, wider, counts };
};
