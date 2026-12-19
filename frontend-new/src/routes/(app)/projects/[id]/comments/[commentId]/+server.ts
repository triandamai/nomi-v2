import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const raw = (await event.request.json().catch(() => null)) as Record<string, unknown> | null;
	if (raw?.status !== 'open' && raw?.status !== 'resolved') return new Response(null, { status: 400 });

	const id = encodeURIComponent(event.params.id);
	const commentId = encodeURIComponent(event.params.commentId);
	const response = await apiFetch(event, `/api/projects/${id}/comments/${commentId}`, {
		method: 'PATCH',
		body: JSON.stringify({ status: raw.status }),
	}).catch(() => null);
	if (!response) return new Response(null, { status: 503 });
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};

export const DELETE: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const id = encodeURIComponent(event.params.id);
	const commentId = encodeURIComponent(event.params.commentId);
	const response = await apiFetch(event, `/api/projects/${id}/comments/${commentId}`, {
		method: 'DELETE',
	}).catch(() => null);
	if (!response) return new Response(null, { status: 503 });
	return new Response(null, { status: response.status });
};
