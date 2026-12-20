import { isRedirect, json } from '@sveltejs/kit';
import { apiFetch } from '$lib/server/api';
import { readApiError } from '$lib/server/apiError';
import { ALLOWED_LOGO_TYPES, BRAND_KIT_LIMITS, humanBrandKitError } from '../../../brandKits';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async (event) => {
	const rawContentType = event.request.headers.get('content-type') ?? '';
	const contentType = rawContentType.split(';')[0]?.trim().toLowerCase() ?? '';
	if (!ALLOWED_LOGO_TYPES.includes(contentType as (typeof ALLOWED_LOGO_TYPES)[number])) {
		return json({ message: 'Choose a PNG, JPEG, WebP, or GIF image.' }, { status: 400 });
	}
	const bytes = await event.request.arrayBuffer();
	if (bytes.byteLength === 0) {
		return json({ message: 'That image file looks empty. Choose another file.' }, { status: 400 });
	}
	if (bytes.byteLength > BRAND_KIT_LIMITS.maxLogoBytes) {
		return json({ message: 'Choose a logo image that is 2 MB or smaller.' }, { status: 413 });
	}
	try {
		const response = await apiFetch(
			event,
			`/api/orgs/${encodeURIComponent(event.params.id)}/brand-kits/${encodeURIComponent(event.params.kitId)}/logo`,
			{
				method: 'POST',
				headers: { 'Content-Type': contentType },
				body: bytes,
			},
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
