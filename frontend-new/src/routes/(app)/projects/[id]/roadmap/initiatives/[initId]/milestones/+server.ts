import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const body = await event.request.text();
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/roadmap/initiatives/${encodeURIComponent(event.params.initId)}/milestones`,
		{ method: 'POST', headers: { 'content-type': 'application/json' }, body },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not add milestone.' }, { status: response.status });
	}
	return json(await response.json(), { status: response.status });
};
