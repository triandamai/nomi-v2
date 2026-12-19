import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const raw = (await event.request.json().catch(() => null)) as Record<string, unknown> | null;
	const payload: Record<string, unknown> = {};
	if (typeof raw?.route_path === 'string' && raw.route_path.trim()) payload.route_path = raw.route_path.trim();
	if (raw?.viewport === 'desktop' || raw?.viewport === 'mobile') payload.viewport = raw.viewport;

	const id = encodeURIComponent(event.params.id);
	const response = await apiFetch(event, `/api/projects/${id}/preview-screenshot`, {
		method: 'POST',
		body: JSON.stringify(payload),
	}).catch(() => null);
	if (!response) return new Response(null, { status: 503 });
	return new Response(response.body, {
		status: response.status,
		headers: {
			'content-type': response.headers.get('content-type') ?? 'image/png',
			'cache-control': 'no-store',
		},
	});
};
