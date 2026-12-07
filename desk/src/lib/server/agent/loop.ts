import { toolSchema, type DeskTool } from './tool';

// The wire format of Nomi's LLM gateway (backend: routes/llm_gateway.rs).
export type Block =
	| { type: 'text'; text: string }
	| { type: 'tool_use'; id: string; name: string; input: unknown; thought_signature?: string }
	| { type: 'tool_result'; tool_use_id: string; content: string; is_error: boolean };
export type Message = { role: 'user' | 'assistant'; content: Block[] };
export type TurnRequest = {
	system: string;
	messages: Message[];
	tools: ReturnType<typeof toolSchema>[];
	max_tokens: number;
	admin_model_id?: string | null;
};
export type TurnReply = {
	content: Block[];
	stop_reason: 'end_turn' | 'tool_use' | 'max_tokens' | 'other';
	usage: { input_tokens: number; output_tokens: number };
	model: { provider: string; model_id: string };
};

const textOf = (blocks: Block[]) =>
	blocks
		.flatMap((b) => (b.type === 'text' ? [b.text] : []))
		.join('\n')
		.trim();

/**
 * The agent loop: send the conversation, run the tools the reply asks for, send their results,
 * until the model stops asking. Tool inputs are validated against each tool's schema first; a bad
 * input or an unknown tool goes back as an error result, never runs.
 */
export async function agentLoop(opts: {
	call: (req: TurnRequest) => Promise<TurnReply>;
	system: string;
	tools: DeskTool[];
	messages: Message[];
	maxTurns?: number;
	maxTokens?: number;
	onProgress?: (text: string) => void;
}) {
	const messages = [...opts.messages];
	const schemas = opts.tools.map(toolSchema);
	const byName = new Map(opts.tools.map((t) => [t.name, t]));
	const usage = { input: 0, output: 0 };
	let model = '';
	let reply = '';
	let turns = 0;
	const maxTurns = opts.maxTurns ?? 16;

	while (turns < maxTurns) {
		turns++;
		const r = await opts.call({ system: opts.system, messages, tools: schemas, max_tokens: opts.maxTokens ?? 8000 });
		usage.input += r.usage.input_tokens;
		usage.output += r.usage.output_tokens;
		model = `${r.model.provider}/${r.model.model_id}`;
		const text = textOf(r.content);
		if (text) reply = text;
		const calls = r.content.filter((b): b is Extract<Block, { type: 'tool_use' }> => b.type === 'tool_use');
		if (r.stop_reason !== 'tool_use' || !calls.length) return { reply, usage, model, turns, stoppedEarly: false };

		if (text) opts.onProgress?.(text);
		messages.push({ role: 'assistant', content: r.content });
		const results: Block[] = [];
		for (const c of calls) {
			const t = byName.get(c.name);
			if (!t) {
				results.push({ type: 'tool_result', tool_use_id: c.id, content: `No tool named ${c.name}.`, is_error: true });
				continue;
			}
			const parsed = t.inputSchema.safeParse(c.input ?? {});
			if (!parsed.success) {
				results.push({ type: 'tool_result', tool_use_id: c.id, content: `Invalid input: ${parsed.error.message}`, is_error: true });
				continue;
			}
			try {
				results.push({ type: 'tool_result', tool_use_id: c.id, content: await t.run(parsed.data), is_error: false });
			} catch (e) {
				console.error('tool', c.name, e);
				results.push({ type: 'tool_result', tool_use_id: c.id, content: 'The tool failed. Nothing was saved by this call.', is_error: true });
			}
		}
		messages.push({ role: 'user', content: results });
	}
	return { reply, usage, model, turns, stoppedEarly: true };
}
