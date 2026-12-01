import { describe, expect, it } from 'vitest';
import { z } from 'zod';
import { agentLoop, type TurnReply, type TurnRequest } from './loop';
import { tool } from './tool';

const echo = tool({
	name: 'add_idea',
	description: 'Add an idea',
	inputSchema: z.object({ text: z.string().min(3) }),
	run: async ({ text }) => JSON.stringify({ ok: true, text }),
});

const reply = (content: TurnReply['content'], stop: TurnReply['stop_reason']): TurnReply => ({
	content,
	stop_reason: stop,
	usage: { input_tokens: 100, output_tokens: 20 },
	model: { provider: 'anthropic', model_id: 'claude-opus-5-5' },
});

describe('agentLoop', () => {
	it('runs the tools a turn asks for and sends their results back', async () => {
		const seen: TurnRequest[] = [];
		const script = [
			reply([{ type: 'text', text: 'Adding it.' }, { type: 'tool_use', id: 't1', name: 'add_idea', input: { text: 'POV: warung online' } }], 'tool_use'),
			reply([{ type: 'text', text: 'Added the idea.' }], 'end_turn'),
		];
		const progress: string[] = [];
		const r = await agentLoop({
			call: async (req) => {
				seen.push(structuredClone(req));
				return script.shift()!;
			},
			system: 'sys',
			tools: [echo],
			messages: [{ role: 'user', content: [{ type: 'text', text: 'Save this idea' }] }],
			onProgress: (t) => progress.push(t),
		});
		expect(r.reply).toBe('Added the idea.');
		expect(r.usage).toEqual({ input: 200, output: 40 });
		expect(r.model).toBe('anthropic/claude-opus-5-5');
		expect(progress).toEqual(['Adding it.']);
		expect(seen[0].tools[0]).toMatchObject({ name: 'add_idea', input_schema: { type: 'object' } });
		const last = seen[1].messages;
		expect(last.at(-2)).toMatchObject({ role: 'assistant' });
		expect(last.at(-1)).toEqual({ role: 'user', content: [{ type: 'tool_result', tool_use_id: 't1', content: '{"ok":true,"text":"POV: warung online"}', is_error: false }] });
	});

	it('answers invalid input and unknown tools with an error result instead of running them', async () => {
		const script = [
			reply([{ type: 'tool_use', id: 'a', name: 'add_idea', input: { text: 'x' } }, { type: 'tool_use', id: 'b', name: 'delete_everything', input: {} }], 'tool_use'),
			reply([{ type: 'text', text: 'Could not.' }], 'end_turn'),
		];
		let results: unknown[] = [];
		await agentLoop({
			call: async (req) => {
				const last = req.messages.at(-1)!;
				if (Array.isArray(last.content) && last.content[0]?.type === 'tool_result') results = last.content;
				return script.shift()!;
			},
			system: 's',
			tools: [echo],
			messages: [{ role: 'user', content: [{ type: 'text', text: 'go' }] }],
		});
		expect(results).toHaveLength(2);
		expect(results).toMatchObject([{ tool_use_id: 'a', is_error: true }, { tool_use_id: 'b', is_error: true, content: expect.stringContaining('No tool') }]);
	});

	it('stops after the turn limit', async () => {
		const r = await agentLoop({
			call: async () => reply([{ type: 'tool_use', id: 'x', name: 'add_idea', input: { text: 'again and again' } }], 'tool_use'),
			system: 's',
			tools: [echo],
			messages: [{ role: 'user', content: [{ type: 'text', text: 'loop' }] }],
			maxTurns: 3,
		});
		expect(r.turns).toBe(3);
		expect(r.stoppedEarly).toBe(true);
	});
});
