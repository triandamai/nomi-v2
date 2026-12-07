import { json } from '@sveltejs/kit';
import { buildAgentContext } from '$lib/domain/brain';
import { loadWorkspace } from '$lib/server/repo';
import { listWikiPages } from '$lib/server/wiki-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url }) => {
	const [ws, wikiPages] = await Promise.all([loadWorkspace(), listWikiPages()]);
	return json(
		buildAgentContext({
			origin: url.origin,
			members: ws.members,
			items: ws.items,
			wikiPages,
		}),
		{
			headers: {
				'cache-control': 'private, no-store',
			},
		},
	);
};
