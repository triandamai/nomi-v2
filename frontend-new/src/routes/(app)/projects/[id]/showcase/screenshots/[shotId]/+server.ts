import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const DELETE: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/showcase/screenshots/${encodeURIComponent(event.params.shotId)}`,
		{ method: 'DELETE' },
	);
	if (!response.ok) return json({ error: 'Could not remove screenshot.' }, { status: response.status });
	return json(await response.json());
};
