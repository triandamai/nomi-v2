import { withoutFrontmatter, type LibrarySkill, type OpenSkill, type OwnSkill } from '$lib/settings/skills';
import { renderMarkdown } from './markdown';
import type { ApiEvent } from './api';
import { read, send } from './connections';

const MINE = '/api/agents/everyone/skills';
const LIBRARY = '/api/skills/library';
const one = (id: string) => `${MINE}/${encodeURIComponent(id)}`;
const seed = (slug: string) => `${LIBRARY}/${encodeURIComponent(slug)}`;

export async function loadSkills(event: ApiEvent): Promise<{ mine: OwnSkill[]; library: LibrarySkill[] } | null> {
	const [mine, library] = await Promise.all([read<{ mine: OwnSkill[] }>(event, MINE), read<LibrarySkill[]>(event, LIBRARY)]);
	return mine && library ? { mine: mine.mine, library } : null;
}

export async function openSkill(event: ApiEvent, asked: { id: string | null; slug: string | null }): Promise<OpenSkill | null> {
	if (!asked.id && !asked.slug) return null;
	const found = await read<{ text: string }>(event, asked.id ? one(asked.id) : seed(asked.slug ?? ''));
	return found && { key: asked.id ?? asked.slug ?? '', html: await renderMarkdown(withoutFrontmatter(found.text)) };
}

export const importSkill = (event: ApiEvent, url: string) => send<OwnSkill>(event, `${MINE}/import`, 'POST', { url });
export const addSkill = (event: ApiEvent, slug: string) => send<OwnSkill>(event, seed(slug), 'POST', {});
export const switchSkill = (event: ApiEvent, id: string, enabled: boolean) => send<OwnSkill>(event, one(id), 'PUT', { enabled });
export const removeSkill = (event: ApiEvent, id: string) => send<void>(event, one(id), 'DELETE');
