// The reply as the crew writes it, from the chat's live stream (`Delta` envelopes carrying the
// model's own stream events, serde's external tagging: `{"TextDelta": {"index": 0, "text": "…"}}`).
// Text and thinking are kept apart: the thinking streams in the reasoning rail, the text below it;
// tool calls show as the live step instead. A new model call in the same turn (after a tool)
// starts over, as its earlier text is posted on its own.
// Ported from the old app's liveReply (frontend/src/lib/liveReply.ts), with the thinking added.

import { fileBeingWritten, type FileBeingWritten } from './partialJson';

type WritingTool = { index: number; name: string; input: string };

export type LiveReply = { text: string; thinking: string; textBlocks: number[]; ended: boolean; tool: WritingTool | null; file: FileBeingWritten | null; tokens?: { input: number; output: number } | null };

export const emptyStream = (): LiveReply => ({ text: '', thinking: '', textBlocks: [], ended: false, tool: null, file: null, tokens: null });

const WRITES_FILES = new Set(['write_file', 'write_files', 'edit_file']);

type Tagged = Record<string, Record<string, unknown> | undefined>;

export function applyStreamEvent(reply: LiveReply, event: unknown): LiveReply {
	if (!event || typeof event !== 'object') return reply;
	const tagged = event as Tagged;
	const base = () => (reply.ended ? emptyStream() : reply);
	const start = tagged.ContentBlockStart;
	if (start) {
		const tool = (start.block as { ToolUse?: { name?: unknown } } | null)?.ToolUse;
		if (typeof tool?.name === 'string') return { ...base(), tool: { index: Number(start.index), name: tool.name, input: '' }, file: null };
		if (start.block !== 'Text') return reply;
		const fresh = base();
		return { ...fresh, textBlocks: [...fresh.textBlocks, Number(start.index)] };
	}
	const delta = tagged.TextDelta;
	if (delta && typeof delta.text === 'string') {
		const fresh = base();
		const index = Number(delta.index);
		// Some providers send text without announcing the block first.
		const textBlocks = fresh.textBlocks.includes(index) ? fresh.textBlocks : [...fresh.textBlocks, index];
		return { ...fresh, textBlocks, text: fresh.text + delta.text };
	}
	const written = tagged.ToolInputDelta;
	if (written && typeof written.partial_json === 'string') {
		if (!reply.tool || reply.tool.index !== Number(written.index) || !WRITES_FILES.has(reply.tool.name)) return reply;
		const input = reply.tool.input + written.partial_json;
		return { ...reply, tool: { ...reply.tool, input }, file: fileBeingWritten(input) ?? reply.file };
	}
	const thinking = tagged.ThinkingDelta;
	if (thinking && typeof thinking.text === 'string') {
		const fresh = base();
		return { ...fresh, thinking: fresh.thinking + thinking.text };
	}
	const done = tagged.Done;
	if (done) {
		const input = typeof done.input_tokens === 'number' && Number.isFinite(done.input_tokens) ? done.input_tokens : 0;
		const output = typeof done.output_tokens === 'number' && Number.isFinite(done.output_tokens) ? done.output_tokens : 0;
		const prev = reply.tokens;
		const tokens = input > 0 || output > 0 ? { input: (prev?.input ?? 0) + input, output: (prev?.output ?? 0) + output } : prev ?? null;
		return { ...reply, ended: true, tool: null, file: null, tokens };
	}
	return reply;
}
