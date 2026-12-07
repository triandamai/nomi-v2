import { body, me } from '$lib/server/api';
import { publishChatEvent, touchPresence } from '$lib/server/chat-events';
import { ensureChannelAccess } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, request }) => {
	const memberId = me(locals);
	if (!memberId) return new Response(null, { status: 401 });
	const raw = await body(request);
	const channelId = Number(raw.channelId);
	const parentId = raw.parentId ? Number(raw.parentId) : null;
	if (!Number.isInteger(channelId) || channelId <= 0) return new Response(null, { status: 400 });

	touchPresence(memberId);
	try {
		await ensureChannelAccess(channelId, memberId);
		await publishChatEvent({ type: 'typing', channelId, parentId, memberId });
	} catch {
		return new Response(null, { status: 403 });
	}
	return new Response(null, { status: 204 });
};
