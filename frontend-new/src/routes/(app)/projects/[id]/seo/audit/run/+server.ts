import { json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = await event.request.json().catch(() => ({}));
	const response = await apiFetch(event, `/api/projects/${encodeURIComponent(event.params.id)}/seo/audit/run`, {
		method: 'POST',
		body: JSON.stringify(body),
	});
	if (!response.ok) {
		const text = (await response.text()).trim();
		return json({ error: text || 'Could not run SEO audit.' }, { status: response.status });
	}
	return json(await response.json());
};
