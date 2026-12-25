import { m } from '$lib/paraglide/messages';
import * as chat from '$lib/server/chat';
import { isWorking } from '$lib/adapters/shell';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('app:shell');
	const [{ sessions, status, projects }, models] = await Promise.all([chat.chatsPage(event), chat.modelOptions(event)]);
	if (!sessions) return { v4: true, title: m.chats_title(), meta: undefined, sessions: null, status, failedAt: new Date().toISOString(), projects, models };
	const listed = sessions.filter((session) => !session.project_id || session.last_message);
	const working = listed.filter(isWorking).length;
	const count = listed.length;
	return { v4: true, title: m.chats_title(), meta: working ? m.chats_meta_working({ count, working }) : m.chats_meta({ count }), sessions, status, failedAt: null, projects, models };
};
