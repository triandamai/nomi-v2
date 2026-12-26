import { isRedirect, json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import { readApiError } from '$lib/server/apiError';
import { humanBrandKitError } from '../../brandKits';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const body = await event.request.text();
	try {
		const response = await apiFetch(event, `/api/orgs/${encodeURIComponent(event.params.id)}/brand-kits/read-site`, { method: 'POST', body });
		if (response.ok) return json(await response.json());
		const { status, message } = await readApiError(response);
		return json({ message: humanBrandKitError(status, message) }, { status });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return json({ message: humanBrandKitError(503) }, { status: 503 });
	}
};
