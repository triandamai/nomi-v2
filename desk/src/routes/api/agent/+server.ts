import { error, json } from '@sveltejs/kit';
import { body } from '$lib/server/api';
import { agentConfigured, agentModel, runAgent, type AgentEvent } from '$lib/server/agent/run';
import { recentRuns, runsInLastHour } from '$lib/server/repo';
import type { RequestHandler } from './$types';

const PER_HOUR = 20;

/** The team's recent requests to Nomi, newest first. */
export const GET: RequestHandler = async () => json({ configured: agentConfigured(), model: agentModel(), runs: await recentRuns(20) });

/** Ask Nomi. Streams one JSON event per line while it works: start, step…, text…, done or error. */
export const POST: RequestHandler = async ({ request, locals }) => {
	const user = locals.user!;
	if (!agentConfigured()) error(503, { message: 'Nomi isn’t connected yet. An admin needs to set NOMI_API_URL and NOMI_SUPPORT_KEY (a support key from Nomi Admin → Support) on the desk server.' });
	const b = await body(request);
	const prompt = typeof b.prompt === 'string' ? b.prompt.trim().slice(0, 4000) : '';
	if (!prompt) error(400, { message: 'Tell Nomi what you need.' });
	if ((await runsInLastHour(user.id)) >= PER_HOUR) error(429, { message: `That’s ${PER_HOUR} requests this hour. Nomi takes a breather; try again later.` });
	const history = (Array.isArray(b.history) ? b.history : [])
		.filter((h): h is { role: 'user' | 'assistant'; text: string } => !!h && (h.role === 'user' || h.role === 'assistant') && typeof h.text === 'string')
		.map((h) => ({ role: h.role, text: h.text.slice(0, 4000) }));

	const encoder = new TextEncoder();
	const stream = new ReadableStream({
		async start(controller) {
			const emit = (e: AgentEvent) => {
				try {
					controller.enqueue(encoder.encode(JSON.stringify(e) + '\n'));
				} catch {
					// The person closed the panel; the run still finishes and is saved.
				}
			};
			await runAgent({ prompt, history, userId: user.id, memberId: user.memberId, actorName: user.name, emit });
			try {
				controller.close();
			} catch {}
		},
	});
	return new Response(stream, { headers: { 'content-type': 'application/x-ndjson; charset=utf-8', 'cache-control': 'no-store', 'x-accel-buffering': 'no' } });
};
