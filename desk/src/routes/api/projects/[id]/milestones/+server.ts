import { json } from '@sveltejs/kit';
import { body, idParam, invalid } from '$lib/server/api';
import { createMilestone } from '$lib/server/projects-repo';
import { parseMilestone } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request }) => {
	const projectId = idParam(params.id);
	const parsed = parseMilestone(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	return json(await createMilestone(projectId, parsed.data), { status: 201 });
};
