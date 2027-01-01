import { error } from '@sveltejs/kit';
import { learnIdFromParam } from '$lib/domain/learn';
import { getLearnPage } from '$lib/server/learn-repo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
	const id = learnIdFromParam(params.page);
	const lesson = id ? await getLearnPage(id) : null;
	if (!lesson) error(404, { message: 'This Learn page doesn’t exist, or it was deleted.' });
	return { lesson };
};
