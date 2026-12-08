import { sendNotification, setVapidDetails } from 'web-push';
import { DEFAULT_NOTIFY_PREFS, evaluateMessageAlert, isValidHhMm } from '$lib/domain/notify';
import type { ChatChannelKind, ChatNotificationPrefs, ChatNotificationScope, ChatNotifyLevel, ChatSoundPreset } from '$lib/domain/types';
import { sql } from './db';

type PushPayload = {
	title: string;
	body: string;
	url: string;
	tag: string;
	channelId?: number;
};

let vapidConfiguredFor = '';

export function getVapidPublicKey(): string | null {
	const pub = process.env.VAPID_PUBLIC_KEY?.trim();
	const priv = process.env.VAPID_PRIVATE_KEY?.trim();
	return pub && priv ? pub : null;
}

export function isPushConfigured(): boolean {
	return Boolean(getVapidPublicKey());
}

function ensureVapid(): boolean {
	const pub = process.env.VAPID_PUBLIC_KEY?.trim();
	const priv = process.env.VAPID_PRIVATE_KEY?.trim();
	if (!pub || !priv) return false;
	const subject = process.env.VAPID_SUBJECT?.trim() || 'mailto:ops@nomi.build';
	const sig = `${subject}|${pub}|${priv}`;
	if (vapidConfiguredFor !== sig) {
		setVapidDetails(subject, pub, priv);
		vapidConfiguredFor = sig;
	}
	return true;
}

export async function getNotificationPrefs(memberId: number): Promise<ChatNotificationPrefs> {
	const [r] = await sql()`SELECT * FROM chat_notification_prefs WHERE member_id = ${memberId}`;
	if (!r) return { ...DEFAULT_NOTIFY_PREFS };
	return {
		soundEnabled: Boolean(r.sound_enabled),
		soundPreset: (r.sound_preset as ChatSoundPreset) ?? 'knock',
		notifyScope: (r.notify_scope as ChatNotificationScope) ?? 'all',
		muteActiveChannel: Boolean(r.mute_active_channel),
		dndStart: r.dnd_start ? String(r.dnd_start) : null,
		dndEnd: r.dnd_end ? String(r.dnd_end) : null,
	};
}

export async function saveNotificationPrefs(memberId: number, patch: Partial<ChatNotificationPrefs>): Promise<ChatNotificationPrefs> {
	const cur = await getNotificationPrefs(memberId);
	const next: ChatNotificationPrefs = {
		soundEnabled: patch.soundEnabled ?? cur.soundEnabled,
		soundPreset: patch.soundPreset ?? cur.soundPreset,
		notifyScope: patch.notifyScope ?? cur.notifyScope,
		muteActiveChannel: patch.muteActiveChannel ?? cur.muteActiveChannel,
		dndStart: patch.dndStart === undefined ? cur.dndStart : isValidHhMm(patch.dndStart) ? patch.dndStart : null,
		dndEnd: patch.dndEnd === undefined ? cur.dndEnd : isValidHhMm(patch.dndEnd) ? patch.dndEnd : null,
	};

	await sql()`
		INSERT INTO chat_notification_prefs (member_id, sound_enabled, sound_preset, notify_scope, mute_active_channel, dnd_start, dnd_end, updated_at)
		VALUES (${memberId}, ${next.soundEnabled}, ${next.soundPreset}, ${next.notifyScope}, ${next.muteActiveChannel}, ${next.dndStart}, ${next.dndEnd}, now())
		ON CONFLICT (member_id) DO UPDATE SET
			sound_enabled = EXCLUDED.sound_enabled,
			sound_preset = EXCLUDED.sound_preset,
			notify_scope = EXCLUDED.notify_scope,
			mute_active_channel = EXCLUDED.mute_active_channel,
			dnd_start = EXCLUDED.dnd_start,
			dnd_end = EXCLUDED.dnd_end,
			updated_at = now()`;

	return next;
}

export async function savePushSubscription(
	userId: number,
	memberId: number,
	sub: { endpoint: string; p256dh: string; auth: string },
	userAgent = '',
): Promise<void> {
	await sql()`
		INSERT INTO push_subscriptions (user_id, member_id, endpoint, p256dh, auth, user_agent, last_used_at)
		VALUES (${userId}, ${memberId}, ${sub.endpoint}, ${sub.p256dh}, ${sub.auth}, ${userAgent.slice(0, 240)}, now())
		ON CONFLICT (endpoint) DO UPDATE SET
			user_id = EXCLUDED.user_id,
			member_id = EXCLUDED.member_id,
			p256dh = EXCLUDED.p256dh,
			auth = EXCLUDED.auth,
			user_agent = EXCLUDED.user_agent,
			last_used_at = now()`;
}

export async function deletePushSubscription(userId: number, endpoint: string): Promise<void> {
	await sql()`DELETE FROM push_subscriptions WHERE user_id = ${userId} AND endpoint = ${endpoint}`;
}

export async function countPushSubscriptions(userId: number): Promise<number> {
	const [r] = await sql()`SELECT count(*)::int AS count FROM push_subscriptions WHERE user_id = ${userId}`;
	return Number(r?.count ?? 0);
}

async function deliverToSubscriptions(
	subs: { id: number; endpoint: string; p256dh: string; auth: string }[],
	payload: PushPayload,
): Promise<{ sent: number; removed: number }> {
	if (!subs.length || !ensureVapid()) return { sent: 0, removed: 0 };
	const body = JSON.stringify(payload);
	let sent = 0;
	let removed = 0;

	await Promise.all(
		subs.map(async (s) => {
			try {
				await sendNotification(
					{ endpoint: s.endpoint, keys: { p256dh: s.p256dh, auth: s.auth } },
					body,
					{ TTL: 3600 },
				);
				sent++;
				await sql()`UPDATE push_subscriptions SET last_used_at = now() WHERE id = ${s.id}`.catch(() => {});
			} catch (err: unknown) {
				const statusCode = (err as { statusCode?: number })?.statusCode;
				if (statusCode === 404 || statusCode === 410) {
					removed++;
					await sql()`DELETE FROM push_subscriptions WHERE id = ${s.id}`.catch(() => {});
				}
			}
		}),
	);

	return { sent, removed };
}

export async function dispatchChatPush(opts: {
	channelId: number;
	channelKind: ChatChannelKind;
	messageId: number;
	authorId: number | null;
	title: string;
	body: string;
	url: string;
	recipients: { memberId: number; notifyLevel: ChatNotifyLevel; isMentioned: boolean; isThreadReply: boolean }[];
}): Promise<void> {
	if (!isPushConfigured() || !opts.recipients.length) return;
	const candidateIds = opts.recipients.filter((r) => r.memberId !== opts.authorId).map((r) => r.memberId);
	if (!candidateIds.length) return;

	const [prefRows, subRows] = await Promise.all([
		sql()`SELECT * FROM chat_notification_prefs WHERE member_id = ANY(${candidateIds})`,
		sql()`SELECT id, member_id, endpoint, p256dh, auth FROM push_subscriptions WHERE member_id = ANY(${candidateIds})`,
	]);
	if (!subRows.length) return;

	const prefMap = new Map<number, ChatNotificationPrefs>();
	for (const r of prefRows) {
		prefMap.set(Number(r.member_id), {
			soundEnabled: Boolean(r.sound_enabled),
			soundPreset: (r.sound_preset as ChatSoundPreset) ?? 'knock',
			notifyScope: (r.notify_scope as ChatNotificationScope) ?? 'all',
			muteActiveChannel: Boolean(r.mute_active_channel),
			dndStart: r.dnd_start ? String(r.dnd_start) : null,
			dndEnd: r.dnd_end ? String(r.dnd_end) : null,
		});
	}

	const eligible = new Set<number>();
	for (const rec of opts.recipients) {
		const prefs = prefMap.get(rec.memberId) ?? DEFAULT_NOTIFY_PREFS;
		const decision = evaluateMessageAlert({
			prefs,
			channelNotifyLevel: rec.notifyLevel,
			channelKind: opts.channelKind,
			isMentioned: rec.isMentioned,
			isThreadReply: rec.isThreadReply,
			isSelf: rec.memberId === opts.authorId,
			isViewingActiveChannel: false,
		});
		if (decision.sendPush) eligible.add(rec.memberId);
	}

	const targets = subRows
		.filter((s) => eligible.has(Number(s.member_id)))
		.map((s) => ({
			id: Number(s.id),
			endpoint: String(s.endpoint),
			p256dh: String(s.p256dh),
			auth: String(s.auth),
		}));

	await deliverToSubscriptions(targets, {
		title: opts.title,
		body: opts.body,
		url: opts.url,
		tag: `nomi-msg-${opts.messageId}`,
		channelId: opts.channelId,
	});
}

export async function sendTestPush(userId: number): Promise<{ sent: number; removed: number; configured: boolean }> {
	if (!isPushConfigured()) return { sent: 0, removed: 0, configured: false };
	const rows = await sql()`SELECT id, endpoint, p256dh, auth FROM push_subscriptions WHERE user_id = ${userId}`;
	const targets = rows.map((s) => ({
		id: Number(s.id),
		endpoint: String(s.endpoint),
		p256dh: String(s.p256dh),
		auth: String(s.auth),
	}));
	const res = await deliverToSubscriptions(targets, {
		title: 'Nomi Portal',
		body: 'Push notifications are active on this device.',
		url: '/chat',
		tag: `nomi-test-${Date.now()}`,
	});
	return { ...res, configured: true };
}
