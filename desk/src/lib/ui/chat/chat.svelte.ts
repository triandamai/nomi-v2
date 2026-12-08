import { browser } from '$app/environment';
import { DEFAULT_NOTIFY_PREFS, evaluateMessageAlert } from '$lib/domain/notify';
import type { ChatCall, ChatChannelKind, ChatMessage, ChatNotificationPrefs, ChatOverview } from '$lib/domain/types';
import { installAudioUnlock, playNotificationSound } from './notify-sound';
import { registerPortalSw, updateAppBadge } from './push-client';

const LAST_CHANNEL_KEY = 'nomi-portal-last-chat-channel';

export type IncomingChatEvent =
	| {
			type: 'message:new';
			channelId: number;
			messageId: number;
			parentId: number | null;
			authorId: number | null;
			botName?: string | null;
			senderName?: string;
			channelName?: string;
			channelKind?: ChatChannelKind;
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

export type ChatToastData = {
	id: number;
	senderName: string;
	channelLabel: string;
	channelKind: ChatChannelKind;
	isBot: boolean;
	snippet: string;
	href: string;
};

type Listener = (ev: IncomingChatEvent) => void;
const listeners = new Set<Listener>();

export const chatUi = $state({
	overview: {
		channels: [],
		totalUnread: 0,
		totalMentions: 0,
		onlineMemberIds: [],
		calls: [],
		callsEnabled: false,
		recentPreview: [],
	} as ChatOverview,
	connected: false,
	lastChannelId: null as number | null,
	typing: {} as Record<string, Record<number, number>>,
	botThinking: {} as Record<string, string>,
	notifyPrefs: { ...DEFAULT_NOTIFY_PREFS } as ChatNotificationPrefs,
	chatToast: null as ChatToastData | null,
	newChannelModal: false,
	newDmModal: false,
	issueFromMessage: null as null | { message: ChatMessage; defaultProjectId?: number | null },
	lightbox: null as null | { url: string; title: string },
});

let sse: EventSource | null = null;
let presenceTimer: ReturnType<typeof setInterval> | undefined;
let typingSweepTimer: ReturnType<typeof setInterval> | undefined;
let refreshTimer: ReturnType<typeof setTimeout> | undefined;
let toastTimer: ReturnType<typeof setTimeout> | undefined;
let started = false;
let currentMeId: number | null = null;
let baseTitle = '';

export function dismissChatToast() {
	chatUi.chatToast = null;
	clearTimeout(toastTimer);
}

export function showChatToast(data: ChatToastData) {
	chatUi.chatToast = data;
	clearTimeout(toastTimer);
	toastTimer = setTimeout(() => {
		chatUi.chatToast = null;
	}, 5200);
}

export function syncChatOverview(ov: ChatOverview) {
	chatUi.overview = ov;
	syncBadgeAndTitle(ov.totalUnread);
}

export function syncBadgeAndTitle(unread: number) {
	if (!browser) return;
	updateAppBadge(unread);
	const raw = document.title.replace(/^\(\d+\)\s+/, '');
	if (raw) baseTitle = raw;
	if (!baseTitle) return;
	document.title = unread > 0 ? `(${unread}) ${baseTitle}` : baseTitle;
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
			const ov = (await res.json()) as ChatOverview;
			chatUi.overview = ov;
			syncBadgeAndTitle(ov.totalUnread);
		}
	} catch {}
}

export async function loadNotifyPrefs() {
	if (!browser) return;
	try {
		const res = await fetch('/api/chat/notify-prefs');
		if (res.ok) {
			const j = (await res.json()) as { prefs: ChatNotificationPrefs };
			if (j.prefs) chatUi.notifyPrefs = j.prefs;
		}
	} catch {}
}

export async function saveNotifyPrefs(patch: Partial<ChatNotificationPrefs>): Promise<ChatNotificationPrefs> {
	const optimistic = { ...chatUi.notifyPrefs, ...patch };
	chatUi.notifyPrefs = optimistic;
	if (!browser) return optimistic;
	const res = await fetch('/api/chat/notify-prefs', {
		method: 'PATCH',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(patch),
	});
	if (res.ok) {
		const j = (await res.json()) as { prefs: ChatNotificationPrefs };
		if (j.prefs) chatUi.notifyPrefs = j.prefs;
	}
	return chatUi.notifyPrefs;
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

export function getBotThinking(channelId: number, parentId: number | null): string | null {
	return chatUi.botThinking[`${channelId}:${parentId ?? 0}`] ?? null;
}

function handleIncomingAlert(ev: Extract<IncomingChatEvent, { type: 'message:new' }>) {
	if (!browser) return;
	const isSelf = Boolean(currentMeId && ev.authorId === currentMeId);
	const ch = chatUi.overview.channels.find((c) => c.id === ev.channelId);
	const channelKind: ChatChannelKind = ev.channelKind ?? ch?.kind ?? 'public';
	const channelNotifyLevel = ch?.notifyLevel ?? 'all';
	const isMentioned = Boolean(
		ev.mentionChannel || (currentMeId && ev.mentionedMemberIds?.includes(currentMeId)),
	);
	const isViewingActiveChannel =
		document.visibilityState === 'visible' &&
		document.hasFocus() &&
		window.location.pathname === `/chat/${ev.channelId}`;

	const alert = evaluateMessageAlert({
		prefs: chatUi.notifyPrefs,
		channelNotifyLevel,
		channelKind,
		isMentioned,
		isThreadReply: Boolean(ev.parentId),
		isSelf,
		isViewingActiveChannel,
	});

	if (alert.playSound) {
		playNotificationSound(chatUi.notifyPrefs.soundPreset);
	}

	const senderName = ev.senderName || ev.botName || 'Teammate';
	const channelLabel =
		channelKind === 'public' || channelKind === 'private'
			? `#${ev.channelName || ch?.name || 'channel'}`
			: '';
	const href = ev.parentId ? `/chat/${ev.channelId}?thread=${ev.parentId}` : `/chat/${ev.channelId}`;
	const snippet = ev.snippet || 'Sent an attachment';

	if (alert.showToast && document.visibilityState === 'visible') {
		showChatToast({
			id: ev.messageId,
			senderName,
			channelLabel,
			channelKind,
			isBot: Boolean(ev.botName),
			snippet,
			href,
		});
	}

	if (alert.sendPush && document.hidden && 'Notification' in window && Notification.permission === 'granted') {
		try {
			const n = new Notification(channelLabel ? `${senderName} in ${channelLabel}` : senderName, {
				body: snippet,
				icon: '/favicon.svg',
				tag: `nomi-msg-${ev.messageId}`,
			});
			n.onclick = () => {
				window.focus();
				window.location.href = href;
			};
		} catch {}
	}
}

export function initChatRealtime(meId?: number | null) {
	if (!browser) return () => {};
	if (meId !== undefined) currentMeId = meId;
	if (started) return () => {};
	started = true;

	const stopAudioUnlock = installAudioUnlock();
	void registerPortalSw();
	void loadNotifyPrefs();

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
				} else if (ev.type === 'call:update') {
					const rest = (chatUi.overview.calls ?? []).filter((c) => c.channelId !== ev.channelId);
					chatUi.overview = { ...chatUi.overview, calls: ev.call ? [...rest, ev.call] : rest };
				} else if (ev.type === 'bot:thinking') {
					const key = `${ev.channelId}:${ev.parentId ?? 0}`;
					if (ev.active) {
						chatUi.botThinking = { ...chatUi.botThinking, [key]: ev.botName };
					} else {
						const next = { ...chatUi.botThinking };
						delete next[key];
						chatUi.botThinking = next;
					}
				} else {
					if (ev.type === 'message:new') handleIncomingAlert(ev);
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
		stopAudioUnlock();
		document.removeEventListener('visibilitychange', onVis);
		clearInterval(presenceTimer);
		clearInterval(typingSweepTimer);
		clearTimeout(refreshTimer);
		clearTimeout(toastTimer);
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
