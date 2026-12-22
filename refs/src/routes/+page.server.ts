import { error } from '@sveltejs/kit';
import { readSearch, UnknownCategoryError, type SearchInput } from '$refs/search-query';
import { countCategories, searchRefs, WALL_PAGE_SIZE } from '$server/search';
import type { PageServerLoad } from './$types';

function searchFrom(params: URLSearchParams): SearchInput {
	try {
		return readSearch(params);
	} catch (problem) {
		if (problem instanceof UnknownCategoryError) error(400, problem.message);
		throw problem;
	}
}

export const load: PageServerLoad = async ({ url }) => {
	const input = searchFrom(url.searchParams);
	const [{ refs, total, wider }, counts] = await Promise.all([searchRefs({ ...input, page: 1 }, input.page * WALL_PAGE_SIZE), countCategories(input)]);
	return { input, refs, total, wider, counts };
};
