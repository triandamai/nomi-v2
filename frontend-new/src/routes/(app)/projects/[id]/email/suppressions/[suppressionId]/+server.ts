import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const DELETE: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/email/suppressions/${encodeURIComponent(event.params.suppressionId)}`,
		{ method: 'DELETE' },
	);
	return new Response(null, { status: response.status });
};
