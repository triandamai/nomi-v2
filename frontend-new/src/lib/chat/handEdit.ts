import type { RenderedMessage } from '$lib/adapters/api';
import { m } from '$lib/paraglide/messages';

export type HandEdit = { by: string; name: string; page: string; count: number; version: number; before: number };

export function handEditOf(message: RenderedMessage): HandEdit | null {
	const block = (message.content_blocks ?? []).find((one) => one.kind === 'hand_edit') as Record<string, unknown> | undefined;
	if (!block || typeof block.version !== 'number' || typeof block.before !== 'number') return null;
	return { by: String(block.user_id ?? ''), name: String(block.name ?? ''), page: String(block.page ?? '/'), count: Number(block.count) || 1, version: block.version, before: block.before };
}

export function handEditLine({ by, name, page, count }: HandEdit, me: string): string {
	const where = { page: page === '/' ? m.canvas_home_page() : page };
	if (by === me || !name) return count === 1 ? m.canvas_you_changed_one(where) : m.canvas_you_changed_many({ ...where, count });
	return count === 1 ? m.canvas_they_changed_one({ ...where, name }) : m.canvas_they_changed_many({ ...where, name, count });
}
