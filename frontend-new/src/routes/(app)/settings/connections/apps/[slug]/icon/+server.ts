import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

const KEPT = ['content-type', 'cache-control', 'content-security-policy', 'x-content-type-options'];

export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(event, `/api/connections/apps/${encodeURIComponent(event.params.slug)}/icon`).catch(() => null);
	if (!response?.ok) return new Response(null, { status: 404 });
	const headers = new Headers();
	for (const name of KEPT) {
		const value = response.headers.get(name);
		if (value) headers.set(name, value);
	}
	return new Response(response.body, { headers });
};
