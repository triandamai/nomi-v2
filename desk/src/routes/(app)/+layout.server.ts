import { loadWorkspace } from '$lib/server/repo';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, depends }) => {
	depends('desk:workspace');
	const ws = await loadWorkspace();
	return { ws, user: locals.user! };
};
