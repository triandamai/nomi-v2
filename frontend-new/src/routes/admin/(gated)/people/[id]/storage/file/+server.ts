import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const params = event.url.searchParams.toString();
	const upstream = await apiFetch(event, `/api/admin/users/${event.params.id}/storage/file?${params}`, undefined, { file: true });
	const headers = new Headers();
	for (const name of ['content-type', 'content-disposition', 'x-content-type-options', 'content-length']) {
		const value = upstream.headers.get(name);
		if (value) headers.set(name, value);
	}
	return new Response(upstream.body, { status: upstream.status, headers });
};

export const DELETE: RequestHandler = async (event) => {
	const params = event.url.searchParams.toString();
	const upstream = await apiFetch(event, `/api/admin/users/${event.params.id}/storage/file?${params}`, { method: 'DELETE' });
	return new Response(upstream.body, { status: upstream.status });
};
