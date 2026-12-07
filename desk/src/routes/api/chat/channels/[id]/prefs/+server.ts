import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { ChatError, markChannelRead, updateChannelPrefs } from '$lib/server/chat-repo';
import { channelPrefsSchema, zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	const raw = await body(request);

	try {
		if (raw.markRead === true) {
			const upTo = typeof raw.lastReadMessageId === 'number' ? raw.lastReadMessageId : undefined;
			const lastReadMessageId = await markChannelRead(channelId, memberId, upTo);
			return json({ ok: true, lastReadMessageId });
		}
		const parsed = channelPrefsSchema.safeParse(raw);
		if (!parsed.success) return invalid(zodErrors(parsed.error));
		await updateChannelPrefs(channelId, memberId, parsed.data);
		return json({ ok: true });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
