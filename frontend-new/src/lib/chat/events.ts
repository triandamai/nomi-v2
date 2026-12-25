import type { DesignDrawingEvent } from '$lib/design/liveDrawing';
import { createLiveLink, type LinkSocket } from '$lib/live/link';

// The chat's own live feed (MQTT `session/{id}/stream`, relayed at /chat/:id/ws): the reply as
// it's written, turns ending, messages arriving, changing or leaving, the chat renamed or
// deleted, and what the crew is doing. Envelopes are nomi_realtime::StreamEnvelope. Missed events
// aren't replayed, so whoever listens reloads on every (re)connect (`opened`).

export type ChatEvent =
	| { kind: 'Delta'; turn_job_id: string; agent_session_id?: string | null; event: unknown }
	| { kind: 'TurnCompleted'; turn_job_id: string; message_id: string }
	| { kind: 'TurnFailed'; turn_job_id: string; error: string }
	| { kind: 'MessageCreated'; message_id: string }
	| { kind: 'MessageUpdated'; message_id: string }
	| { kind: 'MessagesDeleted'; message_ids: string[] }
	| { kind: 'SessionRenamed'; title: string }
	| { kind: 'SessionDeleted' }
	| { kind: 'ChatSettled'; outcome: string; waiting: string | null; agent: string | null }
	| { kind: 'AgentPhaseChanged'; agent_session_id: string; phase: string; detail: string | null; agent_display_name?: string; subject?: string; model?: string }
	| { kind: 'AgentSessionStarted'; agent_session_id: string; agent_type: string; agent_display_name: string }
	| { kind: 'AgentSessionEnded'; agent_session_id: string; reason: string }
	| { kind: 'AgentDelegationUpdated'; delegation_id: string }
	| { kind: 'PersonalityChanged' }
	/** The chat's line of asks changed: one started running or was moved up. */
	| { kind: 'QueueChanged' }
	/** Sora created or updated a design artifact (directions, preview, patch, or approval). */
	| { kind: 'DesignChanged'; tool: string }
	| DesignDrawingEvent
	| { kind: 'file_generating'; file_id: string; name: string; step: string; started_at: string }
	| { kind: 'file_ready'; file_id: string; name: string; mime: string; size: number; rows?: number; summary: string }
	| { kind: 'file_failed'; file_id: string; code: 'write_failed' | 'stopped' };

type Raw = Record<string, unknown>;
const text = (value: unknown): value is string => typeof value === 'string';
const optionalText = (value: unknown) => value === undefined || value === null || typeof value === 'string';
const number = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value);
const record = (value: unknown): value is Raw => typeof value === 'object' && value !== null && !Array.isArray(value);
const designPart = (value: unknown) => record(value) && record(value.node) && Array.isArray(value.path) && value.path.every((at) => Number.isInteger(at) && at >= 0);

/** Each kind's own fields, checked: a malformed envelope is dropped, never half-read. */
const SHAPES: Record<ChatEvent['kind'], (raw: Raw) => boolean> = {
	Delta: (raw) => text(raw.turn_job_id) && optionalText(raw.agent_session_id) && 'event' in raw,
	TurnCompleted: (raw) => text(raw.turn_job_id) && text(raw.message_id),
	TurnFailed: (raw) => text(raw.turn_job_id) && text(raw.error),
	MessageCreated: (raw) => text(raw.message_id),
	MessageUpdated: (raw) => text(raw.message_id),
	MessagesDeleted: (raw) => Array.isArray(raw.message_ids) && raw.message_ids.every(text),
	SessionRenamed: (raw) => text(raw.title),
	SessionDeleted: () => true,
	ChatSettled: (raw) => text(raw.outcome) && optionalText(raw.waiting) && optionalText(raw.agent),
	AgentPhaseChanged: (raw) => text(raw.phase) && optionalText(raw.detail) && optionalText(raw.agent_display_name) && optionalText(raw.subject) && optionalText(raw.model),
	AgentSessionStarted: (raw) => text(raw.agent_display_name),
	AgentSessionEnded: () => true,
	AgentDelegationUpdated: () => true,
	PersonalityChanged: () => true,
	QueueChanged: () => true,
	DesignChanged: (raw) => text(raw.tool),
	DesignDrawing: (raw) =>
		number(raw.version) && text(raw.direction_id) && text(raw.screen_id) && number(raw.step) && (raw.variables === undefined || record(raw.variables)) && Array.isArray(raw.parts) && raw.parts.every(designPart),
	file_generating: (raw) => text(raw.file_id) && text(raw.name) && text(raw.step) && text(raw.started_at),
	file_ready: (raw) => text(raw.file_id) && text(raw.name) && text(raw.mime) && number(raw.size) && (raw.rows === undefined || raw.rows === null || number(raw.rows)) && text(raw.summary),
	file_failed: (raw) => text(raw.file_id) && (raw.code === 'write_failed' || raw.code === 'stopped'),
};

/** One envelope from the feed, or null when it isn't one this build knows. */
export function parseChatEvent(data: unknown): ChatEvent | null {
	let raw: unknown;
	try {
		raw = JSON.parse(String(data));
	} catch {
		return null;
	}
	if (typeof raw !== 'object' || raw === null || Array.isArray(raw)) return null;
	const kind = (raw as Raw).kind;
	if (!text(kind) || !(kind in SHAPES)) return null;
	return SHAPES[kind as ChatEvent['kind']](raw as Raw) ? (raw as ChatEvent) : null;
}

export interface ChatHandlers {
	/** The feed opened; `resumed` after a drop. Either way, reload: nothing missed is replayed. */
	opened(resumed: boolean): void;
	event(event: ChatEvent): void;
	/** The server ended it for good: 4401 the sign-in is over, 4403/4404 the chat is gone. */
	lost(code: number): void;
	dropped?(): void;
}

type Options = { sessionId: string; handlers: ChatHandlers; openSocket?: (url: string) => LinkSocket };

/** Follows one chat's feed (reconnecting when it drops); returns the function that closes it. */
export function connectChat({ sessionId, handlers, openSocket = (url) => new WebSocket(url) }: Options): () => void {
	const url = `/chat/${encodeURIComponent(sessionId)}/ws`;
	const link = createLiveLink(
		{
			opened: (resumed) => handlers.opened(resumed),
			message(data) {
				const event = parseChatEvent(data);
				if (event) handlers.event(event);
			},
			lost: (code) => handlers.lost(code),
			dropped: () => handlers.dropped?.(),
		},
		() => openSocket(url),
	);
	return () => link.close();
}
