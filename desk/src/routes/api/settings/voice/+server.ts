import { actorName, body, invalid, me, ok, requireAdmin } from '$lib/server/api';
import { log, updateSettings } from '$lib/server/repo';
import type { RequestHandler } from './$types';

/** The team voice Nomi writes in (admins). An empty value goes back to the default. */
export const PUT: RequestHandler = async ({ request, locals }) => {
	requireAdmin(locals);
	const { voice } = await body(request);
	if (typeof voice !== 'string' || voice.length > 4000) return invalid({ voice: 'Keep it under 4,000 characters.' });
	await updateSettings({ voice: voice.trim() });
	await log(me(locals), `${actorName(locals)} updated the team voice`, '/channels');
	return ok();
};
