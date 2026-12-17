import { m } from '$lib/paraglide/messages';
import type { ProjectKind, SessionSummary } from '$lib/adapters/api';
import { chatHref, crewOf } from '$lib/adapters/shell';
import { CREW, type CrewId } from '$lib/ds/agents/crew';
import { clock, dayKey, dayLabel, elapsedLabel } from './dates';
import { pinnedFirst, searchChats } from './sessionOrder';

export type ChatListFilter = 'all' | 'working' | 'project' | 'pinned';
export type ChatListProject = { id: string; name: string; kind: ProjectKind };
export type ChatListRow = {
	id: string;
	href: string;
	title: string;
	line: string;
	time: string;
	pinned: boolean;
	agent?: CrewId;
	working?: string;
	project?: { name: string; kind: ProjectKind; href: string };
	own: boolean;
};
export type ChatListGroup = { key: 'working' | 'pinned' | 'today' | 'week' | 'earlier'; label: string; rows: ChatListRow[] };
export type ChatListOptions = { now: Date; timeZone?: string; language: string; query: string; filter: ChatListFilter; projects: ChatListProject[]; gone?: Set<string> };

const DAY = 86_400_000;

const isPinned = (session: SessionSummary) => Boolean(session.pinned || session.pinned_at);
export const isWorking = (session: SessionSummary) => (session.working_agent !== undefined ? Boolean(session.working_agent) : Boolean(session.agent_active));
const inProject = (session: SessionSummary) => Boolean(session.project_id || session.in_project_id);
const nameOf = (crew: CrewId | undefined) => CREW.find((member) => member.id === crew)?.name;

function oneLine(text: string | undefined): string {
	return (text ?? '').replace(/^🧠\s*/, '').replace(/\s+/g, ' ').trim();
}

export function chatList(sessions: SessionSummary[], options: ChatListOptions): { groups: ChatListGroup[]; counts: Record<ChatListFilter, number> } {
	const listed = sessions.filter((session) => !options.gone?.has(session.id) && (!session.project_id || session.last_message));
	const found = pinnedFirst(searchChats(listed, options.query));
	const counts = { all: found.length, working: found.filter(isWorking).length, project: found.filter(inProject).length, pinned: found.filter(isPinned).length };
	const shown = found.filter((session) => (options.filter === 'working' ? isWorking(session) : options.filter === 'project' ? inProject(session) : options.filter === 'pinned' ? isPinned(session) : true));
	const today = dayKey(options.now, options.timeZone);
	const startOfToday = new Date(`${today}T00:00:00Z`).getTime();

	const row = (session: SessionSummary): ChatListRow => {
		const at = session.last_message?.created_at ?? session.updated_at;
		const author = session.last_message?.agent_type ? crewOf(session.last_message.agent_type) : undefined;
		const working = isWorking(session);
		const worker = session.working_agent ? crewOf(session.working_agent) : undefined;
		const agent = working ? worker : (author ?? (session.agents?.length ? crewOf(session.agents[session.agents.length - 1]) : 'nomi'));
		const text = oneLine(session.last_message?.content);
		const name = nameOf(author);
		const projectId = session.project_id ?? session.in_project_id;
		const project = options.projects.find((one) => one.id === projectId);
		const who = nameOf(worker) ?? m.chats_the_crew();
		const subCount = session.sub_session_count ?? 0;
		const subPrefix = subCount > 0 ? `${subCount} ${subCount === 1 ? 'sub-chat' : 'sub-chats'}` : '';
		const baseLine = name && text ? m.chats_line_from({ agent: name, line: text }) : text;
		const line = subPrefix ? (baseLine ? `${subPrefix} · ${baseLine}` : subPrefix) : baseLine;
		return {
			id: session.id,
			href: chatHref(session),
			title: session.title?.trim() || m.recents_untitled(),
			line,
			time: working ? m.chats_now() : dayKey(at, options.timeZone) === today ? clock(at, options.timeZone) : dayLabel(at, options.language, options.now, options.timeZone),
			pinned: isPinned(session),
			...(agent && { agent }),
			...(working && {
				working: session.working_since ? m.chats_is_working({ agent: who, time: elapsedLabel(options.now.getTime() - new Date(session.working_since).getTime()) }) : m.chats_is_working_untimed({ agent: who }),
			}),
			...(project && { project: { name: project.name, kind: project.kind, href: `/projects/${project.id}` } }),
			own: Boolean(session.project_id),
		};
	};

	const keyOf = (session: SessionSummary): ChatListGroup['key'] => {
		if (isWorking(session)) return 'working';
		if (isPinned(session)) return 'pinned';
		const at = session.last_message?.created_at ?? session.updated_at;
		if (dayKey(at, options.timeZone) === today) return 'today';
		return new Date(`${dayKey(at, options.timeZone)}T00:00:00Z`).getTime() >= startOfToday - 7 * DAY ? 'week' : 'earlier';
	};
	const labels: Record<ChatListGroup['key'], () => string> = {
		working: m.chats_group_working,
		pinned: m.chats_pinned,
		today: m.chats_group_today,
		week: m.chats_group_week,
		earlier: m.chats_group_earlier,
	};
	const groups = (['working', 'pinned', 'today', 'week', 'earlier'] as const)
		.map((key) => ({ key, label: labels[key](), rows: shown.filter((session) => keyOf(session) === key).map(row) }))
		.filter((group) => group.rows.length > 0);
	return { groups, counts };
}
