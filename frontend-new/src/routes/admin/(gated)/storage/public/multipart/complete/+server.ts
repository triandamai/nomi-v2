import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const body = await event.request.text();
	const upstream = await apiFetch(event, '/api/admin/storage/public/multipart/complete', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body,
	});
	const contentType = upstream.headers.get('content-type') ?? 'application/json';
	return new Response(upstream.body, { status: upstream.status, headers: { 'content-type': contentType } });
};
