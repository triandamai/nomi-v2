// Folds an agent's reasoning messages into the reply they led to, so the thread shows one
// reasoning rail on that reply instead of a separate message per thinking step.
// Ported from the old app's reasoning (frontend/src/lib/reasoning.ts).
import { m } from '$lib/paraglide/messages';
import type { ContentBlock } from '$lib/adapters/api';
import type { ThinkingStep } from '$lib/ui/blocks/ThinkingTimeline.svelte';

const LEGACY_PREFIX = '🧠 ';
const OPENAI_HIDDEN_REASONING_NOTE = /^\(OpenAI used internal reasoning — its API doesn't expose the trace; ~\d+ reasoning tokens spent\)$/;

export type Groupable = {
	id: string;
	sender: 'user' | 'assistant';
	content: string;
	content_blocks: ContentBlock[] | null;
	created_at: string;
	agent_display_name: string | null;
};

function lineCount(text?: string | null): number {
	if (!text) return 0;
	return text.split('\n').length;
}

function diffCounts(next?: string | null, prev?: string | null): { added?: number; removed?: number } {
	if (!prev) {
		const a = lineCount(next);
		return a > 0 ? { added: a } : {};
	}
	const oldLines = prev.split('\n');
	const newLines = (next ?? '').split('\n');
	const oldSet = new Map<string, number>();
	for (const line of oldLines) oldSet.set(line, (oldSet.get(line) ?? 0) + 1);
	let common = 0;
	for (const line of newLines) {
		const count = oldSet.get(line) ?? 0;
		if (count > 0) {
			common += 1;
			oldSet.set(line, count - 1);
		}
	}
	const added = newLines.length - common;
	const removed = oldLines.length - common;
	return {
		...(added > 0 ? { added } : {}),
		...(removed > 0 ? { removed } : {}),
	};
}

/** Converts a standalone file create/edit/delete message into ThinkingTimeline steps, or null if not file-only. */
export function fileActivitySteps(message: Groupable): ThinkingStep[] | null {
	if (message.sender !== 'assistant') return null;
	const blocks = message.content_blocks;
	if (!blocks || blocks.length === 0) return null;
	const steps: ThinkingStep[] = [];
	for (const block of blocks) {
		const raw = block as Record<string, unknown>;
		if (raw.kind === 'file_write' && typeof raw.path === 'string') {
			const prev = typeof raw.previous_content === 'string' ? raw.previous_content : null;
			const content = typeof raw.content === 'string' ? raw.content : '';
			const counts = diffCounts(content, prev);
			steps.push({
				tool: prev ? m.work_edited() : m.work_created(),
				target: raw.path,
				kind: 'edit',
				...counts,
			});
		} else if (raw.kind === 'file_writes' && Array.isArray(raw.files)) {
			for (const entry of raw.files) {
				const f = entry as Record<string, unknown>;
				if (typeof f.path !== 'string') continue;
				const prev = typeof f.previous_content === 'string' ? f.previous_content : null;
				const content = typeof f.content === 'string' ? f.content : '';
				const counts = diffCounts(content, prev);
				steps.push({
					tool: prev ? m.work_edited() : m.work_created(),
					target: f.path,
					kind: 'edit',
					...counts,
				});
			}
		} else if (raw.kind === 'file_delete' && typeof raw.path === 'string') {
			const prev = typeof raw.previous_content === 'string' ? raw.previous_content : null;
			const removed = lineCount(prev);
			steps.push({
				tool: m.work_deleted(),
				target: raw.path,
				kind: 'edit',
				...(removed > 0 ? { removed } : {}),
			});
		} else {
			return null;
		}
	}
	return steps.length > 0 ? steps : null;
}

/** The thinking text if `message` is a reasoning step, else null. Older steps were plain text
 * starting with 🧠 and carry no block. */
export function reasoningText(message: Groupable): string | null {
	if (message.sender !== 'assistant') return null;
	const block = message.content_blocks?.[0];
	if (block?.kind === 'reasoning' && typeof block.text === 'string') return block.text;
	if (!message.content_blocks?.length && message.content.startsWith(LEGACY_PREFIX)) return message.content.slice(LEGACY_PREFIX.length);
	return null;
}

export interface ThreadItem<T extends Groupable> {
	message: T;
	/** Thinking steps that led to this message, oldest first. */
	reasoning: string[];
	/** Structured file/tool activity steps folded from standalone activity messages. */
	activities: ThinkingStep[];
	/** When the first of them was posted. */
	thinkingSince: string | null;
	/** True when the item is only thinking/activity so far: no reply from that agent has landed yet. */
	thinkingOnly: boolean;
}

export function groupReasoning<T extends Groupable>(messages: T[]): ThreadItem<T>[] {
	const items: ThreadItem<T>[] = [];
	// Steps waiting for their reply, per agent (display name; null = Nomi).
	const pending = new Map<string | null, { steps: string[]; activities: ThinkingStep[]; first: T }>();

	for (const message of messages) {
		const text = reasoningText(message);
		if (text !== null && OPENAI_HIDDEN_REASONING_NOTE.test(text.trim())) continue;
		const agent = message.agent_display_name ?? null;
		if (text !== null) {
			const waiting = pending.get(agent);
			if (waiting) waiting.steps.push(text);
			else pending.set(agent, { steps: [text], activities: [], first: message });
			continue;
		}
		const fileSteps = fileActivitySteps(message);
		if (fileSteps !== null) {
			const waiting = pending.get(agent);
			if (waiting) waiting.activities.push(...fileSteps);
			else pending.set(agent, { steps: [], activities: [...fileSteps], first: message });
			continue;
		}
		const waiting = message.sender === 'assistant' ? pending.get(agent) : undefined;
		if (waiting) pending.delete(agent);
		items.push({
			message,
			reasoning: waiting?.steps ?? [],
			activities: waiting?.activities ?? [],
			thinkingSince: waiting?.first.created_at ?? null,
			thinkingOnly: false,
		});
	}

	// Thinking/activity with no reply yet (still working, or stopped) stays visible where it began.
	for (const { steps, activities, first } of pending.values()) {
		const at = items.findIndex((item) => item.message.created_at > first.created_at);
		const item = { message: first, reasoning: steps, activities, thinkingSince: first.created_at, thinkingOnly: true };
		if (at === -1) items.push(item);
		else items.splice(at, 0, item);
	}
	return items;
}
