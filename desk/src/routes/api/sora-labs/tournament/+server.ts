import { error, json } from '@sveltejs/kit';
import { getSoraTournament } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const tournament = await getSoraTournament();
	return json(tournament);
};
