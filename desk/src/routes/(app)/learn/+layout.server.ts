import { listLearnPages } from '$lib/server/learn-repo';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ locals, depends }) => {
	depends('desk:learn');
	return { learnPages: await listLearnPages(), canEditLearn: locals.user!.canEditWiki };
};
