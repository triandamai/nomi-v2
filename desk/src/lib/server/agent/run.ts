import Anthropic from '@anthropic-ai/sdk';
import type { AgentStep } from '$lib/domain/types';
import { fmtDate, today } from '$lib/domain/dates';
import { finishRun, startRun } from '../repo';
import { SYSTEM_PROMPT } from './prompt';
import { deskTools } from './tools';

export const agentModel = () => process.env.DESK_AGENT_MODEL || 'claude-opus-5-5';
export const agentConfigured = () => !!(process.env.ANTHROPIC_API_KEY || process.env.ANTHROPIC_AUTH_TOKEN);

/** $ per million tokens (input, output, cache read), so every run shows what it cost. */
const PRICES: Record<string, [number, number, number]> = {
	'claude-opus-5-5': [4, 20, 0.2],
	'claude-sonnet-5-5': [2, 10, 0.1],
	'claude-haiku-5-5': [0.1, 0.5, 0.01],
	'claude-fable-5-2': [8, 40, 0.2],
};
// Models that take the server-side refusal fallback (`fallbacks: "default"`).
const FALLBACK_MODELS = new Set(['claude-opus-5-5', 'claude-sonnet-5-5', 'claude-fable-5-2', 'claude-fable-5-1', 'claude-opus-5']);

export type AgentEvent =
	| { type: 'start'; runId: number }
	| { type: 'step'; step: AgentStep }
	| { type: 'text'; text: string }
	| { type: 'done'; runId: number; reply: string; costUsd: number; inputTokens: number; outputTokens: number }
	| { type: 'error'; message: string };

type History = { role: 'user' | 'assistant'; text: string }[];

let client: Anthropic | null = null;

export async function runAgent(opts: { prompt: string; history: History; userId: number; memberId: number | null; actorName: string; emit: (e: AgentEvent) => void }) {
	const model = agentModel();
	const runId = await startRun(opts.userId, opts.memberId, opts.prompt, model);
	opts.emit({ type: 'start', runId });
	const steps: AgentStep[] = [];
	const tools = deskTools({
		memberId: opts.memberId,
		actorName: opts.actorName,
		emit: (step) => {
			steps.push(step);
			opts.emit({ type: 'step', step });
		},
	});

	const day = today();
	const messages: Anthropic.Beta.BetaMessageParam[] = [
		...opts.history.slice(-8).map((h) => ({ role: h.role, content: h.text })),
		{ role: 'user', content: `(${fmtDate(day, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })}, asked by ${opts.actorName})\n\n${opts.prompt}` },
	];

	let input = 0, output = 0, cacheRead = 0, reply = '';
	const cost = () => {
		const [pi, po, pc] = PRICES[model] ?? [0, 0, 0];
		return (input * pi + output * po + cacheRead * pc) / 1e6;
	};
	try {
		client ??= new Anthropic();
		const runner = client.beta.messages.toolRunner({
			model,
			max_tokens: 16000,
			max_iterations: 16,
			system: [{ type: 'text', text: SYSTEM_PROMPT, cache_control: { type: 'ephemeral' } }],
			tools,
			messages,
			output_config: { effort: (process.env.DESK_AGENT_EFFORT as 'low' | 'medium' | 'high') || 'medium' },
			...(FALLBACK_MODELS.has(model) ? { betas: ['server-side-fallback-2026-07-01'], fallbacks: 'default' as const } : {}),
		});
		for await (const message of runner) {
			input += message.usage.input_tokens + (message.usage.cache_creation_input_tokens ?? 0);
			cacheRead += message.usage.cache_read_input_tokens ?? 0;
			output += message.usage.output_tokens;
			if (message.stop_reason === 'refusal') {
				reply = 'I can’t help with that one.';
				break;
			}
			const text = message.content.flatMap((b) => (b.type === 'text' ? [b.text] : [])).join('\n').trim();
			if (text) {
				reply = text;
				if (message.stop_reason === 'tool_use') opts.emit({ type: 'text', text });
			}
		}
		const costUsd = cost();
		reply ||= steps.length ? 'Done.' : 'I had nothing to change.';
		await finishRun(runId, { reply, steps, status: 'done', inputTokens: input + cacheRead, outputTokens: output, costUsd });
		opts.emit({ type: 'done', runId, reply, costUsd, inputTokens: input + cacheRead, outputTokens: output });
	} catch (e) {
		const message =
			e instanceof Anthropic.AuthenticationError ? 'The desk’s Anthropic API key is missing or wrong. Ask an admin to check ANTHROPIC_API_KEY.'
			: e instanceof Anthropic.RateLimitError ? 'Nomi is rate-limited right now. Try again in a minute.'
			: e instanceof Anthropic.APIError ? `Nomi couldn’t finish (${e.status ?? 'error'}). Anything listed above was already saved.`
			: 'Nomi couldn’t finish. Anything listed above was already saved.';
		console.error('agent run', runId, e);
		await finishRun(runId, { reply: message, steps, status: 'error', inputTokens: input + cacheRead, outputTokens: output, costUsd: cost() });
		opts.emit({ type: 'error', message });
	}
}
