import { applyStreamEvent, emptyStream, type LiveReply } from './liveReply';
import type { ChatEvent } from './events';

// The turn in progress, from the chat's live feed: from the moment the person sends until every
// turn running in the chat has ended. It holds the reply as it streams (thinking, then text), who
// is answering and what they're doing, how long it's been going, and how it ended when it ended
// short of a message (stopped by the person, or cut off with the provider's reason). Pure: the
// page feeds it events and the clock. Logic from the old app's ChatThread (its live handling).

export type Phase = { phase: string; detail: string | null; subject: string | null };

export type LiveActivityStep = {
	by: string;
	tool: string;
	target?: string;
	kind: 'read' | 'edit' | 'run' | 'search' | 'think' | 'check';
};

const KINDS: Record<string, LiveActivityStep['kind']> = {
	write_file: 'edit',
	write_files: 'edit',
	edit_file: 'edit',
	delete_file: 'edit',
	run_command: 'run',
	web_search: 'search',
	search_files: 'search',
	read_file: 'read',
	read_web_page: 'read',
	read_guide: 'read',
	list_files: 'read',
	list_project_media: 'read',
};

function phaseToActivity(by: string, phase: string, detail: string | null, subject: string | null): LiveActivityStep | null {
	if (phase === 'running_command') return { by, tool: 'run_command', target: detail ?? subject ?? undefined, kind: 'run' };
	if (phase === 'calling_tool' && detail) return { by, tool: detail, target: subject ?? undefined, kind: KINDS[detail] ?? 'think' };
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
	turnId: string;
	reply: LiveReply;
	waitingFor: string[];
	finalMessage: string | null;
	missedSome: boolean;
};

export type Settling = { key: string; agent: string | null; text: string; waitingFor: string[] };

type SavedMessage = { id: string; sender: 'user' | 'assistant'; content: string; agent_display_name: string | null };

export type LiveTurn = {
	/** Sent, and no turn has said anything yet. */
	pending: boolean;
	/** Turns streaming into this chat right now (the person's own, a hand-off, a scheduled run). */
	openTurns: string[];
	/** When the person sent, or the first turn spoke. */
	startedAt: number | null;
	/** Who's answering (a crew member Nomi handed it to). */
	agent: string | null;
	streams: AgentStream[];
	settling: Settling[];
	/** The agent sessions working this turn: who, on what model (said with its thinking phase), and since when. */
	sessions: Record<string, { agent: string; model: string | null; startedAt: number }>;
	phase: Phase | null;
	/** Tool/phase steps observed live during the current turn for ThinkingTimeline. */
	activities: LiveActivityStep[];
	quietSince: number | null;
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
	agent: null,
	streams: [],
	settling: [],
	sessions: {},
	phase: null,
	activities: [],
	quietSince: null,
	stopRequested: false,
	end: null,
	tokens: null,
});

export const isWorking = (turn: LiveTurn) => turn.pending || turn.openTurns.length > 0;

const isOpen = (turn: LiveTurn, stream: AgentStream) => turn.openTurns.includes(stream.key);
const hasText = (stream: AgentStream) => stream.reply.text.trim() !== '';
const NIL_MESSAGE = '00000000-0000-0000-0000-000000000000';

export function mainStream(turn: LiveTurn): AgentStream | null {
	const open = turn.end ? undefined : turn.streams.find((stream) => isOpen(turn, stream));
	return open ?? turn.streams.findLast(hasText) ?? turn.streams.findLast((stream) => stream.agent === null || stream.agent === turn.agent) ?? null;
}

export function otherStreams(turn: LiveTurn): AgentStream[] {
	const main = mainStream(turn);
	return turn.streams.filter((stream) => stream !== main && (isOpen(turn, stream) || hasText(stream)));
}

/** The person sent a message: a new turn is on its way. */
export function turnSent(turn: LiveTurn, now: number): LiveTurn {
	const fresh = { ...idleTurn(), pending: true, startedAt: now, quietSince: now };
	if (turn.end || turn.stopRequested || turn.openTurns.length === 0) return fresh;
	return { ...fresh, agent: turn.agent, openTurns: turn.openTurns, streams: turn.streams, settling: turn.settling, sessions: turn.sessions, activities: turn.activities };
}

/** The supervisor answered a stop: nothing more is coming, and what was written stays as stopped. */
export function turnStopped(turn: LiveTurn, now: number): LiveTurn {
	return {
		...turn,
		pending: false,
		openTurns: [],
		phase: null,
		activities: [],
		stopRequested: true,
		end: turn.streams.some(hasText) ? { status: 'stopped', elapsedMs: now - (turn.startedAt ?? now), reason: '' } : null,
	};
}

type Tagged = Record<string, { text?: unknown; input_tokens?: unknown; output_tokens?: unknown } | undefined>;

function newStream(turn: LiveTurn, event: Extract<ChatEvent, { kind: 'Delta' }>, now: number): AgentStream {
	const session = event.agent_session_id ? turn.sessions[event.agent_session_id] : undefined;
	return {
		key: event.agent_session_id ?? event.turn_job_id,
		agent: session?.agent ?? turn.agent,
		model: session?.model ?? null,
		startedAt: session?.startedAt ?? turn.startedAt ?? now,
		thinking: '',
		thinkingStartedAt: null,
		thoughtFor: null,
		paused: false,
		turnId: event.turn_job_id,
		reply: emptyStream(),
		waitingFor: [],
		finalMessage: null,
		missedSome: false,
	};
}

function withDelta(turn: LiveTurn, event: Extract<ChatEvent, { kind: 'Delta' }>, now: number): Pick<LiveTurn, 'streams' | 'settling'> {
	const streams = turn.end ? turn.streams.map((each) => (isOpen(turn, each) ? each : { ...each, reply: emptyStream(), waitingFor: [] })) : turn.streams;
	const key = event.agent_session_id ?? event.turn_job_id;
	const found = streams.find((each) => each.key === key);
	const before = found ?? newStream(turn, event, now);
	const isNextReply = before.reply.ended || before.turnId !== event.turn_job_id;
	const reply = applyStreamEvent(isNextReply ? { ...before.reply, ended: true } : before.reply, event.event);
	if (!found && reply === before.reply) return { streams, settling: turn.settling };

	const tagged = (event.event ?? {}) as Tagged;
	const thought = typeof tagged.ThinkingDelta?.text === 'string' ? tagged.ThinkingDelta.text : null;
	const nextCall = isNextReply && !reply.ended;
	const next: AgentStream = {
		...before,
		turnId: event.turn_job_id,
		reply,
		waitingFor: nextCall ? [] : before.waitingFor,
		finalMessage: nextCall ? null : before.finalMessage,
		missedSome: nextCall ? false : before.missedSome,
		paused: reply.ended,
		...(thought !== null && {
			thinking: before.thinking + (before.paused && before.thinking ? '\n\n' : '') + thought,
			thinkingStartedAt: before.thinkingStartedAt ?? now,
			thoughtFor: now - (before.thinkingStartedAt ?? now),
		}),
	};
	const settling =
		nextCall && hasText(before) && before.waitingFor.length > 0
			? [...turn.settling, { key: `${key}:${before.waitingFor[0]}`, agent: before.agent, text: before.reply.text, waitingFor: before.waitingFor }]
			: turn.settling;
	return { streams: found ? streams.map((each) => (each === found ? next : each)) : [...streams, next], settling };
}

const emptied: Pick<AgentStream, 'reply' | 'waitingFor' | 'missedSome'> = { reply: { ...emptyStream(), ended: true }, waitingFor: [], missedSome: false };
const plain = (content: string) => content.replace(/^💭\s*/, '').trim();

export function messageLanded(turn: LiveTurn, message: SavedMessage): LiveTurn {
	if (turn.end) return turn;
	const isReply = message.sender === 'assistant' && !message.content.startsWith('🧠');
	const isCopyOf = (agent: string | null, text: string, waitingFor: string[]) =>
		isReply && waitingFor.includes(message.id) && (agent === null || message.agent_display_name === null || agent === message.agent_display_name || plain(message.content) === text.trim());
	const loaded = (waitingFor: string[]) => waitingFor.filter((id) => id !== message.id);

	return {
		...turn,
		settling: turn.settling
			.filter((item) => !isCopyOf(item.agent, item.text, item.waitingFor))
			.map((item) => ({ ...item, waitingFor: loaded(item.waitingFor) }))
			.filter((item) => item.waitingFor.length > 0),
		streams: turn.streams.map((stream) => {
			if (isReply && stream.missedSome && hasText(stream) && plain(message.content).startsWith(stream.reply.text.trim())) return { ...stream, ...emptied };
			if (!stream.waitingFor.includes(message.id)) return stream;
			const whole = stream.reply.ended || plain(message.content) === stream.reply.text.trim();
			if (stream.finalMessage === message.id || (whole && isCopyOf(stream.agent, stream.reply.text, stream.waitingFor))) return { ...stream, ...emptied };
			const waitingFor = loaded(stream.waitingFor);
			const nothingComes = waitingFor.length === 0 && !stream.missedSome && !turn.openTurns.includes(stream.turnId);
			return nothingComes ? { ...stream, ...emptied } : { ...stream, waitingFor };
		}),
	};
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
				...withDelta(turn, event, now),
				end: null,
				quietSince: null,
				phase: turn.phase?.phase === 'slow' ? { ...turn.phase, phase: 'thinking' } : turn.phase,
				tokens,
			};
		}
		case 'TurnCompleted': {
			const closed = { ...closeTurn(turn, event.turn_job_id), stopRequested: false };
			if (turn.end) return closed;
			const posted = event.message_id !== NIL_MESSAGE;
			return {
				...closed,
				streams: turn.streams.map((stream) => {
					if (stream.turnId !== event.turn_job_id || !hasText(stream)) return stream;
					if (posted) return { ...stream, reply: { ...stream.reply, ended: true }, waitingFor: [event.message_id], finalMessage: event.message_id };
					return stream.waitingFor.length > 0 ? stream : { ...stream, reply: emptyStream() };
				}),
			};
		}
		case 'TurnFailed': {
			const closed = closeTurn(turn, event.turn_job_id);
			// Cut off part-way: what was written stays, with the reason the server gave. With nothing
			// written, the failure notice it posts in the chat says it instead.
			const cut = turn.streams.some((stream) => stream.turnId === event.turn_job_id && hasText(stream));
			if (cut && !turn.stopRequested) {
				return { ...closed, end: { status: 'interrupted', elapsedMs: now - (turn.startedAt ?? now), reason: event.error } };
			}
			return { ...closed, stopRequested: false };
		}
		case 'MessageCreated':
			if (turn.end) return turn;
			return { ...turn, streams: turn.streams.map((stream) => (hasText(stream) ? { ...stream, waitingFor: [...stream.waitingFor, event.message_id] } : stream)) };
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
			const nextStep = phaseToActivity(event.agent_session_id, event.phase, event.detail ?? null, event.subject ?? null);
			const prevActivities = turn.activities;
			const last = prevActivities.findLast((step) => step.by === event.agent_session_id);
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
				streams: turn.streams.map((stream) =>
					stream.key === event.agent_session_id
						? { ...stream, agent: agent ?? stream.agent, model: model ?? stream.model, reply: event.phase === 'thinking' ? { ...stream.reply, ended: true } : stream.reply }
						: stream,
				),
				agent: event.agent_display_name ?? turn.agent,
				phase: isWaiting ? null : { phase: event.phase, detail: event.detail ?? null, subject: event.subject ?? null },
				activities,
				quietSince: event.phase === 'thinking' ? now : null,
				startedAt: isWaiting ? turn.startedAt : (turn.startedAt ?? now),
			};
		}
		case 'ChatSettled':
			return { ...turn, pending: false, openTurns: [], phase: null };
		default:
			return turn;
	}
}

export function turnResumed(turn: LiveTurn): LiveTurn {
	if (turn.end) return turn;
	return {
		...turn,
		pending: false,
		openTurns: [],
		phase: null,
		quietSince: null,
		streams: turn.streams.map((stream) => (hasText(stream) ? { ...stream, missedSome: true, reply: { ...stream.reply, ended: true } } : stream)),
	};
}

export function turnCaughtUp(turn: LiveTurn): LiveTurn {
	return { ...turn, settling: [], streams: turn.streams.map((stream) => (stream.missedSome && !isOpen(turn, stream) ? { ...stream, ...emptied } : stream)) };
}

const SLOW_AFTER_MS = 8000;

export function turnTrouble(turn: LiveTurn, connected: boolean, now: number): 'none' | 'slow' | 'retrying' | 'offline' {
	if (!isWorking(turn)) return 'none';
	if (!connected) return 'offline';
	if (turn.phase?.phase === 'retrying') return 'retrying';
	if (turn.phase?.phase === 'slow') return 'slow';
	return turn.quietSince !== null && now - turn.quietSince > SLOW_AFTER_MS ? 'slow' : 'none';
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
