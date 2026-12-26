import { apiFetch, apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request, cookies, fetch, url }) => {
	const origin = request.headers.get('origin');
	if (origin && origin !== url.origin) return new Response(null, { status: 403 });
	const accessToken = cookies.get('access_token');
	if (!accessToken) return new Response(null, { status: 401 });
	const response = await fetch(apiUrl(`/api/projects/${encodeURIComponent(params.id)}/branding/icon`), {
		method: 'POST',
		headers: {
			authorization: `Bearer ${accessToken}`,
			'content-type': request.headers.get('content-type') ?? 'application/octet-stream',
		},
		body: request.body,
		duplex: 'half',
	} as RequestInit);
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};

export const DELETE: RequestHandler = async (event) => {
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/branding/icon`, {
		method: 'DELETE',
	});
	return new Response(null, { status: response.status });
};
