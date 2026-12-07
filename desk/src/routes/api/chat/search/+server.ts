import { error, json } from '@sveltejs/kit';
import { me } from '$lib/server/api';
import { searchMessages } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, url }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const q = url.searchParams.get('q') ?? '';
	const limit = Number(url.searchParams.get('limit') ?? 30);
	const messages = await searchMessages(memberId, q, Number.isFinite(limit) ? limit : 30);
	return json({ messages });
};
