import { json } from '@sveltejs/kit';
import { body, idParam, invalid } from '$lib/server/api';
import { createSprint } from '$lib/server/projects-repo';
import { parseSprint } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request }) => {
	const projectId = idParam(params.id);
	const parsed = parseSprint(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	return json(await createSprint(projectId, parsed.data), { status: 201 });
};
