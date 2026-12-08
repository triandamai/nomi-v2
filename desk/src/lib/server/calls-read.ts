import type { ChatCall } from '$lib/domain/types';
import { sql } from './db';

type Row = Record<string, unknown>;

async function liveCallRows(channelIds: number[]): Promise<ChatCall[]> {
	const rows = await sql()`
		SELECT c.*, COALESCE((SELECT array_agg(p.member_id ORDER BY p.joined_at) FROM chat_call_participants p WHERE p.call_id = c.id AND p.left_at IS NULL), '{}') AS participant_ids
		FROM chat_calls c WHERE c.ended_at IS NULL AND c.channel_id = ANY(${channelIds})`;
	return rows.map(callRow);
}

function callRow(r: Row): ChatCall {
	return {
		id: Number(r.id),
		channelId: Number(r.channel_id),
		startedAt: new Date(r.started_at as string).toISOString(),
		startedBy: r.started_by == null ? null : Number(r.started_by),
		participantIds: ((r.participant_ids as number[]) ?? []).map(Number),
		url: String(r.meet_url),
	};
}

export async function liveCallsIn(channelIds: number[]): Promise<ChatCall[]> {
	return channelIds.length ? liveCallRows(channelIds) : [];
}

export async function liveCallIn(channelId: number): Promise<ChatCall | null> {
	return (await liveCallRows([channelId]))[0] ?? null;
}

