import { browser } from '$app/environment';
import type { ChatMessage, ChatOverview } from '$lib/domain/types';

const LAST_CHANNEL_KEY = 'nomi-portal-last-chat-channel';

export type IncomingChatEvent =
	| { type: 'message:new'; channelId: number; messageId: number; parentId: number | null; authorId: number | null; clientId?: string }
	| { type: 'message:update'; channelId: number; messageId: number; parentId: number | null }
	| { type: 'message:delete'; channelId: number; messageId: number; parentId: number | null }
	| { type: 'reaction'; channelId: number; messageId: number; parentId: number | null }
	| { type: 'channel:update'; channelId: number }
	| { type: 'typing'; channelId: number; parentId: number | null; memberId: number }
	| { type: 'presence'; onlineMemberIds: number[] };

type Listener = (ev: IncomingChatEvent) => void;
const listeners = new Set<Listener>();

export const chatUi = $state({
	overview: {
		channels: [],
		totalUnread: 0,
		totalMentions: 0,
		onlineMemberIds: [],
		recentPreview: [],
	} as ChatOverview,
	connected: false,
	lastChannelId: null as number | null,
	typing: {} as Record<string, Record<number, number>>, // key = `${channelId}:${parentId ?? 0}`, value = { memberId: expiresAt }
	newChannelModal: false,
	newDmModal: false,
	issueFromMessage: null as null | { message: ChatMessage; defaultProjectId?: number | null },
	lightbox: null as null | { url: string; title: string },
});

let sse: EventSource | null = null;
let presenceTimer: ReturnType<typeof setInterval> | undefined;
let typingSweepTimer: ReturnType<typeof setInterval> | undefined;
let refreshTimer: ReturnType<typeof setTimeout> | undefined;
let started = false;

export function syncChatOverview(ov: ChatOverview) {
	chatUi.overview = ov;
}

export function rememberLastChannel(id: number) {
	chatUi.lastChannelId = id;
	if (!browser) return;
	try {
		localStorage.setItem(LAST_CHANNEL_KEY, String(id));
	} catch {}
}

export function getPreferredChatHref(): string {
	if (chatUi.lastChannelId && chatUi.overview.channels.some((c) => c.id === chatUi.lastChannelId)) {
		return `/chat/${chatUi.lastChannelId}`;
	}
	const general = chatUi.overview.channels.find((c) => c.slug === 'general') ?? chatUi.overview.channels[0];
	return general ? `/chat/${general.id}` : '/chat';
}

export async function refreshChatOverview() {
	if (!browser) return;
	try {
		const res = await fetch('/api/chat/overview');
		if (res.ok) {
			chatUi.overview = (await res.json()) as ChatOverview;
		}
	} catch {}
}

function scheduleOverviewRefresh() {
	clearTimeout(refreshTimer);
	refreshTimer = setTimeout(() => {
		void refreshChatOverview();
	}, 220);
}

export function onChatEvent(fn: Listener): () => void {
	listeners.add(fn);
	return () => listeners.delete(fn);
}

export function getTypingMemberIds(channelId: number, parentId: number | null, excludeMemberId?: number | null): number[] {
	const key = `${channelId}:${parentId ?? 0}`;
	const bucket = chatUi.typing[key];
	if (!bucket) return [];
	const now = Date.now();
	return Object.entries(bucket)
		.filter(([id, exp]) => exp > now && Number(id) !== excludeMemberId)
		.map(([id]) => Number(id));
}

export function initChatRealtime() {
	if (!browser || started) return () => {};
	started = true;

	try {
		const saved = Number(localStorage.getItem(LAST_CHANNEL_KEY));
		if (Number.isInteger(saved) && saved > 0) chatUi.lastChannelId = saved;
	} catch {}

	const connect = () => {
		if (sse) sse.close();
		sse = new EventSource('/api/chat/stream');
		sse.addEventListener('ready', (e) => {
			chatUi.connected = true;
			try {
				const d = JSON.parse((e as MessageEvent).data) as { onlineMemberIds?: number[] };
				if (d.onlineMemberIds) {
					chatUi.overview = { ...chatUi.overview, onlineMemberIds: d.onlineMemberIds };
				}
			} catch {}
		});
		sse.addEventListener('chat', (e) => {
			try {
				const ev = JSON.parse((e as MessageEvent).data) as IncomingChatEvent;
				if (ev.type === 'presence') {
					chatUi.overview = { ...chatUi.overview, onlineMemberIds: ev.onlineMemberIds };
				} else if (ev.type === 'typing') {
					const key = `${ev.channelId}:${ev.parentId ?? 0}`;
					chatUi.typing = {
						...chatUi.typing,
						[key]: { ...(chatUi.typing[key] ?? {}), [ev.memberId]: Date.now() + 3500 },
					};
				} else {
					scheduleOverviewRefresh();
				}
				for (const fn of listeners) fn(ev);
			} catch {}
		});
		sse.onerror = () => {
			chatUi.connected = false;
		};
	};

	connect();

	const pingPresence = () => {
		if (document.visibilityState === 'visible') {
			void fetch('/api/chat/presence', { method: 'POST' }).catch(() => {});
		}
	};
	pingPresence();
	presenceTimer = setInterval(pingPresence, 45_000);
	typingSweepTimer = setInterval(() => {
		const now = Date.now();
		let dirty = false;
		const next: Record<string, Record<number, number>> = {};
		for (const [k, bucket] of Object.entries(chatUi.typing)) {
			const kept: Record<number, number> = {};
			for (const [mid, exp] of Object.entries(bucket)) {
				if (exp > now) kept[Number(mid)] = exp;
				else dirty = true;
			}
			if (Object.keys(kept).length) next[k] = kept;
		}
		if (dirty) chatUi.typing = next;
	}, 1500);

	const onVis = () => {
		if (document.visibilityState === 'visible') {
			pingPresence();
			void refreshChatOverview();
		}
	};
	document.addEventListener('visibilitychange', onVis);

	return () => {
		started = false;
		document.removeEventListener('visibilitychange', onVis);
		clearInterval(presenceTimer);
		clearInterval(typingSweepTimer);
		clearTimeout(refreshTimer);
		sse?.close();
		sse = null;
	};
}

let lastTypingSent = 0;
export function notifyTyping(channelId: number, parentId: number | null = null) {
	const now = Date.now();
	if (now - lastTypingSent < 2000) return;
	lastTypingSent = now;
	void fetch('/api/chat/typing', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ channelId, parentId }),
	}).catch(() => {});
}
