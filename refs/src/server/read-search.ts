import { error } from '@sveltejs/kit';
import { readSearch, UnknownCategoryError, type SearchInput } from '$refs/search-query';

export function searchFrom(params: URLSearchParams): SearchInput {
	try {
		return readSearch(params);
	} catch (problem) {
		if (problem instanceof UnknownCategoryError) error(400, problem.message);
		throw problem;
	}
}
