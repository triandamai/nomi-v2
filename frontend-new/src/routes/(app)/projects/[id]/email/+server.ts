import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/email`);
	if (!response.ok) return json({ error: 'Could not load email settings.' }, { status: response.status });
	return json(await response.json());
};
