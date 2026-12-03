import type { RenderedMessage } from '$lib/adapters/api';
import { m } from '$lib/paraglide/messages';
import { clock } from './dates';

// A project the crew starts from a chat (Flow / Chat — Open the project you asked for): its card,
// the chat's shortcut to it in the top bar, and when the card opens the project by itself.

export type ProjectType = 'web' | 'presentation' | 'video';
export type MadeProject = { id: string; name: string; type: ProjectType; href: string };

type Block = { kind?: unknown; project_id?: unknown; name?: unknown; project_type?: unknown };

export const projectTypeOf = (raw: unknown): ProjectType => (raw === 'presentation' || raw === 'video' ? raw : 'web');
export const projectHref = (id: string) => `/projects/${encodeURIComponent(id)}`;

const TYPE_NAME: Record<ProjectType, () => string> = { web: m.project_type_web, presentation: m.project_type_presentation, video: m.project_type_video };
export const projectTypeName = (type: ProjectType) => TYPE_NAME[type]();

/** "web app · Rena is planning it" while it's new, then "video · started 03:21". */
export function projectLine(type: ProjectType, fresh: boolean, startedAt: string, timeZone?: string): string {
	const now = type === 'web' ? m.project_card_planning({ agent: 'Rena' }) : m.project_card_making({ agent: 'Sora' });
	return `${projectTypeName(type)} · ${fresh ? now : m.project_card_started({ time: clock(startedAt, timeZone) })}`;
}

const projectsIn = (message: RenderedMessage) => ((message.content_blocks ?? []) as Block[]).filter((block) => block.kind === 'project_link' && typeof block.project_id === 'string');

/** The chat's newest project, for its shortcut in the top bar. */
export function latestProject(messages: RenderedMessage[]): MadeProject | null {
	for (const message of [...messages].reverse()) {
		const block = projectsIn(message).at(-1);
		if (block) return { id: String(block.project_id), name: String(block.name ?? ''), type: projectTypeOf(block.project_type), href: projectHref(String(block.project_id)) };
	}
	return null;
}

/**
 * The project a reply's card should open by itself: only a card that arrived while the person
 * was here (not one the page loaded with), and only once.
 */
export function opensByItself(message: RenderedMessage, loaded: Set<string>, handled: Set<string>): string | null {
	if (message.sender !== 'assistant' || loaded.has(message.id) || handled.has(message.id)) return null;
	const block = projectsIn(message).at(-1);
	return block ? String(block.project_id) : null;
}
