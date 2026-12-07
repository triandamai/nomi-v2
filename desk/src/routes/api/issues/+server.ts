import { json } from '@sveltejs/kit';
import { body, invalid, me } from '$lib/server/api';
import { createIssue, loadProjectsWorkspace } from '$lib/server/projects-repo';
import { parseIssueCreate } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const u = locals.user!;
	const data = await loadProjectsWorkspace(u.id, u.memberId, u.role === 'admin');
	return json({ issues: data.issues });
};

export const POST: RequestHandler = async ({ request, locals }) => {
	const parsed = parseIssueCreate(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const issue = await createIssue(parsed.data, me(locals));
	return json(issue, { status: 201 });
};
