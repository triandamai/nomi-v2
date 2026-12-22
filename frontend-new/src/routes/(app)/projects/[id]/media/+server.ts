import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const qs = event.url.search;
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/media${qs}`);
	if (!response.ok) return json({ error: 'Could not load files.' }, { status: response.status });
	return json(await response.json());
};
