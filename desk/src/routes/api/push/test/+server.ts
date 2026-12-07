import { error, json } from '@sveltejs/kit';
import { sendTestPush } from '$lib/server/push';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals }) => {
	const user = locals.user;
	if (!user) error(401, { message: 'Sign in required.' });
	const res = await sendTestPush(user.id);
	return json(res);
};
