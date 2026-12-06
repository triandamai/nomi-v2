import { json } from '@sveltejs/kit';
import { buildAgentContext } from '$lib/domain/brain';
import { loadWorkspace } from '$lib/server/repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url }) => {
	const ws = await loadWorkspace();
	return json(
		buildAgentContext({
			origin: url.origin,
			members: ws.members,
			items: ws.items,
		}),
		{
			headers: {
				'cache-control': 'private, no-store',
			},
		},
	);
};
