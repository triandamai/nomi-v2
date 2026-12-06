import { json } from '@sveltejs/kit';
import { body, invalid, me } from '$lib/server/api';
import { createSavedView } from '$lib/server/projects-repo';
import { parseSavedView } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	const parsed = parseSavedView(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const view = await createSavedView(parsed.data, me(locals));
	return json(view, { status: 201 });
};
