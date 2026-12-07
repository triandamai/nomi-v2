import { json } from '@sveltejs/kit';
import { body, invalid, me } from '$lib/server/api';
import { createTeam, loadProjectsWorkspace } from '$lib/server/projects-repo';
import { parseTeamCreate } from '$lib/server/projects-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const u = locals.user!;
	const pm = await loadProjectsWorkspace(u.id, u.memberId, u.role === 'admin');
	return json({ teams: pm.teams });
};

export const POST: RequestHandler = async ({ request, locals }) => {
	const parsed = parseTeamCreate(await body(request));
	if (!parsed.ok) return invalid(parsed.errors);
	try {
		const team = await createTeam(parsed.data, me(locals));
		return json(team, { status: 201 });
	} catch (e: any) {
		if (e?.code === '23505') return invalid({ name: 'A team with that name already exists.' });
		throw e;
	}
};
