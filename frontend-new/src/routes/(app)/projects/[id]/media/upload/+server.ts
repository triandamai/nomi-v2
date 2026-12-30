import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const headers = new Headers({
		'content-type': event.request.headers.get('content-type') ?? 'application/octet-stream',
	});
	const fileName = event.request.headers.get('x-file-name');
	if (fileName) headers.set('x-file-name', fileName);
	const folderPath = event.request.headers.get('x-folder-path');
	if (folderPath) headers.set('x-folder-path', folderPath);
	const body = await event.request.arrayBuffer();
	const response = await apiFetch(
		event,
		`/api/projects/${encodeURIComponent(event.params.id)}/media/upload`,
		{ method: 'POST', headers, body },
		{ signedOut: 'return' },
	);
	return new Response(response.body, {
		status: response.status,
		headers: { 'content-type': response.headers.get('content-type') ?? 'application/json' },
	});
};
