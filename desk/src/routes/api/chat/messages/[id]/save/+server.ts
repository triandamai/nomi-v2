import { error, json } from '@sveltejs/kit';
import { idParam, me } from '$lib/server/api';
import { ChatError, toggleSavedMessage } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, params }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const messageId = idParam(params.id);
	try {
		const saved = await toggleSavedMessage(messageId, memberId);
		return json({ saved });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
