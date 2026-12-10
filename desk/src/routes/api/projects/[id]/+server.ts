import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me, ok } from '$lib/server/api';
import { deleteProject, updateProject } from '$lib/server/projects-repo';
import { parseProjectPatch } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const id = idParam(params.id);
	const parsed = parseProjectPatch(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const updated = await updateProject(id, parsed.data, me(locals));
	if (!updated) error(404, { message: 'Project not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params, locals }) => {
	const id = idParam(params.id);
	const deleted = await deleteProject(id, me(locals));
	if (!deleted) error(404, { message: 'Project not found.' });
	return ok();
};
