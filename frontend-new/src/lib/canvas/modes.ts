export const CANVAS_MODES = ['edit', 'select', 'draw', 'comment'] as const;

export type CanvasTool = (typeof CANVAS_MODES)[number];
export type CanvasMode = CanvasTool | 'browse';
export type Pointing = 'waiting' | 'ready' | 'none';

export const SHORTCUTS: Record<CanvasTool, string> = { edit: 'E', select: 'S', draw: 'D', comment: 'C' };

type KeyPress = { key: string; metaKey?: boolean; ctrlKey?: boolean; altKey?: boolean; target?: unknown };

export function isWriting(target: unknown): boolean {
	if (!target || typeof target !== 'object') return false;
	const element = target as { tagName?: unknown; isContentEditable?: unknown };
	const tag = typeof element.tagName === 'string' ? element.tagName.toUpperCase() : '';
	return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || element.isContentEditable === true;
}

export function toolFor(event: KeyPress): CanvasMode | null {
	if (event.metaKey || event.ctrlKey || event.altKey || isWriting(event.target)) return null;
	if (event.key === 'Escape') return 'browse';
	return CANVAS_MODES.find((mode) => SHORTCUTS[mode] === event.key.toUpperCase()) ?? null;
}
