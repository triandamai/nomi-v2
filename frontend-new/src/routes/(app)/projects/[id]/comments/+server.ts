import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const id = encodeURIComponent(event.params.id);
	const response = await apiFetch(event, `/api/projects/${id}/comments`).catch(() => null);
	if (!response) return new Response(null, { status: 503 });
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const raw = (await event.request.json().catch(() => null)) as Record<string, unknown> | null;
	const bodyText = typeof raw?.body === 'string' ? raw.body.trim() : '';
	if (!raw || !bodyText) return new Response(null, { status: 400 });

	const payload: Record<string, unknown> = { body: bodyText };
	if (typeof raw.parent_id === 'string' && raw.parent_id.trim()) payload.parent_id = raw.parent_id.trim();
	if (typeof raw.route_path === 'string' && raw.route_path.trim()) payload.route_path = raw.route_path.trim();
	if (typeof raw.selector === 'string' && raw.selector.trim()) payload.selector = raw.selector.trim();
	if (typeof raw.design_id === 'string' && raw.design_id.trim()) payload.design_id = raw.design_id.trim();
	if (typeof raw.x_pct === 'number' && Number.isFinite(raw.x_pct)) payload.x_pct = raw.x_pct;
	if (typeof raw.y_pct === 'number' && Number.isFinite(raw.y_pct)) payload.y_pct = raw.y_pct;

	const id = encodeURIComponent(event.params.id);
	const response = await apiFetch(event, `/api/projects/${id}/comments`, {
		method: 'POST',
		body: JSON.stringify(payload),
	}).catch(() => null);
	if (!response) return new Response(null, { status: 503 });
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};
