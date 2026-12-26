import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/showcase`);
	if (!response.ok) return json({ error: 'Could not load showcase settings.' }, { status: response.status });
	return json(await response.json());
};

export const PUT: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = await event.request.json().catch(() => null);
	if (!body || typeof body !== 'object') return json({ error: 'Invalid showcase settings.' }, { status: 400 });
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/showcase`, {
		method: 'PUT',
		body: JSON.stringify(body),
	});
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not save showcase settings.' }, { status: response.status });
	}
	return json(await response.json());
};
