import type { RenderedMessage } from '$lib/adapters/api';
import { buildReady } from '$lib/adapters/build';

const TRIES_ALONE = 3;

export function needsPeople(messages: RenderedMessage[]): boolean {
	const ends = messages.flatMap((message) => (message.content_blocks ?? []).filter((block) => block.kind === 'build_ready' || block.kind === 'run_failed'));
	const lastGood = ends.findLastIndex((block) => block.kind === 'build_ready' && buildReady(block).problems.length === 0);
	return ends.length - (lastGood + 1) >= TRIES_ALONE;
}
