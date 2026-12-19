import { isRedirect, json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import { readApiError } from '$lib/server/apiError';
import { humanBrandKitError } from '../../brandKits';
import type { RequestHandler } from './$types';

export const PUT: RequestHandler = async (event) => {
	const body = await event.request.text();
	try {
		const response = await apiFetch(
			event,
			`/api/orgs/${encodeURIComponent(event.params.id)}/brand-kits/${encodeURIComponent(event.params.kitId)}`,
			{ method: 'PUT', body },
		);
		if (!response.ok) {
			const apiError = await readApiError(response);
			return json({ message: humanBrandKitError(apiError.status, apiError.message) }, { status: apiError.status });
		}
		const data = await response.json();
		return json(data);
	} catch (error) {
		if (isRedirect(error)) throw error;
		return json({ message: humanBrandKitError(503) }, { status: 503 });
	}
};

export const DELETE: RequestHandler = async (event) => {
	try {
		const response = await apiFetch(
			event,
			`/api/orgs/${encodeURIComponent(event.params.id)}/brand-kits/${encodeURIComponent(event.params.kitId)}`,
			{ method: 'DELETE' },
		);
		if (!response.ok) {
			const apiError = await readApiError(response);
			return json({ message: humanBrandKitError(apiError.status, apiError.message) }, { status: apiError.status });
		}
		return new Response(null, { status: 204 });
	} catch (error) {
		if (isRedirect(error)) throw error;
		return json({ message: humanBrandKitError(503) }, { status: 503 });
	}
};
