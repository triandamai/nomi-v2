import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const passed = async (response: Response) => new Response(await response.text(), { status: response.status, headers: { 'content-type': 'application/json' } });
const shares = (id: string) => `/api/projects/${encodeURIComponent(id)}/preview-shares`;

export const GET: RequestHandler = async (event) => passed(await apiFetch(event, shares(event.params.id)));

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	return passed(await apiFetch(event, shares(event.params.id), { method: 'POST' }));
};
