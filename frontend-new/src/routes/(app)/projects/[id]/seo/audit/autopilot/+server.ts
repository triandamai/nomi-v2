import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const PUT: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = await event.request.json().catch(() => null);
	if (!body || typeof body !== 'object') return json({ error: 'Invalid autopilot settings.' }, { status: 400 });
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/seo/audit/autopilot`, {
		method: 'PUT',
		body: JSON.stringify(body),
	});
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not save autopilot settings.' }, { status: response.status });
	}
	return json(await response.json());
};
