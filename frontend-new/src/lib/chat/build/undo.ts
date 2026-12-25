import type { RenderedMessage } from '$lib/adapters/api';
import { m } from '$lib/paraglide/messages';

export type Restored = 'done' | 'building' | 'no_files' | 'failed';

export type WentBack = { by: string; name: string; version: number; restoredFrom: number; before: number };

export function wentBackOf(message: RenderedMessage): WentBack | null {
	const block = (message.content_blocks ?? []).find((one) => one.kind === 'went_back') as Record<string, unknown> | undefined;
	if (!block || typeof block.version !== 'number' || typeof block.restored_from !== 'number' || typeof block.before !== 'number') return null;
	return { by: String(block.user_id ?? ''), name: String(block.name ?? ''), version: block.version, restoredFrom: block.restored_from, before: block.before };
}

export function wentBackLine({ by, name, restoredFrom }: WentBack, me: string): string {
	return by === me || !name ? m.undo_you_went_back({ version: String(restoredFrom) }) : m.undo_they_went_back({ name, version: String(restoredFrom) });
}

export function versionBefore(made: number | undefined, current: number | null, went: WentBack | null): number | null {
	if (!made || made <= 1) return null;
	const undone = went !== null && went.version === current && made > went.restoredFrom && made < went.version;
	return undone ? null : made - 1;
}
