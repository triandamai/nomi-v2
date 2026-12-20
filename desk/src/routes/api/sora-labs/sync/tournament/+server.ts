import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { upsertSoraTournament } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const payload = await body(request);
	const tourPayload =
		payload.tournament && typeof payload.tournament === 'object' && !Array.isArray(payload.tournament)
			? (payload.tournament as Record<string, unknown>)
			: payload;
	const result = await upsertSoraTournament(tourPayload, locals.user.id);
	return json({ ok: true, ...result });
};
