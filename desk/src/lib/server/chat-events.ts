import type { ChatCall } from '$lib/domain/types';
import { sql } from './db';

export type ChatStreamEvent =
	| {
			type: 'message:new';
			channelId: number;
			messageId: number;
			parentId: number | null;
			authorId: number | null;
			botName?: string | null;
			senderName?: string;
			channelName?: string;
			channelKind?: 'public' | 'private' | 'dm' | 'group_dm';
			snippet?: string;
			mentionedMemberIds?: number[];
			mentionChannel?: boolean;
			clientId?: string;
	  }
	| { type: 'message:update'; channelId: number; messageId: number; parentId: number | null }
	| { type: 'message:delete'; channelId: number; messageId: number; parentId: number | null }
	| { type: 'reaction'; channelId: number; messageId: number; parentId: number | null }
	| { type: 'channel:update'; channelId: number }
	| { type: 'typing'; channelId: number; parentId: number | null; memberId: number }
	| { type: 'bot:thinking'; channelId: number; parentId: number | null; botName: string; active: boolean }
	| { type: 'presence'; onlineMemberIds: number[] }
	| { type: 'call:update'; channelId: number; call: ChatCall | null };

type Subscriber = {
	memberId: number;
	send: (ev: ChatStreamEvent) => void;
};

const subscribers = new Set<Subscriber>();
const presenceMap = new Map<number, number>();
const ONLINE_TTL_MS = 75_000;

let pgListening = false;
let pgListenStarting = false;

function broadcastLocal(ev: ChatStreamEvent) {
	for (const sub of subscribers) {
		try {
			sub.send(ev);
		} catch {
			subscribers.delete(sub);
		}
	}
}

export function touchPresence(memberId: number) {
	if (!memberId) return;
	const wasOnline = isOnline(memberId);
	presenceMap.set(memberId, Date.now());
	if (!wasOnline) {
		broadcastLocal({ type: 'presence', onlineMemberIds: getOnlineMemberIds() });
	}
}

export function isOnline(memberId: number): boolean {
	const ts = presenceMap.get(memberId);
	return ts !== undefined && Date.now() - ts < ONLINE_TTL_MS;
}

export function getOnlineMemberIds(): number[] {
	const now = Date.now();
	const out: number[] = [];
	for (const [id, ts] of presenceMap.entries()) {
		if (now - ts < ONLINE_TTL_MS) {
			out.push(id);
		} else {
			presenceMap.delete(id);
		}
	}
	return out.sort((a, b) => a - b);
}

async function ensurePgListener() {
	if (pgListening || pgListenStarting) return;
	pgListenStarting = true;
	try {
		await sql().listen(
			'chat_events',
			(payload) => {
				try {
					const parsed = JSON.parse(payload) as ChatStreamEvent;
					broadcastLocal(parsed);
				} catch {
					// Ignore malformed notify payloads.
				}
			},
			() => {
				pgListening = true;
			},
		);
		pgListening = true;
	} catch {
		pgListening = false;
	} finally {
		pgListenStarting = false;
	}
}

export function subscribeChatEvents(memberId: number, send: (ev: ChatStreamEvent) => void): () => void {
	const sub: Subscriber = { memberId, send };
	subscribers.add(sub);
	touchPresence(memberId);
	void ensurePgListener();
	return () => {
		subscribers.delete(sub);
	};
}

export async function publishChatEvent(ev: ChatStreamEvent): Promise<void> {
	if (ev.type === 'typing' || ev.type === 'presence') {
		broadcastLocal(ev);
		return;
	}
	try {
		await sql()`SELECT pg_notify('chat_events', ${JSON.stringify(ev)})`;
		if (!pgListening) {
			broadcastLocal(ev);
		}
	} catch {
		broadcastLocal(ev);
	}
}
