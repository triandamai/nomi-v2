import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, ok } from '$lib/server/api';
import { deleteSprint, updateSprint } from '$lib/server/projects-repo';
import { parseSprintPatch } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request }) => {
	const sprintId = idParam(params.sprintId);
	const parsed = parseSprintPatch(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const updated = await updateSprint(sprintId, parsed.data);
	if (!updated) error(404, { message: 'Sprint not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params }) => {
	const okDel = await deleteSprint(idParam(params.sprintId));
	if (!okDel) error(404, { message: 'Sprint not found.' });
	return ok();
};
