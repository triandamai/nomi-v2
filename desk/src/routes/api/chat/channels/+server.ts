import { error, json } from '@sveltejs/kit';
import { body, invalid, me } from '$lib/server/api';
import { ChatError, createChannel, loadChatOverview } from '$lib/server/chat-repo';
import { createChannelSchema, zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const ov = await loadChatOverview(memberId);
	return json({ channels: ov.channels });
};

export const POST: RequestHandler = async ({ locals, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const parsed = createChannelSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	try {
		const channel = await createChannel(parsed.data, memberId);
		return json({ channel }, { status: 201 });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
