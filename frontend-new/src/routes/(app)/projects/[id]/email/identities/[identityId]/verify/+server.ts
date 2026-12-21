import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/email/identities/${encodeURIComponent(event.params.identityId)}/verify`,
		{ method: 'POST' },
	);
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not verify sender.' }, { status: response.status });
	}
	return json(await response.json());
};
