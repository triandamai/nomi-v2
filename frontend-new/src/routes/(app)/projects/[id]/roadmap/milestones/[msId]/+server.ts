import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async (event) => {
	const body = await event.request.text();
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/roadmap/milestones/${encodeURIComponent(event.params.msId)}`,
		{ method: 'PATCH', headers: { 'content-type': 'application/json' }, body },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not update milestone.' }, { status: response.status });
	}
	return json(await response.json());
};

export const DELETE: RequestHandler = async (event) => {
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/roadmap/milestones/${encodeURIComponent(event.params.msId)}`,
		{ method: 'DELETE' },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not delete milestone.' }, { status: response.status });
	}
	return new Response(null, { status: 204 });
};
