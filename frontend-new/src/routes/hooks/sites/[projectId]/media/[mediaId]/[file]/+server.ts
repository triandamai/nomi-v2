import { apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

const UUID = /^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$/;
const FORWARD_REQ_HEADERS = ['range', 'if-none-match', 'if-modified-since'];
const FORWARD_RES_HEADERS = [
	'content-type',
	'content-length',
	'content-range',
	'accept-ranges',
	'cache-control',
	'etag',
	'access-control-allow-origin',
	'cross-origin-resource-policy',
	'x-content-type-options',
	'content-disposition',
];

const proxyMedia: RequestHandler = async ({ params, request, fetch }) => {
	if (!UUID.test(params.projectId) || !UUID.test(params.mediaId)) {
		return new Response(null, { status: 404 });
	}
	const reqHeaders = new Headers();
	for (const name of FORWARD_REQ_HEADERS) {
		const value = request.headers.get(name);
		if (value) reqHeaders.set(name, value);
	}
	const response = await fetch(
		apiUrl(`/api/hooks/sites/${params.projectId}/media/${params.mediaId}/${encodeURIComponent(params.file)}`),
		{
			method: request.method,
			headers: reqHeaders,
		},
	);
	if (response.status >= 400 && response.status !== 416) {
		return new Response(null, { status: response.status });
	}
	const headers = new Headers();
	for (const name of FORWARD_RES_HEADERS) {
		const value = response.headers.get(name);
		if (value) headers.set(name, value);
	}
	if (!headers.has('content-type') && response.status !== 304 && response.status !== 416) {
		headers.set('content-type', 'application/octet-stream');
	}
	if (!headers.has('cache-control') && response.status < 400) {
		headers.set('cache-control', 'public, max-age=31536000, immutable');
	}
	if (!headers.has('x-content-type-options')) {
		headers.set('x-content-type-options', 'nosniff');
	}
	if (response.status < 400) {
		if (!headers.has('access-control-allow-origin')) {
			headers.set('access-control-allow-origin', '*');
		}
		if (!headers.has('cross-origin-resource-policy')) {
			headers.set('cross-origin-resource-policy', 'cross-origin');
		}
	}
	const body = request.method === 'HEAD' || response.status === 304 || response.status === 416 ? null : response.body;
	return new Response(body, {
		status: response.status,
		headers,
	});
};

export const GET: RequestHandler = proxyMedia;
export const HEAD: RequestHandler = proxyMedia;
