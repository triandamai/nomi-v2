import { json } from '@sveltejs/kit';
import { getSoraHealth } from '$lib/server/sora-labs-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async () => {
	const health = await getSoraHealth();
	return json(health);
};
