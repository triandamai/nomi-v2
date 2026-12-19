import { error, json } from '@sveltejs/kit';
import { getSoraDeck } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const mode = url.searchParams.get('mode') ?? 'golden10';
	const pool = url.searchParams.get('pool') ?? undefined;
	const vertical = url.searchParams.get('vertical') ?? undefined;
	const reset = url.searchParams.get('reset') === '1' || url.searchParams.get('reset') === 'true';

	const deck = await getSoraDeck({ mode, pool, vertical, reset, user: locals.user });
	return json(deck);
};
