import { json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { createIssueComment, listIssueComments } from '$lib/server/projects-repo';
import { parseComment } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params }) => {
	return json({ comments: await listIssueComments(idParam(params.id)) });
};

export const POST: RequestHandler = async ({ params, request, locals }) => {
	const issueId = idParam(params.id);
	const parsed = parseComment(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const comment = await createIssueComment(issueId, parsed.data.body, me(locals));
	return json(comment, { status: 201 });
};
