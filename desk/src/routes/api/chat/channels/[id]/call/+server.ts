import { error, json } from '@sveltejs/kit';
import { idParam, me } from '$lib/server/api';
import { liveCallIn } from '$lib/server/calls-read';
import { CallError, startCall, startCallReaper } from '$lib/server/calls';
import { ChatError, ensureChannelAccess } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

function member(locals: App.Locals): number {
	const id = me(locals);
	if (!id) error(403, { message: 'This account has no team profile, so it can’t join calls.' });
	return id;
}

function fail(e: unknown): never {
	if (e instanceof ChatError) error(e.status, { message: e.message });
	if (e instanceof CallError) error(e.status, { message: e.message });
	throw e;
}

export const GET: RequestHandler = async ({ params, locals }) => {
	const channelId = idParam(params.id);
	try {
		await ensureChannelAccess(channelId, member(locals));
		return json({ call: await liveCallIn(channelId) });
	} catch (e) {
		fail(e);
	}
};

export const POST: RequestHandler = async ({ params, locals }) => {
	startCallReaper();
	try {
		return json({ call: await startCall(idParam(params.id), member(locals)) });
	} catch (e) {
		fail(e);
	}
};
