import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/memory/docs`,
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not load memory files.' }, { status: response.status });
	}
	return json(await response.json());
};

export const POST: RequestHandler = async (event) => {
	const body = await event.request.text();
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/memory/docs`,
		{ method: 'POST', headers: { 'content-type': 'application/json' }, body },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not create memory file.' }, { status: response.status });
	}
	return json(await response.json(), { status: response.status });
};
