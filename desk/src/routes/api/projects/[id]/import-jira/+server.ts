import { json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { importJiraCsvToProject } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, request, locals }) => {
	const projectId = idParam(params.id);
	const raw = await body(request);
	const csv = typeof raw.csv === 'string' ? raw.csv : '';
	if (!csv.trim()) return invalid({ csv: 'Paste a Jira CSV export first.' });
	const result = await importJiraCsvToProject(projectId, csv, me(locals));
	return json(result);
};
