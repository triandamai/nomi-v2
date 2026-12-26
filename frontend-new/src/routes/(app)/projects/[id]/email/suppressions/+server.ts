import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = await event.request.json().catch(() => null);
	if (!body || typeof body !== 'object') return json({ error: 'Invalid email address.' }, { status: 400 });
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/email/suppressions`, {
		method: 'POST',
		body: JSON.stringify(body),
	});
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not add suppressed address.' }, { status: response.status });
	}
	return json(await response.json(), { status: response.status });
};
