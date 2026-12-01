import { error } from '@sveltejs/kit';
import { body, idParam, invalid, me, ok } from '$lib/server/api';
import { deleteIdea, toggleVote, updateIdea } from '$lib/server/repo';
import { parseIdea } from '$lib/server/validate';
import type { RequestHandler } from './$types';

export const PUT: RequestHandler = async ({ params, request }) => {
	const r = parseIdea(await body(request));
	if (!r.ok) return invalid(r.errors);
	const i = await updateIdea(idParam(params.id), r.value);
	if (!i) error(404, { message: 'This idea was deleted.' });
	return ok(i);
};

/** +1 or take it back. */
export const POST: RequestHandler = async ({ params, locals }) => {
	const member = me(locals);
	if (!member) error(400, { message: 'Your account isn’t linked to a team member yet. Ask an admin.' });
	const i = await toggleVote(idParam(params.id), member);
	if (!i) error(404, { message: 'This idea was deleted.' });
	return ok(i);
};

export const DELETE: RequestHandler = async ({ params }) => {
	await deleteIdea(idParam(params.id));
	return ok();
};
