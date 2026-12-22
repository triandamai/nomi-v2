import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = await event.request.json().catch(() => null);
	if (!body || typeof body !== 'object') return json({ error: 'Invalid request.' }, { status: 400 });
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/media/bulk-delete`, {
		method: 'POST',
		body: JSON.stringify(body),
	});
	return new Response(null, { status: response.status });
};
