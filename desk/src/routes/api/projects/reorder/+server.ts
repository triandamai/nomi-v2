import { body, invalid, ok } from '$lib/server/api';
import { reorderProjects } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request }) => {
	const raw = await body(request);
	const ids = Array.isArray(raw.ids) ? raw.ids.map(Number).filter((n) => Number.isInteger(n) && n > 0) : [];
	if (!ids.length) return invalid({ ids: 'Provide project ids.' });
	await reorderProjects(ids);
	return ok();
};
