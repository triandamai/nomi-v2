import { error, json } from '@sveltejs/kit';
import { body, idParam, me } from '$lib/server/api';
import { addChannelMembers, ChatError, removeChannelMember } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	const raw = await body(request);
	const ids = Array.isArray(raw.memberIds) ? raw.memberIds.map(Number).filter((n) => Number.isInteger(n) && n > 0) : [memberId];
	try {
		await addChannelMembers(channelId, ids, memberId);
		return json({ ok: true });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};

export const DELETE: RequestHandler = async ({ locals, params, url }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	const target = Number(url.searchParams.get('memberId') ?? memberId);
	try {
		await removeChannelMember(channelId, target, memberId);
		return json({ ok: true });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
