import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const params = event.url.searchParams.toString();
	const reqHeaders = new Headers();
	for (const name of ['range', 'if-range']) {
		const value = event.request.headers.get(name);
		if (value) reqHeaders.set(name, value);
	}
	const upstream = await apiFetch(event, `/api/admin/storage/public/file?${params}`, { headers: reqHeaders }, { file: true });
	const headers = new Headers();
	for (const name of ['content-type', 'content-disposition', 'x-content-type-options', 'content-length', 'accept-ranges', 'content-range', 'etag', 'cache-control']) {
		const value = upstream.headers.get(name);
		if (value) headers.set(name, value);
	}
	return new Response(upstream.body, { status: upstream.status, headers });
};

export const DELETE: RequestHandler = async (event) => {
	const params = event.url.searchParams.toString();
	const upstream = await apiFetch(event, `/api/admin/storage/public/file?${params}`, { method: 'DELETE' });
	return new Response(upstream.body, { status: upstream.status });
};
