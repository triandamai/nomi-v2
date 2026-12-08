import type { ChatCall, ChatCallRecord, ChatMessageMetadata } from '$lib/domain/types';
import { publishChatEvent } from './chat-events';
import { liveCallIn } from './calls-read';
import { ChatError, createMessage, ensureChannelAccess } from './chat-repo';
import { sql } from './db';
import { CallError, createMeetRoom } from './meet';

export const CALL_STALE_S = 90;
export const CALL_EMPTY_END_S = 120;

async function announce(channelId: number) {
	await publishChatEvent({ type: 'call:update', channelId, call: await liveCallIn(channelId) });
}

async function markJoined(callId: number, memberId: number) {
	await sql()`
		INSERT INTO chat_call_participants (call_id, member_id) VALUES (${callId}, ${memberId})
		ON CONFLICT (call_id, member_id) DO UPDATE SET left_at = NULL, last_seen_at = now()`;
	await sql()`UPDATE chat_calls SET empty_since = NULL WHERE id = ${callId}`;
}

async function emailFor(memberId: number): Promise<string> {
	const [u] = await sql()`SELECT email FROM users WHERE member_id = ${memberId} AND NOT disabled`;
	if (!u) throw new ChatError(403, 'Only people with a Portal account can start a call.');
	return String(u.email);
}

export async function startCall(channelId: number, memberId: number): Promise<ChatCall> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	await reapCalls();
	const existing = await liveCallIn(channelId);
	if (existing) return joinCall(channelId, memberId);

	const room = await createMeetRoom(await emailFor(memberId));
	const [inserted] = await sql()`
		INSERT INTO chat_calls (channel_id, meet_room_id, meet_slug, meet_url, started_by)
		VALUES (${channelId}, ${room.id}, ${room.slug}, ${room.url}, ${memberId})
		ON CONFLICT (channel_id) WHERE ended_at IS NULL DO NOTHING
		RETURNING id, started_at`;
	if (!inserted) return joinCall(channelId, memberId);

	const callId = Number(inserted.id);
	await markJoined(callId, memberId);
	const record: ChatCallRecord = { id: callId, startedAt: new Date(inserted.started_at as string).toISOString() };
	const msg = await createMessage(channelId, memberId, { body: 'Started a call', extraMetadata: { call: record } });
	await sql()`UPDATE chat_calls SET message_id = ${msg.id} WHERE id = ${callId}`;
	await announce(channelId);
	return (await liveCallIn(channelId))!;
}

export async function joinCall(channelId: number, memberId: number): Promise<ChatCall> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	const call = await liveCallIn(channelId);
	if (!call) throw new ChatError(404, 'This call has ended.');
	await markJoined(call.id, memberId);
	await announce(channelId);
	return (await liveCallIn(channelId))!;
}

export async function heartbeatCall(channelId: number, memberId: number): Promise<ChatCall | null> {
	await ensureChannelAccess(channelId, memberId);
	const call = await liveCallIn(channelId);
	if (!call) return null;
	const [r] = await sql()`
		UPDATE chat_call_participants SET last_seen_at = now()
		WHERE call_id = ${call.id} AND member_id = ${memberId} AND left_at IS NULL
		RETURNING member_id`;
	await reapCalls();
	return r ? liveCallIn(channelId) : null;
}

export async function leaveCall(channelId: number, memberId: number): Promise<void> {
	await ensureChannelAccess(channelId, memberId);
	const call = await liveCallIn(channelId);
	if (!call) return;
	await sql()`UPDATE chat_call_participants SET left_at = now() WHERE call_id = ${call.id} AND member_id = ${memberId} AND left_at IS NULL`;
	await reapCalls();
	await announce(channelId);
}

export async function reapCalls(): Promise<number> {
	const db = sql();
	const left = await db`
		UPDATE chat_call_participants p SET left_at = p.last_seen_at
		FROM chat_calls c
		WHERE c.id = p.call_id AND c.ended_at IS NULL AND p.left_at IS NULL
		  AND p.last_seen_at < now() - make_interval(secs => ${CALL_STALE_S})
		RETURNING c.channel_id`;
	await db`
		UPDATE chat_calls c SET empty_since = now()
		WHERE c.ended_at IS NULL AND c.empty_since IS NULL
		  AND NOT EXISTS (SELECT 1 FROM chat_call_participants p WHERE p.call_id = c.id AND p.left_at IS NULL)`;
	const ended = await db`
		UPDATE chat_calls SET ended_at = now()
		WHERE ended_at IS NULL AND empty_since < now() - make_interval(secs => ${CALL_EMPTY_END_S})
		RETURNING id, channel_id, message_id, started_at,
			(SELECT max(COALESCE(p.left_at, p.last_seen_at)) FROM chat_call_participants p WHERE p.call_id = chat_calls.id) AS last_seen,
			COALESCE((SELECT array_agg(p.member_id ORDER BY p.joined_at) FROM chat_call_participants p WHERE p.call_id = chat_calls.id), '{}') AS participant_ids`;

	for (const c of ended) {
		const startedAt = new Date(c.started_at as string);
		const endedAt = c.last_seen ? new Date(c.last_seen as string) : startedAt;
		if (c.message_id) {
			const [m] = await db`SELECT metadata, parent_id FROM chat_messages WHERE id = ${c.message_id}`;
			if (m) {
				const meta = (m.metadata as ChatMessageMetadata) ?? {};
				const call: ChatCallRecord = {
					id: Number(c.id),
					startedAt: startedAt.toISOString(),
					endedAt: endedAt.toISOString(),
					durationSec: Math.max(0, Math.round((endedAt.getTime() - startedAt.getTime()) / 1000)),
					participantIds: ((c.participant_ids as number[]) ?? []).map(Number),
				};
				await db`UPDATE chat_messages SET metadata = ${db.json({ ...meta, call })} WHERE id = ${c.message_id}`;
				await publishChatEvent({ type: 'message:update', channelId: Number(c.channel_id), messageId: Number(c.message_id), parentId: m.parent_id == null ? null : Number(m.parent_id) });
			}
		}
	}

	const touched = new Set([...left.map((r) => Number(r.channel_id)), ...ended.map((r) => Number(r.channel_id))]);
	for (const channelId of touched) await announce(channelId);
	return ended.length;
}

let reaper: ReturnType<typeof setInterval> | null = null;

export function startCallReaper() {
	if (reaper) return;
	reaper = setInterval(() => void reapCalls().catch((e) => console.error('call reaper', e)), 30_000);
	reaper.unref?.();
}

export { CallError };
