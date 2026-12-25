import { m } from '$lib/paraglide/messages';
import { pagePath } from './words';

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

export type NewComment = { parent_id?: string; route_path: string; selector?: string; design_id?: string; x_pct?: number; y_pct?: number; body: string };
export type CommentThread = { number: number; root: PreviewComment; replies: PreviewComment[] };
export type CommentPin = { page: string; x: number; y: number; selector: string | null; designId: string | null };

const percent = (value: number): number => Math.min(100, Math.max(0, Number(value.toFixed(2))));

export function readPin(raw: unknown): CommentPin | null {
	if (!raw || typeof raw !== 'object') return null;
	const message = raw as Record<string, unknown>;
	const [x, y] = [Number(message.xPct), Number(message.yPct)];
	if (message.type !== 'nomi:comment-pin' || !Number.isFinite(x) || !Number.isFinite(y)) return null;
	const words = (value: unknown, most: number) => (typeof value === 'string' && value.trim() ? value.trim().slice(0, most) : null);
	return { page: pagePath(words(message.routePath, 300) ?? '/'), x: percent(x), y: percent(y), selector: words(message.selector, 400), designId: words(message.designId, 160) };
}

const oldestFirst = (one: PreviewComment, two: PreviewComment): number => (Date.parse(one.created_at) || 0) - (Date.parse(two.created_at) || 0) || one.id.localeCompare(two.id);

export function commentThreads(comments: PreviewComment[], page: string): CommentThread[] {
	return comments
		.filter((comment) => !comment.parent_id && pagePath(comment.route_path ?? '/') === pagePath(page))
		.sort(oldestFirst)
		.map((root, index) => ({ number: index + 1, root, replies: comments.filter((comment) => comment.parent_id === root.id).sort(oldestFirst) }));
}

export function aboutComment({ number, root, replies }: CommentThread): string {
	const first = m.canvas_comment_quote({ number, page: pagePath(root.route_path ?? '/'), body: root.body.trim() });
	const answers = replies.map((reply) => m.canvas_comment_quote_reply({ name: reply.author_name?.trim() || m.canvas_comment_teammate(), body: reply.body.trim() }));
	return [first, ...answers].join('\n');
}
