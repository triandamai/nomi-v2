import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const range = event.url.searchParams.get('range') ?? '7d';
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/analytics?range=${encodeURIComponent(range)}`,
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not load analytics.' }, { status: response.status });
	}
	return json(await response.json());
};
