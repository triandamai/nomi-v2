import { error, json } from '@sveltejs/kit';
import { countPushSubscriptions, getVapidPublicKey, isPushConfigured } from '$lib/server/push';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const user = locals.user;
	if (!user) error(401, { message: 'Sign in required.' });
	return json({
		configured: isPushConfigured(),
		vapidPublicKey: getVapidPublicKey(),
		subscribedCount: await countPushSubscriptions(user.id),
	});
};
