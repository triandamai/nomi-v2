import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { ChatError, toggleReaction } from '$lib/server/chat-repo';
import { toggleReactionSchema, zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const messageId = idParam(params.id);
	const parsed = toggleReactionSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	try {
		const reactions = await toggleReaction(messageId, memberId, parsed.data.emoji);
		return json({ reactions });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
