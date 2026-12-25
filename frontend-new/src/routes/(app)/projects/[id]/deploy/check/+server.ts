import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/deploy/check`);
	return new Response(await response.text(), { status: response.status, headers: { 'content-type': 'application/json' } });
};
