import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { ChatError, createMessage, listMessages } from '$lib/server/chat-repo';
import { createMessageSchema, zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params, url }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	const before = url.searchParams.get('before') ? Number(url.searchParams.get('before')) : undefined;
	const after = url.searchParams.get('after') ? Number(url.searchParams.get('after')) : undefined;
	const parentId = url.searchParams.get('parentId') ? Number(url.searchParams.get('parentId')) : undefined;
	const pinnedOnly = url.searchParams.get('pinned') === '1';
	const limit = url.searchParams.get('limit') ? Number(url.searchParams.get('limit')) : undefined;
	try {
		const res = await listMessages(channelId, memberId, { before, after, parentId, pinnedOnly, limit });
		return json(res);
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};

export const POST: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const channelId = idParam(params.id);
	const parsed = createMessageSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	try {
		const message = await createMessage(channelId, memberId, parsed.data);
		return json({ message }, { status: 201 });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
