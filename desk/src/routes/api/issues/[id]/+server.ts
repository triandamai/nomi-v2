import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me, ok } from '$lib/server/api';
import { deleteIssue, getIssueById, listIssueComments, updateIssue } from '$lib/server/projects-repo';
import { parseIssuePatch } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params }) => {
	const id = idParam(params.id);
	const issue = await getIssueById(id);
	if (!issue) error(404, { message: 'Issue not found.' });
	const comments = await listIssueComments(id);
	return json({ issue, comments });
};

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const id = idParam(params.id);
	const parsed = parseIssuePatch(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const updated = await updateIssue(id, parsed.data, me(locals));
	if (!updated) error(404, { message: 'Issue not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params, locals }) => {
	const id = idParam(params.id);
	const deleted = await deleteIssue(id, me(locals));
	if (!deleted) error(404, { message: 'Issue not found.' });
	return ok();
};
