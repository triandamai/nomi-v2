import { invalidateAll } from '$app/navigation';
import type { AgentRun, AgentStep } from '$lib/domain/types';

export type Turn = {
	prompt: string;
	steps: AgentStep[];
	progress: string;
	reply: string;
	status: 'running' | 'done' | 'error';
	costUsd?: number;
	tokens?: number;
};

/** The conversation with Nomi in this tab; it stays while you move between pages. */
export const agent = $state({
	turns: [] as Turn[],
	running: false,
	configured: null as boolean | null,
	model: '',
	history: [] as AgentRun[],
});

export async function loadAgentInfo() {
	try {
		const r = await fetch('/api/agent');
		if (!r.ok) return;
		const j = await r.json();
		agent.configured = j.configured;
		agent.model = j.model;
		agent.history = j.runs;
	} catch {}
}

export async function ask(prompt: string) {
	const text = prompt.trim();
	if (!text || agent.running) return;
	const history = agent.turns
		.filter((t) => t.status === 'done')
		.slice(-4)
		.flatMap((t) => [
			{ role: 'user' as const, text: t.prompt },
			{ role: 'assistant' as const, text: t.reply },
		]);
	agent.turns.push({ prompt: text, steps: [], progress: '', reply: '', status: 'running' });
	const turn = agent.turns[agent.turns.length - 1];
	agent.running = true;
	try {
		const res = await fetch('/api/agent', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ prompt: text, history }) });
		if (!res.ok || !res.body) {
			const j = await res.json().catch(() => ({}));
			turn.status = 'error';
			turn.reply = j.message ?? 'Nomi couldn’t start. Try again.';
			return;
		}
		const reader = res.body.getReader();
		const decoder = new TextDecoder();
		let buf = '';
		for (;;) {
			const { value, done } = await reader.read();
			if (done) break;
			buf += decoder.decode(value, { stream: true });
			let nl: number;
			while ((nl = buf.indexOf('\n')) >= 0) {
				const line = buf.slice(0, nl).trim();
				buf = buf.slice(nl + 1);
				if (!line) continue;
				const e = JSON.parse(line);
				if (e.type === 'step') {
					turn.steps.push(e.step);
					// Something changed in the desk: show it now, not at the end.
					if (e.step.href) invalidateAll();
				} else if (e.type === 'text') turn.progress = e.text;
				else if (e.type === 'done') {
					turn.status = 'done';
					turn.reply = e.reply;
					turn.costUsd = e.costUsd;
					turn.tokens = e.inputTokens + e.outputTokens;
				} else if (e.type === 'error') {
					turn.status = 'error';
					turn.reply = e.message;
				}
			}
		}
		if (turn.status === 'running') {
			turn.status = 'error';
			turn.reply = 'The connection dropped. Anything listed above was already saved.';
		}
	} catch {
		turn.status = 'error';
		turn.reply = 'You seem to be offline. Anything listed above was already saved.';
	} finally {
		agent.running = false;
		await invalidateAll();
		loadAgentInfo();
	}
}
