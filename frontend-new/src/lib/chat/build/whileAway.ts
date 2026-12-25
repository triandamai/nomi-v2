import type { RenderedMessage } from '$lib/adapters/api';
import { buildReady } from '$lib/adapters/build';
import { m } from '$lib/paraglide/messages';

export function awayLine(messages: RenderedMessage[], since: string | null | undefined): string | null {
	if (!since) return null;
	const left = Date.parse(since);
	const fresh = messages.filter((message) => Date.parse(message.created_at) > left);
	const ends = fresh.flatMap((message) => (message.content_blocks ?? []).filter((block) => block.kind === 'build_ready' || block.kind === 'run_failed'));
	const last = ends.at(-1);
	const unanswered = fresh.slice(fresh.findLastIndex((message) => message.sender === 'user') + 1);

	if (unanswered.some((message) => message.content_blocks?.some((block) => block.kind === 'questions' && (block as { blocking?: unknown }).blocking !== false))) return m.away_asked();
	if (!last) return null;
	if (last.kind === 'run_failed') return m.away_stopped();
	if (buildReady(last).problems.length > 0) return m.away_broken();
	const done = ends.filter((block) => block.kind === 'build_ready').map(buildReady);
	if (done.some((one) => one.first)) return m.away_first();
	return done.length === 1 ? m.away_one() : m.away_many({ count: done.length });
}
