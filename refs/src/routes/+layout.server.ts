import { COLUMNS_CHANGED, COLUMNS_COOKIE, readColumns } from '$refs/columns';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ locals, cookies, depends }) => {
	depends(COLUMNS_CHANGED);
	return {
		person: locals.person && { name: locals.person.name, isAdmin: locals.person.role === 'admin' },
		columns: readColumns(cookies.get(COLUMNS_COOKIE)),
	};
};
