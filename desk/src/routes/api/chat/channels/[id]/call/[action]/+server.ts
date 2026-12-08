import { error, json } from '@sveltejs/kit';
import { idParam, me } from '$lib/server/api';
import { heartbeatCall, joinCall, leaveCall, startCallReaper } from '$lib/server/calls';
import { ChatError } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ params, locals }) => {
	const memberId = me(locals);
	if (!memberId) error(403, { message: 'This account has no team profile, so it can’t join calls.' });
	const channelId = idParam(params.id);
	startCallReaper();
	try {
		if (params.action === 'join') return json({ call: await joinCall(channelId, memberId) });
		if (params.action === 'heartbeat') return json({ call: await heartbeatCall(channelId, memberId) });
		if (params.action === 'leave') {
			await leaveCall(channelId, memberId);
			return new Response(null, { status: 204 });
		}
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
	error(404, { message: 'Unknown call action.' });
};
