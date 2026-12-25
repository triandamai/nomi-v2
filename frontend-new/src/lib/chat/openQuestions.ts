import { replyBlocks, type ReplyBlock } from '$lib/adapters/blocks';
import type { ThreadEntry } from './thread';

type Clarify = Extract<ReplyBlock, { kind: 'clarify' }>;

export type OpenQuestions = Clarify & { from: { id: string; name: string | null | undefined } };

export function openQuestions(entries: ThreadEntry[], language: string): OpenQuestions | null {
	const latest = entries.filter((entry): entry is Extract<ThreadEntry, { type: 'reply' }> => entry.type === 'reply' && entry.latest && !entry.failure);
	for (const message of latest.flatMap((entry) => [...entry.lead, entry.message, ...entry.cards]).reverse()) {
		const asked = replyBlocks(message, { language }).find((block): block is Clarify => block.kind === 'clarify' && block.blocking);
		if (!asked) continue;
		const [first, ...rest] = asked.questions;
		const questions = first && !message.content.trim() ? [{ helper: asked.title, ...first }, ...rest] : asked.questions;
		return { ...asked, questions, from: { id: message.id, name: message.agent_display_name } };
	}
	return null;
}
