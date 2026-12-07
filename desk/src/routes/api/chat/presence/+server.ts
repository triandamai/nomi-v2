import { me } from '$lib/server/api';
import { touchPresence } from '$lib/server/chat-events';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals }) => {
	const memberId = me(locals);
	if (memberId) touchPresence(memberId);
	return new Response(null, { status: 204 });
};
