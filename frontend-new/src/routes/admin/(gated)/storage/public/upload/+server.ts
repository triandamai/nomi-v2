import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const headers = new Headers();
	for (const name of ['content-type', 'x-file-name', 'x-asset-folder']) {
		const value = event.request.headers.get(name);
		if (value) headers.set(name, value);
	}
	const body = await event.request.arrayBuffer();
	const upstream = await apiFetch(event, '/api/admin/storage/public', {
		method: 'POST',
		headers,
		body,
	});
	const contentType = upstream.headers.get('content-type') ?? 'application/json';
	return new Response(upstream.body, { status: upstream.status, headers: { 'content-type': contentType } });
};
