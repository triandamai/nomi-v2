import { listWikiPages } from '$lib/server/wiki-repo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ url }) => ({
	origin: url.origin,
	hasBearerToken: (process.env.DESK_BRAIN_TOKEN?.trim().length ?? 0) >= 16,
	wikiPages: await listWikiPages(),
});
