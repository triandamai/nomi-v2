import { error, json } from '@sveltejs/kit';
import { getSoraLeaderboard } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, url }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	const rawScope = url.searchParams.get('scope');
	const scope = rawScope === 'human_expert' || rawScope === 'ai_judge' ? rawScope : 'all';
	const lb = await getSoraLeaderboard(scope);
	return json(lb);
};
