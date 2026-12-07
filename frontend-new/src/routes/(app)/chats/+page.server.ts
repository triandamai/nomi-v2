import { m } from '$lib/paraglide/messages';
import * as chat from '$lib/server/chat';
import { isWorking } from '$lib/chat/chatList';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:shell');
	const { sessions, status, projects } = await chat.chatsPage(event);
	if (!sessions) return { title: m.chats_title(), meta: undefined, sessions: null, status, failedAt: new Date().toISOString(), projects };
	const listed = sessions.filter((session) => !session.project_id || session.last_message);
	const working = listed.filter(isWorking).length;
	const count = listed.length;
	return { title: m.chats_title(), meta: working ? m.chats_meta_working({ count, working }) : m.chats_meta({ count }), sessions, status, failedAt: null, projects };
};
