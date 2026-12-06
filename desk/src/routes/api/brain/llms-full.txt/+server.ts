import { renderLlmsFull } from '$lib/domain/brain';
import { loadWorkspace } from '$lib/server/repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url }) => {
	const ws = await loadWorkspace();
	const body = renderLlmsFull({
		origin: url.origin,
		members: ws.members,
		items: ws.items,
	});
	return new Response(body, {
		headers: {
			'content-type': 'text/plain; charset=utf-8',
			'cache-control': 'private, no-store',
		},
	});
};
