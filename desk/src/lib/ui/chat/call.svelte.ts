import { browser } from '$app/environment';
import type { ChatCall, Member } from '$lib/domain/types';
import { channelDisplayName } from '$lib/domain/chat';
import { toast } from '$lib/ui/client.svelte';
import { chatUi, dismissChatToast, onChatEvent } from './chat.svelte';
import { playRingTone } from './notify-sound';

const HEARTBEAT_MS = 30_000;
const RING_MS = 30_000;

export const callUi = $state({
	active: null as null | { channelId: number; url: string; joinedAt: number },
	expanded: false,
	minimized: false,
	popped: false,
	busyChannelId: null as number | null,
	ring: null as null | { channelId: number; callId: number; fromId: number | null },
	switchTo: null as null | { channelId: number },
});

let meId: number | null = null;
let members: Pick<Member, 'id' | 'name'>[] = [];
let heartbeat: ReturnType<typeof setInterval> | undefined;
let ringTimer: ReturnType<typeof setInterval> | undefined;
let ringStop: ReturnType<typeof setTimeout> | undefined;
const rung = new Set<number>();
let started = false;

export const callIn = (channelId: number): ChatCall | null => chatUi.overview.calls?.find((c) => c.channelId === channelId) ?? null;

export function callLabel(channelId: number): string {
	const ch = chatUi.overview.channels.find((c) => c.id === channelId);
	if (!ch) return 'this conversation';
	const name = channelDisplayName(ch, members, meId);
	return ch.kind === 'public' || ch.kind === 'private' ? `#${name}` : name;
}

function setCall(channelId: number, call: ChatCall | null) {
	const rest = (chatUi.overview.calls ?? []).filter((c) => c.channelId !== channelId);
	chatUi.overview = { ...chatUi.overview, calls: call ? [...rest, call] : rest };
}

async function callApi(channelId: number, action: '' | 'join' | 'heartbeat' | 'leave'): Promise<{ ok: boolean; call: ChatCall | null; message?: string }> {
	let res: Response;
	try {
		res = await fetch(`/api/chat/channels/${channelId}/call${action ? `/${action}` : ''}`, { method: 'POST' });
	} catch {
		return { ok: false, call: null, message: 'You seem to be offline. The call didn’t start.' };
	}
	if (res.status === 204) return { ok: true, call: null };
	const json = await res.json().catch(() => ({}));
	if (!res.ok) return { ok: false, call: null, message: json.message ?? 'Couldn’t reach the call. Try again.' };
	return { ok: true, call: json.call ?? null };
}

function stopRing() {
	clearInterval(ringTimer);
	clearTimeout(ringStop);
	callUi.ring = null;
}

export function declineRing() {
	stopRing();
}

export async function startOrJoinCall(channelId: number, opts: { switching?: boolean } = {}) {
	if (callUi.active?.channelId === channelId) {
		callUi.popped = false;
		callUi.minimized = false;
		return;
	}
	if (callUi.active && !opts.switching) {
		callUi.switchTo = { channelId };
		return;
	}
	callUi.switchTo = null;
	if (callUi.active) await leaveCall();
	stopRing();
	callUi.busyChannelId = channelId;
	const res = await callApi(channelId, callIn(channelId) ? 'join' : '');
	callUi.busyChannelId = null;
	if (!res.ok || !res.call) {
		if (res.message === 'This call has ended.') setCall(channelId, null);
		toast(res.message ?? 'Couldn’t reach the call. Try again.');
		return;
	}
	setCall(channelId, res.call);
	callUi.active = { channelId, url: res.call.url, joinedAt: Date.now() };
	callUi.expanded = false;
	callUi.minimized = false;
	callUi.popped = false;
	clearInterval(heartbeat);
	heartbeat = setInterval(() => void beat(), HEARTBEAT_MS);
}

async function beat() {
	const active = callUi.active;
	if (!active) return;
	const res = await callApi(active.channelId, 'heartbeat');
	if (!res.ok || callUi.active?.channelId !== active.channelId) return;
	if (res.call) {
		setCall(active.channelId, res.call);
		return;
	}
	const rejoin = await callApi(active.channelId, 'join');
	if (rejoin.ok && rejoin.call) setCall(active.channelId, rejoin.call);
	else endLocally('The call ended.');
}

function endLocally(message?: string) {
	clearInterval(heartbeat);
	callUi.active = null;
	callUi.popped = false;
	callUi.expanded = false;
	if (message) toast(message);
}

export async function leaveCall() {
	const active = callUi.active;
	if (!active) return;
	endLocally();
	await callApi(active.channelId, 'leave');
}

export function openCallInNewWindow() {
	const active = callUi.active;
	if (!active) return;
	const w = window.open(active.url, `nomi-call-${active.channelId}`);
	if (w) callUi.popped = true;
	else toast('Your browser blocked the new window. Allow pop-ups for the Portal, or keep the call here.');
}

function maybeRing(call: ChatCall | null, channelId: number) {
	if (callUi.ring?.channelId === channelId && (!call || (meId && call.participantIds.includes(meId)))) stopRing();
	if (!call || !meId || rung.has(call.id)) return;
	const ch = chatUi.overview.channels.find((c) => c.id === channelId);
	if (!ch || (ch.kind !== 'dm' && ch.kind !== 'group_dm')) return;
	if (call.startedBy === meId || call.participantIds.includes(meId) || callUi.active) return;
	if (Date.now() - new Date(call.startedAt).getTime() > RING_MS) return;
	rung.add(call.id);
	dismissChatToast();
	callUi.ring = { channelId, callId: call.id, fromId: call.startedBy };
	playRingTone();
	clearInterval(ringTimer);
	ringTimer = setInterval(() => playRingTone(), 2500);
	ringStop = setTimeout(stopRing, RING_MS);
}

export function initCalls(me: number | null, roster: Pick<Member, 'id' | 'name'>[]) {
	meId = me;
	members = roster;
	if (!browser || started) return;
	started = true;
	onChatEvent((ev) => {
		if (ev.type !== 'call:update') return;
		if (callUi.active?.channelId === ev.channelId && !ev.call) endLocally('The call ended.');
		maybeRing(ev.call, ev.channelId);
	});
	window.addEventListener('pagehide', () => {
		const active = callUi.active;
		if (active) navigator.sendBeacon(`/api/chat/channels/${active.channelId}/call/leave`);
	});
}
