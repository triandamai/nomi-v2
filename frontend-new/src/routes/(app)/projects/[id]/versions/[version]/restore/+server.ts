import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const version = Number(event.params.version);
	if (!Number.isInteger(version) || version < 0) return new Response(null, { status: 400 });
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/versions/${version}/restore`, { method: 'POST' });
	if (response.ok) return new Response(null, { status: 204 });
	const why = ((await response.json().catch(() => null)) as { error?: unknown } | null)?.error;
	return json({ error: typeof why === 'string' ? why : null }, { status: response.status });
};
