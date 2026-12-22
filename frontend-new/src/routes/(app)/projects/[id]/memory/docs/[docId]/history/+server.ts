import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/memory/docs/${encodeURIComponent(event.params.docId)}/history`,
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not load version history.' }, { status: response.status });
	}
	return json(await response.json());
};
