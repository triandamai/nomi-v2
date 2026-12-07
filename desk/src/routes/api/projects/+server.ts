import { json } from '@sveltejs/kit';
import { body, invalid, me } from '$lib/server/api';
import { createProject, loadProjectsWorkspace } from '$lib/server/projects-repo';
import { parseProjectCreate } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const u = locals.user!;
	const data = await loadProjectsWorkspace(u.id, u.memberId, u.role === 'admin');
	return json({ projects: data.projects });
};

export const POST: RequestHandler = async ({ request, locals }) => {
	const parsed = parseProjectCreate(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	try {
		const project = await createProject(parsed.data, me(locals));
		return json(project, { status: 201 });
	} catch (e: any) {
		if (e?.code === '23505') return invalid({ key: `Project key ${parsed.data.key} already exists.` });
		throw e;
	}
};
