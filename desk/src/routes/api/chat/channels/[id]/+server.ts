import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { ChatError, ensureChannelAccess, loadChatOverview, updateChannel } from '$lib/server/chat-repo';
import { updateChannelSchema, zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	try {
		await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
		const ov = await loadChatOverview(memberId);
		const channel = ov.channels.find((c) => c.id === channelId);
		if (!channel) error(404, { message: 'Channel not found.' });
		return json({ channel });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};

export const PATCH: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	const parsed = updateChannelSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	try {
		const channel = await updateChannel(channelId, parsed.data, memberId);
		return json({ channel });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
