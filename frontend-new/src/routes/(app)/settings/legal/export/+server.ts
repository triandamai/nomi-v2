import { error } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

/** "Download my data": the person's ready export from the backend, as the zip it named. */
export const GET: RequestHandler = async (event) => {
	const response = await apiFetch(event, '/api/account/export/download', undefined, { file: true });
	if (!response.ok) error(response.status === 404 ? 404 : 502, { message: 'export_unavailable' });
	return new Response(response.body, {
		status: 200,
		headers: {
			'content-type': response.headers.get('content-type') ?? 'application/zip',
			'content-disposition': response.headers.get('content-disposition') ?? 'attachment; filename="nomi-data.zip"',
			'cache-control': 'no-store',
		},
	});
};
