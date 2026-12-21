import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/memory/docs/${encodeURIComponent(event.params.docId)}/restore/${encodeURIComponent(event.params.revId)}`,
		{ method: 'POST' },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not restore memory version.' }, { status: response.status });
	}
	return json(await response.json());
};
