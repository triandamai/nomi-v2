import type { AgentStep } from '$lib/domain/types';
import { fmtDate, today } from '$lib/domain/dates';
import { finishRun, startRun } from '../repo';
import { callGateway, gatewayConfigured, GatewayError } from './gateway';
import { agentLoop, type Message } from './loop';
import { getPortalAiSettings } from './portal-ai';
import { SYSTEM_PROMPT } from './prompt';
import { deskTools } from './tools';

/** Nomi runs on the model chosen in Nomi Admin, reached through the backend's LLM gateway. */
export const agentConfigured = gatewayConfigured;
let lastModel = '';
export const agentModel = () => lastModel || 'Model from Nomi Admin';

export type AgentEvent =
	| { type: 'start'; runId: number }
	| { type: 'step'; step: AgentStep }
	| { type: 'text'; text: string }
	| { type: 'done'; runId: number; reply: string; model: string; inputTokens: number; outputTokens: number }
	| { type: 'error'; message: string };

type History = { role: 'user' | 'assistant'; text: string }[];

export async function runAgent(opts: { prompt: string; history: History; userId: number; memberId: number | null; actorName: string; emit: (e: AgentEvent) => void }) {
	const runId = await startRun(opts.userId, opts.memberId, opts.prompt, lastModel);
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

	// Earlier exchanges in this panel, as plain text; the conversation starts with the person.
	const history: Message[] = opts.history.slice(-8).map((h) => ({ role: h.role, content: [{ type: 'text', text: h.text }] }));
	while (history[0]?.role === 'assistant') history.shift();
	const day = today();
	const messages: Message[] = [
		...history,
		{ role: 'user', content: [{ type: 'text', text: `(${fmtDate(day, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })}, asked by ${opts.actorName})\n\n${opts.prompt}` }] },
	];
	// Two user turns in a row (a failed earlier turn) are merged, as providers expect alternation.
	const merged = messages.reduce<Message[]>((acc, m) => {
		const prev = acc.at(-1);
		if (prev && prev.role === m.role) prev.content.push(...m.content);
		else acc.push({ role: m.role, content: [...m.content] });
		return acc;
	}, []);

	try {
		const aiSettings = await getPortalAiSettings();
		const r = await agentLoop({
			call: (req) => callGateway({ ...req, admin_model_id: aiSettings.adminModelId ?? undefined }),
			system: SYSTEM_PROMPT,
			tools,
			messages: merged,
			onProgress: (text) => opts.emit({ type: 'text', text }),
		});
		lastModel = r.model || lastModel;
		const reply = r.stoppedEarly ? `${r.reply ? r.reply + '\n\n' : ''}I stopped after ${r.turns} steps. Everything listed above was saved; ask me to carry on if there’s more.` : r.reply || (steps.length ? 'Done.' : 'I had nothing to change.');
		await finishRun(runId, { reply, steps, status: 'done', inputTokens: r.usage.input, outputTokens: r.usage.output, costUsd: 0, model: r.model });
		opts.emit({ type: 'done', runId, reply, model: r.model, inputTokens: r.usage.input, outputTokens: r.usage.output });
	} catch (e) {
		const message = e instanceof GatewayError ? e.message : 'Nomi couldn’t finish. Anything listed above was already saved.';
		console.error('agent run', runId, e);
		await finishRun(runId, { reply: message, steps, status: 'error', inputTokens: 0, outputTokens: 0, costUsd: 0 });
		opts.emit({ type: 'error', message });
	}
}
