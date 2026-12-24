import { apiUrl } from '$lib/server/api';
import { openPreview } from '$lib/server/previewGrant';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => proxy(event);
export const HEAD: RequestHandler = async (event) => proxy(event);
export const POST: RequestHandler = async (event) => proxy(event);
export const PUT: RequestHandler = async (event) => proxy(event);
export const PATCH: RequestHandler = async (event) => proxy(event);
export const DELETE: RequestHandler = async (event) => proxy(event);
export const OPTIONS: RequestHandler = async (event) => proxy(event);
export const trailingSlash = 'ignore';

async function proxy(event: Parameters<RequestHandler>[0]): Promise<Response> {
	const [first = '', ...rest] = event.params.path.split('/');
	const token = first.startsWith('~') ? openPreview(first.slice(1), event.params.id) : null;
	if (!token || rest.some((segment) => segment === '.' || segment === '..')) return new Response(null, { status: 403 });
	const path = rest.filter(Boolean).map(encodeURIComponent).join('/') || 'index.html';
	const query = event.url.search;
	const response = await event.fetch(apiUrl(`/api/projects/${encodeURIComponent(event.params.id)}/sandbox/preview/${path}${query}`), {
		method: event.request.method,
		headers: {
			Authorization: `Bearer ${token}`,
			...(event.request.headers.get('content-type') ? { 'Content-Type': event.request.headers.get('content-type')! } : {}),
			...(event.request.headers.get('accept') ? { Accept: event.request.headers.get('accept')! } : {}),
			...(event.request.headers.get('range') ? { Range: event.request.headers.get('range')! } : {}),
		},
		body: event.request.method === 'GET' || event.request.method === 'HEAD' ? undefined : event.request.body,
		// @ts-expect-error duplex is required for streaming request bodies in the Worker runtime
		duplex: 'half',
	}).catch(() => new Response(null, { status: 503 }));
	const headers = new Headers();
	for (const name of ['content-type', 'cache-control', 'etag', 'last-modified', 'content-range', 'accept-ranges']) {
		const value = response.headers.get(name);
		if (value) headers.set(name, value);
	}
	headers.set('cache-control', 'no-store');
	headers.set('content-security-policy', 'sandbox allow-scripts');
	headers.set('referrer-policy', 'no-referrer');
	headers.set('x-content-type-options', 'nosniff');
	return new Response(response.body, { status: response.status, headers });
}
