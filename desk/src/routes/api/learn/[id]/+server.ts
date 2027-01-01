import { error } from '@sveltejs/kit';
import { learnTitle } from '$lib/domain/learn';
import { actorName, body, idParam, invalid, me, ok, requireLearnEditor } from '$lib/server/api';
import { deleteLearnPage, updateLearnPage } from '$lib/server/learn-repo';
import { log } from '$lib/server/repo';
import { parseLearnPatch } from '$lib/server/validate';
import type { RequestHandler } from './$types';

const MISSING = { message: 'This page was deleted.' };

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const user = requireLearnEditor(locals);
	const r = parseLearnPatch(await body(request));
	if (!r.ok) return invalid(r.errors);
	const page = await updateLearnPage(idParam(params.id), r.value, user.id);
	if (page === 'missing') error(404, MISSING);
	if (page === 'conflict') error(409, { message: 'Someone else changed this page.' });
	return ok(page);
};

export const DELETE: RequestHandler = async ({ params, locals }) => {
	requireLearnEditor(locals);
	const page = await deleteLearnPage(idParam(params.id));
	if (page === 'missing') error(404, MISSING);
	if (page === 'has-children') error(409, { message: 'Delete the pages inside this one first.' });
	await log(me(locals), `${actorName(locals)} deleted the Learn page “${learnTitle(page)}”`, '/learn');
	return ok(page);
};
