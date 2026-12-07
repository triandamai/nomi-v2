import { error } from '@sveltejs/kit';
import { getWikiPage, listWikiRevisions } from '$lib/server/wiki-repo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ params }) => {
	const page = await getWikiPage(params.slug);
	if (!page) error(404, { message: 'Wiki chapter not found.' });
	const revisions = await listWikiRevisions(page.id);
	return { page, revisions };
};
