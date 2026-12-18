import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const body = await event.request.text();
	const upstream = await apiFetch(event, '/api/admin/storage/public/multipart/abort', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body,
	});
	return new Response(null, { status: upstream.status });
};
