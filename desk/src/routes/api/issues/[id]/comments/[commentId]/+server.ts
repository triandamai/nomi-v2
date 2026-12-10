import { error, json } from '@sveltejs/kit';
import { body, idParam, invalid, me, ok } from '$lib/server/api';
import { deleteIssueComment, toggleCommentReaction } from '$lib/server/projects-repo';
import type { RequestHandler } from './$types';

export const PATCH: RequestHandler = async ({ params, request, locals }) => {
	const commentId = idParam(params.commentId);
	const raw = await body(request);
	const emoji = typeof raw.emoji === 'string' ? raw.emoji.trim().slice(0, 12) : '';
	const memberId = me(locals);
	if (!emoji || !memberId) return invalid({ emoji: 'Choose an emoji.' });
	const updated = await toggleCommentReaction(commentId, emoji, memberId);
	if (!updated) error(404, { message: 'Comment not found.' });
	return json(updated);
};

export const DELETE: RequestHandler = async ({ params }) => {
	const deleted = await deleteIssueComment(idParam(params.commentId));
	if (!deleted) error(404, { message: 'Comment not found.' });
	return ok();
};
