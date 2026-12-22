import { apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request, cookies, fetch, url }) => {
	const origin = request.headers.get('origin');
	if (origin && origin !== url.origin) return new Response(null, { status: 403 });
	const accessToken = cookies.get('access_token');
	if (!accessToken) return new Response(null, { status: 401 });
	const headers: Record<string, string> = {
		authorization: `Bearer ${accessToken}`,
		'content-type': request.headers.get('content-type') ?? 'application/octet-stream',
	};
	const fileName = request.headers.get('x-file-name');
	if (fileName) headers['x-file-name'] = fileName;
	const folderPath = request.headers.get('x-folder-path');
	if (folderPath) headers['x-folder-path'] = folderPath;
	const response = await fetch(apiUrl(`/api/projects/${encodeURIComponent(params.id)}/media/upload`), {
		method: 'POST',
		headers,
		body: request.body,
		duplex: 'half',
	} as RequestInit);
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};
