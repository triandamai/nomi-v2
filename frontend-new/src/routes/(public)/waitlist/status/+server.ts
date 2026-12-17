import { json } from '@sveltejs/kit';
import { getPlatformStatus } from '$lib/server/platform';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch }) => {
	const status = await getPlatformStatus(fetch);
	return json(status, { headers: { 'cache-control': 'no-store' } });
};
