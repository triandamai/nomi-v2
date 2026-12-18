import { isRedirect } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	try {
		const response = await apiFetch(
			event,
			`/api/orgs/${encodeURIComponent(event.params.id)}/brand-kits/${encodeURIComponent(event.params.kitId)}/logo/${encodeURIComponent(event.params.file)}`,
		);
		if (!response.ok) {
			return new Response(null, { status: response.status });
		}
		const bytes = await response.arrayBuffer();
		return new Response(bytes, {
			status: 200,
			headers: {
				'Content-Type': response.headers.get('content-type') ?? 'application/octet-stream',
				'Cache-Control': response.headers.get('cache-control') ?? 'private, max-age=86400',
			},
		});
	} catch (error) {
		if (isRedirect(error)) throw error;
		return new Response(null, { status: 503 });
	}
};
