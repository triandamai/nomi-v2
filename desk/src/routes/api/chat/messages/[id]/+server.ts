import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me } from '$lib/server/api';
import { ChatError, deleteMessage, getMessageById, updateMessage } from '$lib/server/chat-repo';
import { updateMessageSchema, zodErrors } from '$lib/server/chat-validate';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const messageId = idParam(params.id);
	try {
		const message = await getMessageById(messageId, memberId);
		if (!message) error(404, { message: 'Message not found.' });
		return json({ message });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};

export const PATCH: RequestHandler = async ({ locals, params, request }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const messageId = idParam(params.id);
	const parsed = updateMessageSchema.safeParse(await body(request));
	if (!parsed.success) return invalid(zodErrors(parsed.error));
	try {
		const message = await updateMessage(messageId, memberId, locals.user?.role === 'admin', parsed.data);
		return json({ message });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};

export const DELETE: RequestHandler = async ({ locals, params }) => {
	const memberId = me(locals);
	if (!memberId) error(401, { message: 'Sign in required.' });
	const messageId = idParam(params.id);
	try {
		await deleteMessage(messageId, memberId, locals.user?.role === 'admin');
		return json({ ok: true });
	} catch (e) {
		if (e instanceof ChatError) error(e.status, { message: e.message });
		throw e;
	}
};
