import { applyStreamEvent, emptyStream, type LiveReply } from './liveReply';
import type { ChatEvent } from './events';

// The turn in progress, from the chat's live feed: from the moment the person sends until every
// turn running in the chat has ended. It holds the reply as it streams (thinking, then text), who
// is answering and what they're doing, how long it's been going, and how it ended when it ended
// short of a message (stopped by the person, or cut off with the provider's reason). Pure: the
// page feeds it events and the clock. Logic from the old app's ChatThread (its live handling).

export type Phase = { phase: string; detail: string | null; subject: string | null };

export type LiveActivityStep = {
	tool: string;
	target?: string;
	kind: 'read' | 'edit' | 'run' | 'search' | 'think' | 'check';
};

function phaseToActivity(phase: string, detail: string | null, subject: string | null): LiveActivityStep | null {
	if (phase === 'waiting' || phase === 'writing_reply' || phase === 'retrying') return null;
	if (phase === 'running_command') {
		return { tool: 'Ran', target: detail ?? subject ?? 'command', kind: 'run' };
	}
	if (phase === 'calling_tool' && detail) {
		const kind: LiveActivityStep['kind'] =
			detail === 'write_file' || detail === 'write_files' || detail === 'edit_file' || detail === 'delete_file'
				? 'edit'
				: detail === 'run_command'
					? 'run'
					: detail === 'web_search' || detail === 'search_files'
						? 'search'
						: detail === 'read_file' || detail === 'read_web_page' || detail === 'list_files'
							? 'read'
							: 'think';
		const label =
			detail === 'write_file' || detail === 'write_files'
				? 'Writing'
				: detail === 'edit_file'
					? 'Editing'
					: detail === 'delete_file'
						? 'Deleting'
						: detail === 'read_file'
							? 'Reading'
							: detail === 'web_search'
								? 'Searching web'
								: detail === 'search_files'
									? 'Searching files'
									: detail === 'run_command'
										? 'Running'
										: detail.replace(/_/g, ' ');
		return { tool: label, target: subject ?? undefined, kind };
	}
	return null;
}

/** One agent's thinking this turn, kept apart from the others working at the same time: keyed by
 * its agent session (or the turn, from a backend that doesn't say), all it has thought across its
 * tool steps, and how long that took from the first word to the last. */
export type AgentStream = {
	key: string;
	agent: string | null;
	model: string | null;
	startedAt: number;
	thinking: string;
	thinkingStartedAt: number | null;
	thoughtFor: number | null;
	/** Its last model call ended: what it thinks next starts a new paragraph. */
	paused: boolean;
};

export type LiveTurn = {
	/** Sent, and no turn has said anything yet. */
	pending: boolean;
	/** Turns streaming into this chat right now (the person's own, a hand-off, a scheduled run). */
	openTurns: string[];
	/** When the person sent, or the first turn spoke. */
	startedAt: number | null;
	reply: LiveReply;
	thinkingStartedAt: number | null;
	/** How long the thinking took, once the text started. */
	thoughtFor: number | null;
	/** Who's answering (a crew member Nomi handed it to). */
	agent: string | null;
	/** Each agent's thinking this turn, in the order they started. */
	streams: AgentStream[];
	/** The agent sessions working this turn: who, on what model (said with its thinking phase), and since when. */
	sessions: Record<string, { agent: string; model: string | null; startedAt: number }>;
	phase: Phase | null;
	/** Tool/phase steps observed live during the current turn for ThinkingTimeline. */
	activities?: LiveActivityStep[];
	/** The person stopped the crew: what streams after that is ignored. */
	stopRequested: boolean;
	/** The reply ended short of a message, with what was written kept. */
	end: { status: 'stopped' | 'interrupted'; elapsedMs: number; reason: string } | null;
	/** Accumulated live token usage for the current turn, when reported by stream Done events. */
	tokens?: { input: number; output: number } | null;
};

export const idleTurn = (): LiveTurn => ({
	pending: false,
	openTurns: [],
	startedAt: null,
	reply: emptyStream(),
	thinkingStartedAt: null,
	thoughtFor: null,
	agent: null,
	streams: [],
	sessions: {},
	phase: null,
	activities: [],
	stopRequested: false,
	end: null,
	tokens: null,
});

export const isWorking = (turn: LiveTurn) => turn.pending || turn.openTurns.length > 0;

/** The person sent a message: a new turn is on its way. */
export function turnSent(turn: LiveTurn, now: number): LiveTurn {
	return { ...idleTurn(), pending: true, startedAt: now, agent: turn.openTurns.length ? turn.agent : null };
}

/** The supervisor answered a stop: nothing more is coming, and what was written stays as stopped. */
export function turnStopped(turn: LiveTurn, now: number): LiveTurn {
	const written = turn.reply.text.trim() !== '';
	return {
		...turn,
		pending: false,
		openTurns: [],
		phase: null,
	activities: [],
		stopRequested: true,
		reply: written ? turn.reply : emptyStream(),
		end: written ? { status: 'stopped', elapsedMs: now - (turn.startedAt ?? now), reason: '' } : null,
	};
}

function withStream(turn: LiveTurn, event: Extract<ChatEvent, { kind: 'Delta' }>, now: number): AgentStream[] {
	const tagged = (event.event ?? {}) as Record<string, { text?: unknown } | undefined>;
	const thought = typeof tagged.ThinkingDelta?.text === 'string' ? tagged.ThinkingDelta.text : null;
	const ended = 'Done' in tagged;
	if (thought === null && !ended) return turn.streams;
	const key = event.agent_session_id ?? event.turn_job_id;
	const session = event.agent_session_id ? turn.sessions[event.agent_session_id] : undefined;
	const found = turn.streams.find((stream) => stream.key === key);
	if (!found && thought === null) return turn.streams;
	const stream: AgentStream = found ?? {
		key,
		agent: session?.agent ?? turn.agent,
		model: session?.model ?? null,
		startedAt: session?.startedAt ?? turn.startedAt ?? now,
		thinking: '',
		thinkingStartedAt: null,
		thoughtFor: null,
		paused: false,
	};
	const next: AgentStream =
		thought === null
			? { ...stream, paused: true }
			: {
					...stream,
					thinking: stream.thinking + (stream.paused && stream.thinking ? '\n\n' : '') + thought,
					thinkingStartedAt: stream.thinkingStartedAt ?? now,
					thoughtFor: now - (stream.thinkingStartedAt ?? now),
					paused: false,
				};
	return found ? turn.streams.map((each) => (each === found ? next : each)) : [...turn.streams, next];
}

/** Settles when nothing is left running. */
function closeTurn(turn: LiveTurn, id: string): LiveTurn {
	const openTurns = turn.openTurns.filter((open) => open !== id);
	return { ...turn, openTurns, pending: false, ...(openTurns.length === 0 && { phase: null }) };
}

export function applyChatEvent(turn: LiveTurn, event: ChatEvent, now: number): LiveTurn {
	switch (event.kind) {
		case 'Delta': {
			if (turn.stopRequested) return turn;
			const reply = applyStreamEvent(turn.end ? emptyStream() : turn.reply, event.event);
			const thinkingStartedAt = turn.thinkingStartedAt ?? (reply.thinking && !turn.reply.thinking ? now : null);
			const textStarted = reply.text !== '' && turn.reply.text === '';
			const donePayload = ((event.event ?? {}) as Record<string, Record<string, unknown> | undefined>).Done;
			const doneIn = typeof donePayload?.input_tokens === 'number' && Number.isFinite(donePayload.input_tokens) ? donePayload.input_tokens : 0;
			const doneOut = typeof donePayload?.output_tokens === 'number' && Number.isFinite(donePayload.output_tokens) ? donePayload.output_tokens : 0;
			const tokens =
				doneIn > 0 || doneOut > 0
					? { input: (turn.tokens?.input ?? 0) + doneIn, output: (turn.tokens?.output ?? 0) + doneOut }
					: turn.tokens ?? null;
			return {
				...turn,
				pending: false,
				openTurns: turn.openTurns.includes(event.turn_job_id) ? turn.openTurns : [...turn.openTurns, event.turn_job_id],
				startedAt: turn.startedAt ?? now,
				reply,
				streams: withStream(turn, event, now),
				end: null,
				thinkingStartedAt,
				thoughtFor: turn.thoughtFor ?? (textStarted && thinkingStartedAt !== null ? now - thinkingStartedAt : null),
				tokens,
			};
		}
		case 'TurnCompleted':
			return { ...closeTurn(turn, event.turn_job_id), reply: turn.end ? turn.reply : emptyStream(), stopRequested: false };
		case 'TurnFailed': {
			const closed = closeTurn(turn, event.turn_job_id);
			// Cut off part-way: what was written stays, with the reason the server gave. With nothing
			// written, the failure notice it posts in the chat says it instead.
			if (turn.reply.text.trim() && !turn.stopRequested) {
				return { ...closed, end: { status: 'interrupted', elapsedMs: now - (turn.startedAt ?? now), reason: event.error } };
			}
			return { ...closed, reply: emptyStream(), stopRequested: false };
		}
		case 'MessageCreated':
			// A posted message is what was streaming: the real one takes over.
			return turn.end ? turn : { ...turn, reply: emptyStream() };
		case 'AgentSessionStarted':
			if (turn.stopRequested) return turn;
			return {
				...turn,
				agent: event.agent_display_name,
				sessions: { ...turn.sessions, [event.agent_session_id]: { agent: event.agent_display_name, model: turn.sessions[event.agent_session_id]?.model ?? null, startedAt: now } },
				openTurns: turn.openTurns.includes(event.agent_session_id) ? turn.openTurns : [...turn.openTurns, event.agent_session_id],
				startedAt: turn.startedAt ?? now,
			};
		case 'AgentSessionEnded': {
			const openTurns = turn.openTurns.filter((id) => id !== event.agent_session_id);
			return { ...turn, openTurns, ...(openTurns.length === 0 && { phase: null }) };
		}
		case 'AgentPhaseChanged': {
			if (turn.stopRequested) return turn;
			const isWaiting = event.phase === 'waiting';
			const openTurns = isWaiting
				? turn.openTurns.filter((id) => id !== event.agent_session_id)
				: (turn.openTurns.includes(event.agent_session_id) ? turn.openTurns : [...turn.openTurns, event.agent_session_id]);
			const known = turn.sessions[event.agent_session_id];
			const agent = event.agent_display_name ?? known?.agent ?? turn.agent;
			const model = event.model ?? known?.model ?? null;
			const nextStep = phaseToActivity(event.phase, event.detail ?? null, event.subject ?? null);
			const prevActivities = turn.activities ?? [];
			const last = prevActivities.at(-1);
			const activities =
				isWaiting
					? prevActivities
					: nextStep && (!last || last.tool !== nextStep.tool || last.target !== nextStep.target)
						? [...prevActivities, nextStep]
						: prevActivities;
			return {
				...turn,
				openTurns,
				sessions: agent ? { ...turn.sessions, [event.agent_session_id]: { agent, model, startedAt: known?.startedAt ?? now } } : turn.sessions,
				streams: turn.streams.map((stream) => (stream.key === event.agent_session_id ? { ...stream, agent: agent ?? stream.agent, model: model ?? stream.model } : stream)),
				agent: event.agent_display_name ?? turn.agent,
				phase: isWaiting ? null : { phase: event.phase, detail: event.detail ?? null, subject: event.subject ?? null },
				activities,
				startedAt: isWaiting ? turn.startedAt : (turn.startedAt ?? now),
			};
		}
		case 'ChatSettled':
			return { ...turn, pending: false, openTurns: [], phase: null };
		default:
			return turn;
	}
}

/** Restores or updates active agent session activity on a turn. */
export function turnWithAgentActivity(
	turn: LiveTurn,
	session: { agent_session_id: string; agent_name: string; phase: string; detail: string | null },
	now: number,
): LiveTurn {
	const isWaiting = session.phase === 'waiting';
	const openTurns = isWaiting
		? turn.openTurns.filter((id) => id !== session.agent_session_id)
		: (turn.openTurns.includes(session.agent_session_id) ? turn.openTurns : [...turn.openTurns, session.agent_session_id]);
	return {
		...turn,
		openTurns,
		agent: session.agent_name,
		phase: isWaiting ? null : { phase: session.phase, detail: session.detail, subject: null },
		startedAt: turn.startedAt ?? now,
	};
}

/** The provider failed and the crew tries again on its own (phase `retrying`): which attempt, of
 * how many, and how long until it. An odd detail reads as now. */
export function retryInfo(detail: string | null, now: number): { attempt: number; max: number; seconds: number } {
	let attempt = 2;
	let max = 10;
	let seconds = 0;
	try {
		const parsed = JSON.parse(detail ?? '{}') as { attempt?: number; max?: number; retry_at?: string };
		attempt = parsed.attempt ?? attempt;
		max = parsed.max ?? max;
		if (parsed.retry_at) seconds = Math.max(0, Math.ceil((Date.parse(parsed.retry_at) - now) / 1000));
	} catch {
		// An older or odd detail: the generic wording still reads right.
	}
	return { attempt, max, seconds };
}
