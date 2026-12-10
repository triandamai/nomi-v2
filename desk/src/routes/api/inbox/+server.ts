import { json } from '@sveltejs/kit';
import { me } from '$lib/server/api';
import { loadProjectsWorkspace, markAllNotificationsRead } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const u = locals.user!;
	const data = await loadProjectsWorkspace(u.id, u.memberId, u.role === 'admin');
	return json({ notifications: data.notifications });
};

export const PATCH: RequestHandler = async ({ locals }) => {
	const memberId = me(locals);
	if (!memberId) return json({ ok: true, count: 0 });
	const count = await markAllNotificationsRead(memberId);
	return json({ ok: true, count });
};
