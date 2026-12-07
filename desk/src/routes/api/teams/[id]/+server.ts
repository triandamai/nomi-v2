import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me, ok } from '$lib/server/api';
import { deleteTeam, updateTeam } from '$lib/server/projects-repo';
import { parseTeamPatch } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request }) => {
	const id = idParam(params.id);
	const parsed = parseTeamPatch(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const updated = await updateTeam(id, parsed.data);
	if (!updated) error(404, { message: 'Team not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params, locals }) => {
	const deleted = await deleteTeam(idParam(params.id), me(locals));
	if (!deleted) error(404, { message: 'Team not found.' });
	return ok();
};
