import { json } from '@sveltejs/kit';
import { me } from '$lib/server/api';
import { loadChatOverview } from '$lib/server/chat-repo';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	const memberId = me(locals);
	if (!memberId) return json({ channels: [], totalUnread: 0, totalMentions: 0, onlineMemberIds: [], recentPreview: [] });
	return json(await loadChatOverview(memberId));
};
