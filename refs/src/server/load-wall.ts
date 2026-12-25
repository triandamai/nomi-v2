import { wallSize } from '$refs/search-query';
import { searchFrom } from './read-search';
import { countCategories, searchRefs } from './search';

export async function loadWall(params: URLSearchParams) {
	const input = searchFrom(params);
	const [{ refs, total, wider }, counts] = await Promise.all([searchRefs({ ...input, page: 1 }, wallSize(input.page)), countCategories(input)]);
	return { input, refs, total, wider, counts };
}
