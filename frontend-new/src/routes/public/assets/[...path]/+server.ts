import { apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

const REQ_HEADERS = ['range', 'if-none-match', 'if-modified-since'];
const RES_HEADERS = [
	'content-type',
	'content-length',
	'content-range',
	'accept-ranges',
	'cache-control',
	'etag',
	'access-control-allow-origin',
	'x-content-type-options',
];

async function proxy(method: 'GET' | 'HEAD', path: string, request: Request, fetchFn: typeof fetch): Promise<Response> {
	const cleanPath = path.replace(/^\/+/, '');
	if (!cleanPath) {
		return new Response('Not Found', { status: 404, headers: { 'content-type': 'text/plain; charset=utf-8' } });
	}
	const headers = new Headers();
	for (const name of REQ_HEADERS) {
		const value = request.headers.get(name);
		if (value) headers.set(name, value);
	}
	try {
		const upstream = await fetchFn(apiUrl(`/api/public/assets/${cleanPath}`), { method, headers });
		const outHeaders = new Headers();
		for (const name of RES_HEADERS) {
			const value = upstream.headers.get(name);
			if (value) outHeaders.set(name, value);
		}
		return new Response(method === 'HEAD' ? null : upstream.body, { status: upstream.status, headers: outHeaders });
	} catch {
		return new Response('Bad Gateway', { status: 502, headers: { 'content-type': 'text/plain; charset=utf-8' } });
	}
}

export const GET: RequestHandler = ({ params, request, fetch }) => proxy('GET', params.path, request, fetch);
export const HEAD: RequestHandler = ({ params, request, fetch }) => proxy('HEAD', params.path, request, fetch);
