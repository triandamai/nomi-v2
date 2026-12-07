import { error, json } from '@sveltejs/kit';
import { me } from '$lib/server/api';
import { listSavedMessages } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	return json({ messages: await listSavedMessages(memberId) });
};
