export type ToolbarMode = 'browse' | 'text' | 'select' | 'draw' | 'comment';

export type PreviewComment = {
	id: string;
	project_id: string;
	parent_id: string | null;
	author_id: string | null;
	author_name: string | null;
	route_path: string | null;
	selector: string | null;
	design_id: string | null;
	x_pct: number | null;
	y_pct: number | null;
	body: string;
	status: 'open' | 'resolved';
	resolved_by: string | null;
	resolved_at: string | null;
	created_at: string;
};

export type CommentThread = {
	number: number;
	root: PreviewComment;
	replies: PreviewComment[];
};

export type ElementRect = {
	top: number;
	left: number;
	width: number;
	height: number;
};

export type ElementSelection = {
	selector: string;
	designId: string | null;
	tag: string;
	textSnippet: string;
	rect: ElementRect | null;
};

export type TextEditPayload = {
	selector: string;
	designId: string | null;
	before: string;
	after: string;
};

export type CommentPinPayload = {
	routePath: string;
	xPct: number;
	yPct: number;
	selector: string | null;
	designId: string | null;
};

export type ToolbarModeMeta = {
	id: ToolbarMode;
	label: string;
	shortcut: string;
	hint: string;
};

export const TOOLBAR_MODES: readonly ToolbarModeMeta[] = [
	{ id: 'browse', label: 'Browse', shortcut: 'Esc', hint: 'Interact with your app normally' },
	{ id: 'text', label: 'Text', shortcut: 'T', hint: 'Click any text to edit inline' },
	{ id: 'select', label: 'Select', shortcut: 'S', hint: 'Click an element to send context to Koda' },
	{ id: 'draw', label: 'Draw', shortcut: 'D', hint: 'Sketch annotations and send to Koda' },
	{ id: 'comment', label: 'Comment', shortcut: 'C', hint: 'Pin comments on the live preview' },
];

type ShortcutEventLike = {
	key: string;
	metaKey?: boolean;
	ctrlKey?: boolean;
	altKey?: boolean;
	shiftKey?: boolean;
	target?: EventTarget | { tagName?: string; isContentEditable?: boolean } | null;
};

export function isEditableTarget(target: unknown): boolean {
	if (!target || typeof target !== 'object') return false;
	const el = target as { tagName?: unknown; isContentEditable?: unknown; getAttribute?: (name: string) => string | null };
	const tag = typeof el.tagName === 'string' ? el.tagName.toUpperCase() : '';
	if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true;
	if (el.isContentEditable === true) return true;
	if (typeof el.getAttribute === 'function') {
		const ce = el.getAttribute('contenteditable');
		if (ce === '' || ce === 'true' || ce === 'plaintext-only') return true;
	}
	return false;
}

export function mapShortcutToMode(event: ShortcutEventLike): ToolbarMode | null {
	if (event.metaKey || event.ctrlKey || event.altKey) return null;
	if (isEditableTarget(event.target)) return null;
	const key = event.key.toLowerCase();
	if (key === 't') return 'text';
	if (key === 's') return 'select';
	if (key === 'd') return 'draw';
	if (key === 'c') return 'comment';
	if (key === 'escape') return 'browse';
	return null;
}

function clampPct(value: number): number {
	return Math.min(100, Math.max(0, Number(value.toFixed(2))));
}

function cleanString(value: unknown, maxLen: number): string {
	if (typeof value !== 'string') return '';
	return value.trim().slice(0, maxLen);
}

function parseRect(raw: unknown): ElementRect | null {
	if (!raw || typeof raw !== 'object') return null;
	const r = raw as Record<string, unknown>;
	const top = Number(r.top);
	const left = Number(r.left);
	const width = Number(r.width);
	const height = Number(r.height);
	if (![top, left, width, height].every(Number.isFinite)) return null;
	return { top, left, width, height };
}

export function normalizeRoutePath(raw: string | null | undefined): string {
	const cleaned = (raw ?? '').split(/[?#]/, 1)[0].trim();
	if (!cleaned || cleaned === '/') return '/';
	const withSlash = cleaned.startsWith('/') ? cleaned : `/${cleaned}`;
	const trimmed = withSlash.replace(/\/+$/, '');
	return trimmed || '/';
}

export function parseElementSelected(raw: unknown): ElementSelection | null {
	if (!raw || typeof raw !== 'object') return null;
	const msg = raw as Record<string, unknown>;
	if (msg.type !== 'nomi:element-selected') return null;
	const selector = cleanString(msg.selector, 400);
	if (!selector) return null;
	const designId = cleanString(msg.designId, 160) || null;
	const tag = cleanString(msg.tag, 40).toLowerCase() || 'element';
	const textSnippet = cleanString(msg.textSnippet, 160);
	return { selector, designId, tag, textSnippet, rect: parseRect(msg.rect) };
}

export function parseTextEdited(raw: unknown): TextEditPayload | null {
	if (!raw || typeof raw !== 'object') return null;
	const msg = raw as Record<string, unknown>;
	if (msg.type !== 'nomi:text-edited') return null;
	const selector = cleanString(msg.selector, 400);
	if (!selector) return null;
	const before = typeof msg.before === 'string' ? msg.before.trim().slice(0, 500) : '';
	const after = typeof msg.after === 'string' ? msg.after.trim().slice(0, 500) : '';
	if (before === after) return null;
	const designId = cleanString(msg.designId, 160) || null;
	return { selector, designId, before, after };
}

export function parseCommentPin(raw: unknown): CommentPinPayload | null {
	if (!raw || typeof raw !== 'object') return null;
	const msg = raw as Record<string, unknown>;
	if (msg.type !== 'nomi:comment-pin') return null;
	const xRaw = Number(msg.xPct);
	const yRaw = Number(msg.yPct);
	if (!Number.isFinite(xRaw) || !Number.isFinite(yRaw)) return null;
	const routePath = normalizeRoutePath(typeof msg.routePath === 'string' ? msg.routePath : '/');
	const selector = cleanString(msg.selector, 400) || null;
	const designId = cleanString(msg.designId, 160) || null;
	return {
		routePath,
		xPct: clampPct(xRaw),
		yPct: clampPct(yRaw),
		selector,
		designId,
	};
}

function byCreatedAt(a: PreviewComment, b: PreviewComment): number {
	const ta = Date.parse(a.created_at) || 0;
	const tb = Date.parse(b.created_at) || 0;
	if (ta !== tb) return ta - tb;
	return a.id.localeCompare(b.id);
}

export function groupCommentThreads(comments: PreviewComment[], routePath?: string | null): CommentThread[] {
	const hasFilter = routePath !== undefined && routePath !== null;
	const targetRoute = hasFilter ? normalizeRoutePath(routePath) : null;
	const repliesByParent = new Map<string, PreviewComment[]>();
	const roots: PreviewComment[] = [];

	for (const item of comments) {
		if (item.parent_id) {
			const bucket = repliesByParent.get(item.parent_id);
			if (bucket) bucket.push(item);
			else repliesByParent.set(item.parent_id, [item]);
		} else if (!targetRoute || normalizeRoutePath(item.route_path) === targetRoute) {
			roots.push(item);
		}
	}

	roots.sort(byCreatedAt);
	return roots.map((root, index) => {
		const replies = repliesByParent.get(root.id) ?? [];
		replies.sort(byCreatedAt);
		return { number: index + 1, root, replies };
	});
}

export function formatElementContext(el: ElementSelection): string {
	const parts = [`Selected element: <${el.tag}> (${el.selector})`];
	if (el.designId) parts.push(`Design ID: ${el.designId}`);
	if (el.textSnippet) parts.push(`Text: "${el.textSnippet}"`);
	return parts.join('\n');
}

export function formatTextEditPrompt(edit: TextEditPayload): string {
	const lines = [
		`Update the text at \`${edit.selector}\`${edit.designId ? ` (design ID: ${edit.designId})` : ''}:`,
		`- Before: "${edit.before}"`,
		`- After: "${edit.after}"`,
	];
	return lines.join('\n');
}

export function formatCommentPrompt(thread: CommentThread): string {
	const route = normalizeRoutePath(thread.root.route_path);
	const header = [`Preview comment #${thread.number} on ${route}`];
	if (thread.root.selector) header.push(`Target: ${thread.root.selector}`);
	if (thread.root.design_id) header.push(`Design ID: ${thread.root.design_id}`);
	const lines = [header.join(' · '), thread.root.body.trim()];
	for (const reply of thread.replies) {
		const who = reply.author_name?.trim() || 'Teammate';
		lines.push(`Reply (${who}): ${reply.body.trim()}`);
	}
	return lines.join('\n');
}
