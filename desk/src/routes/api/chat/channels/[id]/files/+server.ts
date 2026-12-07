import { error, json } from '@sveltejs/kit';
import { idParam, me } from '$lib/server/api';
import { ChatError, listChannelFilesAndLinks } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	try {
		return json(await listChannelFilesAndLinks(channelId, memberId));
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
