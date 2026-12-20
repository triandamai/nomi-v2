import { error, json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	if (!locals.user) error(401, { message: 'Sign in required.' });
	return json({ generations: [], latest_id: null, capture_dirs: [] });
};
