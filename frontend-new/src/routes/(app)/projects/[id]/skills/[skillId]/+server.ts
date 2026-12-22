import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async (event) => {
	const body = await event.request.text();
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/skills/${encodeURIComponent(event.params.skillId)}`,
		{ method: 'PATCH', headers: { 'content-type': 'application/json' }, body },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not update skill.' }, { status: response.status });
	}
	return json(await response.json());
};

export const DELETE: RequestHandler = async (event) => {
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/skills/${encodeURIComponent(event.params.skillId)}`,
		{ method: 'DELETE' },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not remove skill.' }, { status: response.status });
	}
	return new Response(null, { status: 204 });
};
