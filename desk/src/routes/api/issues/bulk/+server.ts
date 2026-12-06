import { json } from '@sveltejs/kit';
import { body, invalid, me } from '$lib/server/api';
import { bulkUpdateIssues } from '$lib/server/projects-repo';
import { parseIssueBulk } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	const parsed = parseIssueBulk(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	const updated = await bulkUpdateIssues(parsed.data, me(locals));
	return json({ ok: true, updated });
};
