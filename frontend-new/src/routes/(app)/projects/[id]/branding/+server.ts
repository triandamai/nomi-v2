import { json } from '@sveltejs/kit';
import { loadProjectBranding, saveProjectBranding } from '$lib/server/workspace';
import type { ProjectSeoInput } from '$lib/adapters/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) => {
	const result = await loadProjectBranding(event, event.params.id);
	if (!result.ok) {
		return json({ error: result.message || 'Could not load branding settings.' }, { status: result.status });
	}
	return json(result.data);
};

export const PUT: RequestHandler = async (event) => {
	const origin = event.request.headers.get('origin');
	if (origin && origin !== event.url.origin) return new Response(null, { status: 403 });
	const body = (await event.request.json().catch(() => null)) as ProjectSeoInput | null;
	if (!body || typeof body !== 'object') {
		return json({ error: 'Invalid branding settings.' }, { status: 400 });
	}
	const result = await saveProjectBranding(event, event.params.id, body);
	if (!result.ok) {
		return json({ error: result.message || 'Could not save branding settings.' }, { status: result.status });
	}
	return json(result.data);
};
