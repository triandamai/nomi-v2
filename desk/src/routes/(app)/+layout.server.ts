import type { ChatOverview } from '$lib/domain/types';
import { loadChatOverview } from '$lib/server/chat-repo';
import { loadProjectsWorkspace } from '$lib/server/projects-repo';
import { loadWorkspace } from '$lib/server/repo';
import type { LayoutServerLoad } from './$types';

const EMPTY_CHAT: ChatOverview = { channels: [], totalUnread: 0, totalMentions: 0, onlineMemberIds: [], calls: [], callsEnabled: false, recentPreview: [] };

export const load: LayoutServerLoad = async ({ locals, depends }) => {
	depends('desk:workspace');
	const user = locals.user!;
	const [ws, pm, chat] = await Promise.all([
		loadWorkspace(),
		loadProjectsWorkspace(user.id, user.memberId, user.role === 'admin'),
		user.memberId ? loadChatOverview(user.memberId) : Promise.resolve(EMPTY_CHAT),
	]);
	return { ws, pm, chat, user };
};
