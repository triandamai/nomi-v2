import { COLUMNS_CHANGED, COLUMNS_COOKIE, readColumns } from '$refs/columns';
import { countWaiting } from '$server/save-ref';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, cookies, depends }) => {
	depends(COLUMNS_CHANGED);
	return {
		person: locals.person && { name: locals.person.name, isAdmin: locals.person.role === 'admin' },
		waiting: locals.person ? await countWaiting() : 0,
		columns: readColumns(cookies.get(COLUMNS_COOKIE)),
	};
};
