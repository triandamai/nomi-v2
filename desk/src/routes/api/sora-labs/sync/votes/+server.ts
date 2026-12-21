import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { importSoraVotes } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const payload = await body(request);
	const rawVotes = Array.isArray(payload.events)
		? payload.events
		: Array.isArray(payload.votes)
			? payload.votes
			: [];
	const events = rawVotes.filter(
		(entry): entry is Record<string, unknown> => Boolean(entry) && typeof entry === 'object' && !Array.isArray(entry),
	);
	const result = await importSoraVotes(events, locals.user);
	return json({ ok: true, ...result });
};
