import { error } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import type { ApiEvent } from './api';
import * as chat from './chat';
import { loadGenUiSources } from './genUiSources';

/**
 * A chat as its page shows it: its newest page of messages (rendered), its name, pin and project
 * (from the chats list: there's no single-chat endpoint), the projects it can move to, and its
 * model and thinking level. A chat that's gone, or someone else's, is a 404 (the backend answers
 * both alike). Used by a chat's page and by a project's workspace, whose chat it is.
 */
export async function loadChatPage(event: ApiEvent & { depends: (...deps: `${string}:${string}`[]) => void; url?: URL }, id: string) {
	event.depends('chat:page');
	const modelsReady = chat.modelOptions(event).catch(() => ({ groups: [], current: null }));
	const [page, session, moveTargets, thinking, model, activeAgent, genUi] = await Promise.all([
		chat.messagePage(event, id),
		chat.findSession(event, id),
		chat.moveTargets(event),
		chat.thinkingLevel(event, id),
		chat.sessionModel(event, id),
		chat.agentStatus(event, id),
		loadGenUiSources(event),
	]);
	if (!page.messages) {
		if (page.status === 404 || page.status === 403) error(404, { message: m.chat_missing_title() });
		error(page.status >= 500 ? 503 : page.status, { message: m.error_title() });
	}
	const title = session?.title?.trim() || m.recents_untitled();
	const project = moveTargets.find((target) => target.id === session?.in_project_id);
	const meta = project?.name ?? `chat_${id.replace(/-/g, '').slice(0, 6)}`;
	const agentStatus = activeAgent.ok ? activeAgent.data : null;
	const isSupportParent = session?.chat_type === 'support_parent';
	const subSessions = isSupportParent ? ((await chat.listSubSessions(event, id))?.sessions ?? []) : [];
	return {
		title,
		meta,
		chat: {
			id,
			title,
			meta,
			pinned: session?.pinned ?? false,
			inProjectId: session?.in_project_id ?? null,
			chatType: session?.chat_type ?? null,
			parentSessionId: session?.parent_session_id ?? null,
			parentTitle: session?.parent_title ?? null,
			externalRefId: session?.external_ref_id ?? null,
			subSessionCount: session?.sub_session_count ?? subSessions.length,
		},
		subSessions,
		messages: page.messages,
		hasOlder: page.hasOlder,
		projects: moveTargets,
		thinking,
		models: { groups: [], current: null } as Awaited<typeof modelsReady>,
		modelsReady,
		model,
		agentStatus,
		genUiEnabled: Boolean(genUi?.selected_id),
		fromSupport:
			session?.channel === 'support' ||
			session?.chat_type === 'support_sub' ||
			session?.chat_type === 'support_parent' ||
			event.url?.searchParams.get('from') === 'support',
	};
}

export type ChatPageData = Awaited<ReturnType<typeof loadChatPage>>;
