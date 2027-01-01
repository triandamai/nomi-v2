import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const headers = new Headers({
		'content-type': event.request.headers.get('content-type') ?? 'application/octet-stream',
	});
	const body = await event.request.arrayBuffer();
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/branding/icon`,
		{ method: 'POST', headers, body },
		{ signedOut: 'return' },
	);
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};

export const DELETE: RequestHandler = async (event) => {
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/branding/icon`, {
		method: 'DELETE',
	});
	return new Response(null, { status: response.status });
};
