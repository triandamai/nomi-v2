import { loadProjectsWorkspace } from '$lib/server/projects-repo';
import { loadWorkspace } from '$lib/server/repo';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, depends }) => {
	depends('desk:workspace');
	const user = locals.user!;
	const [ws, pm] = await Promise.all([
		loadWorkspace(),
		loadProjectsWorkspace(user.id, user.memberId, user.role === 'admin'),
	]);
	return { ws, pm, user };
};
