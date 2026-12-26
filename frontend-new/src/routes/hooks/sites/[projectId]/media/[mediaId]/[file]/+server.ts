import { apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

const UUID = /^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$/;

export const GET: RequestHandler = async ({ params, fetch }) => {
	if (!UUID.test(params.projectId) || !UUID.test(params.mediaId)) {
		return new Response(null, { status: 404 });
	}
	const response = await fetch(
		apiUrl(`/api/hooks/sites/${params.projectId}/media/${params.mediaId}/${encodeURIComponent(params.file)}`),
	);
	if (!response.ok) return new Response(null, { status: response.status });
	return new Response(response.body, {
		status: 200,
		headers: {
			'content-type': response.headers.get('content-type') ?? 'application/octet-stream',
			'cache-control': response.headers.get('cache-control') ?? 'public, max-age=31536000, immutable',
			'x-content-type-options': 'nosniff',
		},
	});
};
