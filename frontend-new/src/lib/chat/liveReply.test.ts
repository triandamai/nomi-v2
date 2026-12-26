import { describe, expect, it } from 'vitest';
import { applyStreamEvent, emptyStream } from './liveReply';

const run = (events: unknown[]) => events.reduce(applyStreamEvent, emptyStream());

describe('the live reply', () => {
	it('collects the text the model writes, leaving tool calls out', () => {
		const reply = run([
			{ ContentBlockStart: { index: 0, block: 'Thinking' } },
			{ ThinkingDelta: { index: 0, text: 'hmm' } },
			{ ContentBlockStart: { index: 1, block: 'Text' } },
			{ TextDelta: { index: 1, text: 'Rent is ' } },
			{ TextDelta: { index: 1, text: 'Rp 2 jt.' } },
			{ ToolInputDelta: { index: 2, partial_json: '{' } },
		]);
		expect(reply.text).toBe('Rent is Rp 2 jt.');
	});

	it('keeps the thinking apart, for the reasoning rail', () => {
		const reply = run([
			{ ContentBlockStart: { index: 0, block: 'Thinking' } },
			{ ThinkingDelta: { index: 0, text: 'Looking at ' } },
			{ ThinkingDelta: { index: 0, text: 'October.' } },
		]);
		expect(reply).toMatchObject({ thinking: 'Looking at October.', text: '' });
	});

	it('starts over for the next model call in the same turn', () => {
		const reply = run([
			{ TextDelta: { index: 0, text: 'Let me check.' } },
			{ Done: { stop_reason: 'ToolUse', input_tokens: 1, output_tokens: 1 } },
			{ ContentBlockStart: { index: 0, block: 'Text' } },
			{ TextDelta: { index: 0, text: 'Found it.' } },
		]);
		expect(reply.text).toBe('Found it.');
	});

	it('ignores what it does not know', () => {
		expect(run([null, 'x', { Unknown: {} }, { CacheUsage: { cached_input_tokens: 3 } }])).toEqual(emptyStream());
	});

	it('says which file is being written, until that model call is over', () => {
		const events = [
			{ ContentBlockStart: { index: 1, block: { ToolUse: { id: 't1', name: 'write_file' } } } },
			{ ToolInputDelta: { index: 1, partial_json: '{"path":"src/routes/menu/+pa' } },
			{ ToolInputDelta: { index: 1, partial_json: 'ge.svelte","content":"<h1>\\nMenu' } },
		];
		const writing = events.reduce(applyStreamEvent, emptyStream());
		expect(writing.tool?.name).toBe('write_file');
		expect(writing.file).toEqual({ path: 'src/routes/menu/+page.svelte', lines: 2 });
		expect(applyStreamEvent(writing, { Done: {} }).file).toBeNull();
	});

	it('names no file for a tool that writes none, or for input it can’t read', () => {
		const reading = [{ ContentBlockStart: { index: 1, block: { ToolUse: { id: 't1', name: 'read_file' } } } }, { ToolInputDelta: { index: 1, partial_json: '{"path":"src/app.css"}' } }].reduce(applyStreamEvent, emptyStream());
		expect(reading.file).toBeNull();
		expect(applyStreamEvent(emptyStream(), { ToolInputDelta: { index: 0, partial_json: 7 } })).toEqual(emptyStream());
	});
});
