import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const version = Number(event.params.version);
	if (!Number.isInteger(version) || version < 0) return new Response(null, { status: 400 });
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/versions/${version}/restore`, { method: 'POST' });
	return new Response(null, { status: response.ok ? 204 : response.status });
};
