import { createHash } from 'node:crypto';
import {
	channelDisplayName,
	dmKeyFor,
	extractIssueKeys,
	extractMentions,
	extractUrls,
	messageSnippet,
	parseChatSearchQuery,
	slugifyChannel,
} from '$lib/domain/chat';
import { hasNomiMention } from '$lib/domain/notify';
import type {
	ChatAttachment,
	ChatChannelKind,
	ChatChannelSummary,
	ChatMessage,
	ChatMessageMetadata,
	ChatNotifyLevel,
	ChatOverview,
	FileKind,
	Issue,
} from '$lib/domain/types';
import { runNomiChatMention } from './agent/chat-agent';
import { getOnlineMemberIds, publishChatEvent } from './chat-events';
import { sql } from './db';
import { createIssue, createProjectFile, getIssueById } from './projects-repo';
import { dispatchChatPush } from './push';

type Row = Record<string, unknown>;

const iso = (v: unknown): string => (v instanceof Date ? v.toISOString() : v ? String(v) : '');
const isoNull = (v: unknown): string | null => (v instanceof Date ? v.toISOString() : v ? String(v) : null);
const num = (v: unknown): number => Number(v ?? 0);
const numNull = (v: unknown): number | null => (v === null || v === undefined ? null : Number(v));

const MAX_COMPRESSED_IMAGE_BYTES = 2 * 1024 * 1024; // 2 MB server ceiling after WhatsApp-style WebP compression

function detectImageMime(buf: Uint8Array): 'image/webp' | 'image/png' | 'image/jpeg' | 'image/gif' | null {
	if (buf.length < 12) return null;
	// RIFF....WEBP
	if (buf[0] === 0x52 && buf[1] === 0x49 && buf[2] === 0x46 && buf[3] === 0x46 && buf[8] === 0x57 && buf[9] === 0x45 && buf[10] === 0x42 && buf[11] === 0x50) {
		return 'image/webp';
	}
	// PNG
	if (buf[0] === 0x89 && buf[1] === 0x50 && buf[2] === 0x4e && buf[3] === 0x47) {
		return 'image/png';
	}
	// JPEG
	if (buf[0] === 0xff && buf[1] === 0xd8 && buf[2] === 0xff) {
		return 'image/jpeg';
	}
	// GIF87a / GIF89a
	if (buf[0] === 0x47 && buf[1] === 0x49 && buf[2] === 0x46 && buf[3] === 0x38) {
		return 'image/gif';
	}
	return null;
}

export class ChatError extends Error {
	constructor(
		public status: number,
		message: string,
	) {
		super(message);
	}
}

async function notifyChat(
	recipientId: number,
	actorId: number | null,
	kind: 'chat_mention' | 'chat_dm' | 'chat_reply',
	channelId: number,
	messageId: number,
	title: string,
	body: string,
	href: string,
) {
	if (!recipientId || recipientId === actorId) return;
	await sql()`
		INSERT INTO notifications (recipient_id, actor_id, kind, channel_id, message_id, title, body, href)
		VALUES (${recipientId}, ${actorId}, ${kind}, ${channelId}, ${messageId}, ${title}, ${body.slice(0, 240)}, ${href})`;
}

export async function getAccessibleChannelIds(memberId: number): Promise<Set<number>> {
	const rows = await sql()`
		SELECT c.id
		FROM chat_channels c
		LEFT JOIN chat_channel_members m ON m.channel_id = c.id AND m.member_id = ${memberId}
		WHERE c.archived_at IS NULL
		  AND (c.kind = 'public' OR m.member_id IS NOT NULL)`;
	return new Set(rows.map((r) => num(r.id)));
}

export async function ensureChannelAccess(
	channelId: number,
	memberId: number,
	opts: { autoJoinPublic?: boolean } = {},
): Promise<{ id: number; kind: ChatChannelKind; name: string; projectId: number | null; teamId: number | null }> {
	const db = sql();
	const [ch] = await db`SELECT id, kind, name, project_id, team_id, archived_at FROM chat_channels WHERE id = ${channelId}`;
	if (!ch) throw new ChatError(404, 'Channel not found.');

	const [mem] = await db`SELECT member_id FROM chat_channel_members WHERE channel_id = ${channelId} AND member_id = ${memberId}`;
	if (!mem) {
		if (ch.kind === 'public') {
			if (opts.autoJoinPublic) {
				await db`
					INSERT INTO chat_channel_members (channel_id, member_id, role)
					VALUES (${channelId}, ${memberId}, 'member')
					ON CONFLICT DO NOTHING`;
			}
		} else {
			throw new ChatError(403, 'You do not have access to this conversation.');
		}
	}

	return {
		id: num(ch.id),
		kind: ch.kind as ChatChannelKind,
		name: String(ch.name ?? ''),
		projectId: numNull(ch.project_id),
		teamId: numNull(ch.team_id),
	};
}

export async function loadChatOverview(memberId: number): Promise<ChatOverview> {
	const db = sql();
	const [members, rows] = await Promise.all([
		db`SELECT id, name FROM members ORDER BY id`,
		db`
			SELECT
				c.*,
				COALESCE((SELECT array_agg(cm2.member_id ORDER BY cm2.member_id) FROM chat_channel_members cm2 WHERE cm2.channel_id = c.id), '{}') AS member_ids,
				(cm.member_id IS NOT NULL) AS is_member,
				COALESCE(cm.starred, false) AS starred,
				COALESCE(cm.notify_level, 'all') AS notify_level,
				COALESCE(cm.last_read_message_id, 0) AS last_read_message_id,
				lm.id AS last_message_id,
				lm.body AS last_message_body,
				lm.author_id AS last_message_author_id,
				lm.bot_name AS last_message_bot_name,
				lm.created_at AS last_message_at,
				COALESCE(lm.att_count, 0) AS last_message_att_count,
				CASE
					WHEN cm.member_id IS NULL OR COALESCE(cm.notify_level, 'all') = 'muted' THEN 0
					ELSE (
						SELECT count(*)::int
						FROM chat_messages um
						WHERE um.channel_id = c.id
						  AND um.deleted_at IS NULL
						  AND (um.parent_id IS NULL OR um.also_sent_to_channel = true)
						  AND um.id > COALESCE(cm.last_read_message_id, 0)
						  AND (um.author_id IS NULL OR um.author_id <> ${memberId})
					)
				END AS unread_count,
				CASE
					WHEN cm.member_id IS NULL OR COALESCE(cm.notify_level, 'all') = 'muted' THEN 0
					ELSE (
						SELECT count(*)::int
						FROM chat_messages um
						WHERE um.channel_id = c.id
						  AND um.deleted_at IS NULL
						  AND um.id > COALESCE(cm.last_read_message_id, 0)
						  AND (um.author_id IS NULL OR um.author_id <> ${memberId})
						  AND (
							c.kind IN ('dm', 'group_dm')
							OR (um.metadata->'mentionedMemberIds') @> to_jsonb(${memberId}::int)
							OR (um.metadata->>'mentionChannel')::boolean IS TRUE
						  )
					)
				END AS mention_count
			FROM chat_channels c
			LEFT JOIN chat_channel_members cm ON cm.channel_id = c.id AND cm.member_id = ${memberId}
			LEFT JOIN LATERAL (
				SELECT
					m.id,
					m.body,
					m.author_id,
					m.bot_name,
					m.created_at,
					(SELECT count(*)::int FROM chat_attachments a WHERE a.message_id = m.id) AS att_count
				FROM chat_messages m
				WHERE m.channel_id = c.id
				  AND m.deleted_at IS NULL
				  AND (m.parent_id IS NULL OR m.also_sent_to_channel = true)
				ORDER BY m.id DESC
				LIMIT 1
			) lm ON true
			WHERE c.archived_at IS NULL
			  AND (c.kind = 'public' OR cm.member_id IS NOT NULL)
			ORDER BY
				(c.slug = 'general') DESC,
				(c.project_id IS NOT NULL) DESC,
				(c.team_id IS NOT NULL) DESC,
				c.name ASC,
				c.id ASC
		`,
	]);

	const memberList = members.map((m) => ({ id: num(m.id), name: String(m.name) }));

	const channels: ChatChannelSummary[] = rows.map((r) => ({
		id: num(r.id),
		slug: r.slug ? String(r.slug) : null,
		name: String(r.name ?? ''),
		topic: String(r.topic ?? ''),
		description: String(r.description ?? ''),
		kind: r.kind as ChatChannelKind,
		projectId: numNull(r.project_id),
		teamId: numNull(r.team_id),
		isDefault: Boolean(r.is_default),
		archivedAt: isoNull(r.archived_at),
		memberIds: ((r.member_ids as unknown[]) ?? []).map(Number),
		isMember: Boolean(r.is_member),
		starred: Boolean(r.starred),
		notifyLevel: (r.notify_level as ChatNotifyLevel) ?? 'all',
		lastReadMessageId: num(r.last_read_message_id),
		unreadCount: num(r.unread_count),
		mentionCount: num(r.mention_count),
		lastMessageId: numNull(r.last_message_id),
		lastMessageBody: r.last_message_id ? messageSnippet(String(r.last_message_body ?? ''), num(r.last_message_att_count)) : '',
		lastMessageAuthorId: numNull(r.last_message_author_id),
		lastMessageBotName: r.last_message_bot_name ? String(r.last_message_bot_name) : null,
		lastMessageAt: isoNull(r.last_message_at),
		createdAt: iso(r.created_at),
	}));

	const totalUnread = channels.reduce((acc, c) => acc + c.unreadCount, 0);
	const totalMentions = channels.reduce((acc, c) => acc + c.mentionCount, 0);

	const recentPreview = channels
		.filter((c) => c.lastMessageId !== null && c.lastMessageAt !== null)
		.sort((a, b) => {
			if ((b.mentionCount > 0) !== (a.mentionCount > 0)) return b.mentionCount > 0 ? 1 : -1;
			if ((b.unreadCount > 0) !== (a.unreadCount > 0)) return b.unreadCount > 0 ? 1 : -1;
			return (b.lastMessageAt ?? '').localeCompare(a.lastMessageAt ?? '');
		})
		.slice(0, 5)
		.map((c) => ({
			channelId: c.id,
			channelName: channelDisplayName(c, memberList, memberId),
			channelKind: c.kind,
			messageId: c.lastMessageId!,
			authorId: c.lastMessageAuthorId,
			botName: c.lastMessageBotName,
			body: c.lastMessageBody,
			unreadCount: c.unreadCount,
			mentionCount: c.mentionCount,
			createdAt: c.lastMessageAt!,
		}));

	return {
		channels,
		totalUnread,
		totalMentions,
		onlineMemberIds: getOnlineMemberIds(),
		recentPreview,
	};
}

export async function createChannel(
	input: {
		name: string;
		topic: string;
		description: string;
		kind: 'public' | 'private';
		projectId: number | null;
		teamId: number | null;
		memberIds: number[];
	},
	actorId: number,
): Promise<ChatChannelSummary> {
	const db = sql();
	const baseSlug = slugifyChannel(input.name);
	if (!baseSlug) throw new ChatError(422, 'Channel name must include letters or numbers.');

	let slug = baseSlug;
	const existing = await db`SELECT id FROM chat_channels WHERE slug = ${slug}`;
	if (existing.length) {
		slug = `${baseSlug}-${Math.floor(100 + Math.random() * 900)}`;
	}

	const [row] = await db`
		INSERT INTO chat_channels (slug, name, topic, description, kind, project_id, team_id, created_by)
		VALUES (${slug}, ${baseSlug}, ${input.topic}, ${input.description}, ${input.kind}, ${input.projectId}, ${input.teamId}, ${actorId})
		RETURNING id`;

	const channelId = num(row.id);
	const initialMembers = new Set<number>([actorId, ...input.memberIds]);
	if (input.kind === 'public' && input.memberIds.length === 0) {
		const all = await db`SELECT id FROM members WHERE active = true`;
		for (const m of all) initialMembers.add(num(m.id));
	}

	for (const mid of initialMembers) {
		await db`
			INSERT INTO chat_channel_members (channel_id, member_id, role)
			VALUES (${channelId}, ${mid}, ${mid === actorId ? 'owner' : 'member'})
			ON CONFLICT DO NOTHING`;
	}

	await publishChatEvent({ type: 'channel:update', channelId });
	const ov = await loadChatOverview(actorId);
	return ov.channels.find((c) => c.id === channelId)!;
}

export async function getOrCreateDm(memberIds: number[], actorId: number): Promise<ChatChannelSummary> {
	const db = sql();
	const fullSet = [...new Set([actorId, ...memberIds])].sort((a, b) => a - b);
	const dmKey = dmKeyFor(fullSet);
	const kind: ChatChannelKind = fullSet.length <= 2 ? 'dm' : 'group_dm';

	const [existing] = await db`SELECT id FROM chat_channels WHERE dm_key = ${dmKey}`;
	let channelId: number;
	if (existing) {
		channelId = num(existing.id);
	} else {
		const [row] = await db`
			INSERT INTO chat_channels (slug, name, kind, dm_key, created_by)
			VALUES (NULL, '', ${kind}, ${dmKey}, ${actorId})
			RETURNING id`;
		channelId = num(row.id);
		for (const mid of fullSet) {
			await db`
				INSERT INTO chat_channel_members (channel_id, member_id, role)
				VALUES (${channelId}, ${mid}, ${mid === actorId ? 'owner' : 'member'})
				ON CONFLICT DO NOTHING`;
		}
		await publishChatEvent({ type: 'channel:update', channelId });
	}

	const ov = await loadChatOverview(actorId);
	return ov.channels.find((c) => c.id === channelId)!;
}

export async function updateChannel(
	channelId: number,
	patch: { name?: string; topic?: string; description?: string; archived?: boolean },
	actorId: number,
): Promise<ChatChannelSummary | null> {
	const ch = await ensureChannelAccess(channelId, actorId);
	if (ch.kind === 'dm' || ch.kind === 'group_dm') {
		throw new ChatError(400, 'Direct message channels cannot be renamed.');
	}
	const cols: Record<string, unknown> = { updated_at: new Date() };
	if (patch.name !== undefined) {
		const slug = slugifyChannel(patch.name);
		if (!slug) throw new ChatError(422, 'Invalid channel name.');
		cols.name = slug;
		cols.slug = slug;
	}
	if (patch.topic !== undefined) cols.topic = patch.topic;
	if (patch.description !== undefined) cols.description = patch.description;
	if (patch.archived !== undefined) cols.archived_at = patch.archived ? new Date() : null;

	await sql()`UPDATE chat_channels SET ${sql()(cols)} WHERE id = ${channelId}`;
	await publishChatEvent({ type: 'channel:update', channelId });
	const ov = await loadChatOverview(actorId);
	return ov.channels.find((c) => c.id === channelId) ?? null;
}

export async function updateChannelPrefs(
	channelId: number,
	memberId: number,
	patch: { starred?: boolean; notifyLevel?: ChatNotifyLevel; lastReadMessageId?: number },
): Promise<void> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	const db = sql();
	const cols: Record<string, unknown> = {};
	if (patch.starred !== undefined) cols.starred = patch.starred;
	if (patch.notifyLevel !== undefined) cols.notify_level = patch.notifyLevel;
	if (patch.lastReadMessageId !== undefined) {
		cols.last_read_message_id = patch.lastReadMessageId;
		cols.last_read_at = new Date();
	}
	if (!Object.keys(cols).length) return;
	await db`
		UPDATE chat_channel_members
		SET ${db(cols)}
		WHERE channel_id = ${channelId} AND member_id = ${memberId}`;

	if (patch.lastReadMessageId !== undefined) {
		await db`
			UPDATE notifications
			SET read_at = now()
			WHERE recipient_id = ${memberId}
			  AND channel_id = ${channelId}
			  AND read_at IS NULL
			  AND (message_id IS NULL OR message_id <= ${patch.lastReadMessageId})`;
	}
}

export async function markChannelRead(channelId: number, memberId: number, upToMessageId?: number): Promise<number> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	const db = sql();
	let target = upToMessageId;
	if (target === undefined) {
		const [latest] = await db`SELECT COALESCE(MAX(id), 0) AS max_id FROM chat_messages WHERE channel_id = ${channelId}`;
		target = num(latest?.max_id);
	}
	await db`
		UPDATE chat_channel_members
		SET last_read_message_id = GREATEST(last_read_message_id, ${target}), last_read_at = now()
		WHERE channel_id = ${channelId} AND member_id = ${memberId}`;
	await db`
		UPDATE notifications
		SET read_at = now()
		WHERE recipient_id = ${memberId}
		  AND channel_id = ${channelId}
		  AND read_at IS NULL
		  AND (message_id IS NULL OR message_id <= ${target})`;
	return target;
}

export async function addChannelMembers(channelId: number, memberIds: number[], actorId: number): Promise<void> {
	const ch = await ensureChannelAccess(channelId, actorId, { autoJoinPublic: true });
	if (ch.kind === 'dm') throw new ChatError(400, 'Start a group DM to add more people.');
	const db = sql();
	for (const mid of new Set(memberIds)) {
		await db`
			INSERT INTO chat_channel_members (channel_id, member_id, role)
			VALUES (${channelId}, ${mid}, 'member')
			ON CONFLICT DO NOTHING`;
	}
	await publishChatEvent({ type: 'channel:update', channelId });
}

export async function removeChannelMember(channelId: number, targetMemberId: number, actorId: number): Promise<void> {
	const ch = await ensureChannelAccess(channelId, actorId);
	if (ch.kind === 'dm' || ch.kind === 'group_dm') throw new ChatError(400, 'Cannot leave a direct message.');
	await sql()`DELETE FROM chat_channel_members WHERE channel_id = ${channelId} AND member_id = ${targetMemberId}`;
	await publishChatEvent({ type: 'channel:update', channelId });
}

async function hydrateMessages(rows: Row[], memberId: number): Promise<ChatMessage[]> {
	if (!rows.length) return [];
	const db = sql();
	const ids = rows.map((r) => num(r.id));

	const [reactRows, attRows, savedRows, replyAuthorRows] = await Promise.all([
		db`SELECT message_id, member_id, emoji FROM chat_reactions WHERE message_id = ANY(${ids}) ORDER BY created_at ASC`,
		db`SELECT * FROM chat_attachments WHERE message_id = ANY(${ids}) ORDER BY id ASC`,
		db`SELECT message_id FROM chat_saved_messages WHERE member_id = ${memberId} AND message_id = ANY(${ids})`,
		db`
			SELECT parent_id, array_agg(DISTINCT author_id) FILTER (WHERE author_id IS NOT NULL) AS authors
			FROM chat_messages
			WHERE parent_id = ANY(${ids}) AND deleted_at IS NULL
			GROUP BY parent_id`,
	]);

	const reactMap = new Map<number, Record<string, number[]>>();
	for (const rr of reactRows) {
		const mid = num(rr.message_id);
		const emoji = String(rr.emoji);
		const bucket = reactMap.get(mid) ?? {};
		bucket[emoji] = [...(bucket[emoji] ?? []), num(rr.member_id)];
		reactMap.set(mid, bucket);
	}

	const attMap = new Map<number, ChatAttachment[]>();
	for (const ar of attRows) {
		const mid = num(ar.message_id);
		const list = attMap.get(mid) ?? [];
		list.push({
			id: num(ar.id),
			messageId: mid,
			channelId: num(ar.channel_id),
			mediaId: numNull(ar.media_id),
			projectFileId: numNull(ar.project_file_id),
			title: String(ar.title),
			url: String(ar.url),
			mimeType: String(ar.mime_type ?? ''),
			fileKind: (ar.file_kind as FileKind) ?? 'file',
			sizeBytes: numNull(ar.size_bytes),
			width: numNull(ar.width),
			height: numNull(ar.height),
			driveFileId: ar.drive_file_id ? String(ar.drive_file_id) : null,
			createdAt: iso(ar.created_at),
		});
		attMap.set(mid, list);
	}

	const savedSet = new Set(savedRows.map((s) => num(s.message_id)));
	const replyAuthorMap = new Map<number, number[]>();
	for (const ra of replyAuthorRows) {
		replyAuthorMap.set(num(ra.parent_id), ((ra.authors as unknown[]) ?? []).map(Number).slice(0, 5));
	}

	return rows.map((r) => {
		const id = num(r.id);
		return {
			id,
			channelId: num(r.channel_id),
			authorId: numNull(r.author_id),
			botName: r.bot_name ? String(r.bot_name) : null,
			parentId: numNull(r.parent_id),
			alsoSentToChannel: Boolean(r.also_sent_to_channel),
			replyCount: num(r.reply_count),
			lastReplyAt: isoNull(r.last_reply_at),
			replyAuthorIds: replyAuthorMap.get(id) ?? [],
			body: String(r.body ?? ''),
			metadata: (r.metadata as ChatMessageMetadata) ?? {},
			reactions: reactMap.get(id) ?? {},
			attachments: attMap.get(id) ?? [],
			pinnedAt: isoNull(r.pinned_at),
			pinnedBy: numNull(r.pinned_by),
			saved: savedSet.has(id),
			editedAt: isoNull(r.edited_at),
			deletedAt: isoNull(r.deleted_at),
			createdAt: iso(r.created_at),
		};
	});
}

export async function listMessages(
	channelId: number,
	memberId: number,
	opts: { before?: number; after?: number; parentId?: number; pinnedOnly?: boolean; limit?: number } = {},
): Promise<{ messages: ChatMessage[]; hasMore: boolean }> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	const db = sql();
	const limit = Math.min(Math.max(opts.limit ?? 50, 1), 100);

	if (opts.parentId) {
		const rows = await db`
			SELECT * FROM chat_messages
			WHERE channel_id = ${channelId}
			  AND (id = ${opts.parentId} OR parent_id = ${opts.parentId})
			  AND deleted_at IS NULL
			ORDER BY id ASC
			LIMIT ${limit + 1}`;
		const hydrated = await hydrateMessages(rows.slice(0, limit), memberId);
		return { messages: hydrated, hasMore: rows.length > limit };
	}

	if (opts.pinnedOnly) {
		const rows = await db`
			SELECT * FROM chat_messages
			WHERE channel_id = ${channelId}
			  AND pinned_at IS NOT NULL
			  AND deleted_at IS NULL
			ORDER BY pinned_at DESC
			LIMIT ${limit}`;
		return { messages: await hydrateMessages(rows, memberId), hasMore: false };
	}

	let rows: Row[];
	if (opts.before) {
		rows = await db`
			SELECT * FROM chat_messages
			WHERE channel_id = ${channelId}
			  AND deleted_at IS NULL
			  AND (parent_id IS NULL OR also_sent_to_channel = true)
			  AND id < ${opts.before}
			ORDER BY id DESC
			LIMIT ${limit + 1}`;
	} else if (opts.after) {
		rows = await db`
			SELECT * FROM chat_messages
			WHERE channel_id = ${channelId}
			  AND deleted_at IS NULL
			  AND (parent_id IS NULL OR also_sent_to_channel = true)
			  AND id > ${opts.after}
			ORDER BY id ASC
			LIMIT ${limit}`;
		return { messages: await hydrateMessages(rows, memberId), hasMore: false };
	} else {
		rows = await db`
			SELECT * FROM chat_messages
			WHERE channel_id = ${channelId}
			  AND deleted_at IS NULL
			  AND (parent_id IS NULL OR also_sent_to_channel = true)
			ORDER BY id DESC
			LIMIT ${limit + 1}`;
	}

	const hasMore = rows.length > limit;
	const chronological = rows.slice(0, limit).reverse();
	return { messages: await hydrateMessages(chronological, memberId), hasMore };
}

export async function getMessageById(messageId: number, memberId: number): Promise<ChatMessage | null> {
	const [r] = await sql()`SELECT * FROM chat_messages WHERE id = ${messageId} AND deleted_at IS NULL`;
	if (!r) return null;
	await ensureChannelAccess(num(r.channel_id), memberId);
	const [hydrated] = await hydrateMessages([r], memberId);
	return hydrated ?? null;
}

export async function createMessage(
	channelId: number,
	authorId: number | null,
	input: {
		body: string;
		parentId?: number | null;
		alsoSentToChannel?: boolean;
		botName?: string | null;
		attachments?: {
			mediaId?: number | null;
			projectFileId?: number | null;
			title: string;
			url: string;
			mimeType?: string;
			fileKind?: FileKind;
			sizeBytes?: number | null;
			width?: number | null;
			height?: number | null;
			driveFileId?: string | null;
		}[];
		extraMetadata?: Partial<ChatMessageMetadata>;
		clientId?: string;
	},
): Promise<ChatMessage> {
	const db = sql();
	const ch = authorId ? await ensureChannelAccess(channelId, authorId, { autoJoinPublic: true }) : null;

	if (input.parentId) {
		const [parent] = await db`SELECT id, channel_id, parent_id FROM chat_messages WHERE id = ${input.parentId} AND deleted_at IS NULL`;
		if (!parent || num(parent.channel_id) !== channelId) {
			throw new ChatError(404, 'Parent message not found in this channel.');
		}
		if (parent.parent_id !== null) {
			throw new ChatError(400, 'Nested replies beyond 1 thread level are not supported.');
		}
	}

	const members = await db`SELECT id, name FROM members WHERE active = true`;
	const memberList = members.map((m) => ({ id: num(m.id), name: String(m.name) }));
	const issueKeys = extractIssueKeys(input.body);
	const mentions = extractMentions(input.body, memberList);
	const metadata: ChatMessageMetadata = {
		...(issueKeys.length ? { issueKeys } : {}),
		...(mentions.memberIds.length ? { mentionedMemberIds: mentions.memberIds } : {}),
		...(mentions.mentionChannel ? { mentionChannel: true } : {}),
		...(input.extraMetadata ?? {}),
	};

	const [row] = await db`
		INSERT INTO chat_messages (channel_id, author_id, bot_name, parent_id, also_sent_to_channel, body, metadata)
		VALUES (${channelId}, ${authorId}, ${input.botName ?? null}, ${input.parentId ?? null}, ${Boolean(input.alsoSentToChannel && input.parentId)}, ${input.body}, ${db.json(metadata)})
		RETURNING *`;

	const messageId = num(row.id);

	if (input.attachments?.length) {
		for (const att of input.attachments) {
			await db`
				INSERT INTO chat_attachments (message_id, channel_id, media_id, project_file_id, title, url, mime_type, file_kind, size_bytes, width, height, drive_file_id)
				VALUES (
					${messageId}, ${channelId}, ${att.mediaId ?? null}, ${att.projectFileId ?? null},
					${att.title}, ${att.url}, ${att.mimeType ?? ''}, ${att.fileKind ?? 'file'},
					${att.sizeBytes ?? null}, ${att.width ?? null}, ${att.height ?? null}, ${att.driveFileId ?? null}
				)`;
		}
	}

	if (input.parentId) {
		await db`
			UPDATE chat_messages
			SET reply_count = reply_count + 1, last_reply_at = now()
			WHERE id = ${input.parentId}`;
	}

	if (authorId) {
		await db`
			UPDATE chat_channel_members
			SET last_read_message_id = GREATEST(last_read_message_id, ${messageId}), last_read_at = now()
			WHERE channel_id = ${channelId} AND member_id = ${authorId}`;
	}

	const [chRow] = ch
		? [null]
		: await db`SELECT id, kind, name, topic FROM chat_channels WHERE id = ${channelId}`;
	const resolvedKind: ChatChannelKind = ch?.kind ?? (chRow?.kind as ChatChannelKind) ?? 'public';
	const resolvedName: string = ch?.name ?? String(chRow?.name ?? '');
	const resolvedTopic: string = chRow ? String(chRow.topic ?? '') : '';

	const channelMembers = await db`SELECT member_id, notify_level FROM chat_channel_members WHERE channel_id = ${channelId}`;
	const unmuted = new Set(channelMembers.filter((m) => m.notify_level !== 'muted').map((m) => num(m.member_id)));
	const senderName = input.botName ?? memberList.find((m) => m.id === authorId)?.name ?? 'Teammate';
	const chLabel = resolvedKind === 'public' || resolvedKind === 'private' ? `#${resolvedName}` : 'Direct message';
	const snippet = messageSnippet(input.body, input.attachments?.length ?? 0);
	const href = input.parentId ? `/chat/${channelId}?thread=${input.parentId}` : `/chat/${channelId}`;

	const notified = new Set<number>();
	const mentionSet = new Set<number>(
		mentions.mentionChannel ? channelMembers.map((m) => num(m.member_id)) : mentions.memberIds,
	);
	const threadParticipantSet = new Set<number>();

	for (const rid of mentionSet) {
		if (rid === authorId || !unmuted.has(rid)) continue;
		notified.add(rid);
		await notifyChat(rid, authorId, 'chat_mention', channelId, messageId, `${senderName} mentioned you in ${chLabel}`, snippet, href);
	}

	if (resolvedKind === 'dm' || resolvedKind === 'group_dm') {
		for (const cm of channelMembers) {
			const rid = num(cm.member_id);
			if (rid === authorId || notified.has(rid) || !unmuted.has(rid)) continue;
			notified.add(rid);
			await notifyChat(rid, authorId, 'chat_dm', channelId, messageId, `New message from ${senderName}`, snippet, href);
		}
	}

	if (input.parentId) {
		const threadParticipants = await db`
			SELECT DISTINCT author_id FROM chat_messages
			WHERE (id = ${input.parentId} OR parent_id = ${input.parentId}) AND author_id IS NOT NULL`;
		for (const tp of threadParticipants) {
			const rid = num(tp.author_id);
			threadParticipantSet.add(rid);
			if (rid === authorId || notified.has(rid) || !unmuted.has(rid)) continue;
			notified.add(rid);
			await notifyChat(rid, authorId, 'chat_reply', channelId, messageId, `${senderName} replied in ${chLabel}`, snippet, href);
		}
	}

	await publishChatEvent({
		type: 'message:new',
		channelId,
		messageId,
		parentId: input.parentId ?? null,
		authorId,
		botName: input.botName ?? null,
		senderName,
		channelName: resolvedName,
		channelKind: resolvedKind,
		snippet,
		mentionedMemberIds: mentions.memberIds,
		mentionChannel: mentions.mentionChannel,
		clientId: input.clientId,
	});

	void dispatchChatPush({
		channelId,
		channelKind: resolvedKind,
		messageId,
		authorId,
		title: resolvedKind === 'public' || resolvedKind === 'private' ? `${senderName} in #${resolvedName}` : senderName,
		body: snippet || 'Sent an attachment',
		url: href,
		recipients: channelMembers.map((cm) => {
			const mid = num(cm.member_id);
			return {
				memberId: mid,
				notifyLevel: (cm.notify_level as ChatNotifyLevel) ?? 'all',
				isMentioned: mentionSet.has(mid),
				isThreadReply: threadParticipantSet.has(mid),
			};
		}),
	}).catch(() => {});

	if (authorId && !input.botName && hasNomiMention(input.body)) {
		void runNomiChatMention({
			channelId,
			channelName: chLabel,
			channelTopic: resolvedTopic,
			parentId: input.parentId ?? null,
			triggerMessageId: messageId,
			actorMemberId: authorId,
			actorName: senderName,
			postReply: async (replyBody, replyParentId) => {
				await createMessage(channelId, null, {
					parentId: replyParentId,
					alsoSentToChannel: !input.parentId,
					botName: 'Nomi',
					body: replyBody,
				});
			},
		}).catch(() => {});
	}

	const [hydrated] = await hydrateMessages([row], authorId ?? 0);
	return hydrated;
}

export async function updateMessage(
	messageId: number,
	memberId: number,
	isAdmin: boolean,
	patch: { body?: string; pinned?: boolean },
): Promise<ChatMessage> {
	const db = sql();
	const [existing] = await db`SELECT * FROM chat_messages WHERE id = ${messageId} AND deleted_at IS NULL`;
	if (!existing) throw new ChatError(404, 'Message not found.');
	const channelId = num(existing.channel_id);
	await ensureChannelAccess(channelId, memberId);

	const cols: Record<string, unknown> = {};
	if (patch.body !== undefined) {
		if (numNull(existing.author_id) !== memberId && !isAdmin) {
			throw new ChatError(403, 'You can only edit your own messages.');
		}
		const members = await db`SELECT id, name FROM members WHERE active = true`;
		const memberList = members.map((m) => ({ id: num(m.id), name: String(m.name) }));
		const issueKeys = extractIssueKeys(patch.body);
		const mentions = extractMentions(patch.body, memberList);
		const prevMeta = (existing.metadata as ChatMessageMetadata) ?? {};
		const nextMeta: ChatMessageMetadata = {
			...prevMeta,
			issueKeys,
			mentionedMemberIds: mentions.memberIds,
			mentionChannel: mentions.mentionChannel,
		};
		cols.body = patch.body;
		cols.metadata = db.json(nextMeta);
		cols.edited_at = new Date();
	}
	if (patch.pinned !== undefined) {
		cols.pinned_at = patch.pinned ? new Date() : null;
		cols.pinned_by = patch.pinned ? memberId : null;
	}

	const [updated] = await db`UPDATE chat_messages SET ${db(cols)} WHERE id = ${messageId} RETURNING *`;
	await publishChatEvent({ type: 'message:update', channelId, messageId, parentId: numNull(existing.parent_id) });
	const [hydrated] = await hydrateMessages([updated], memberId);
	return hydrated;
}

export async function deleteMessage(messageId: number, memberId: number, isAdmin: boolean): Promise<void> {
	const db = sql();
	const [existing] = await db`SELECT * FROM chat_messages WHERE id = ${messageId} AND deleted_at IS NULL`;
	if (!existing) throw new ChatError(404, 'Message not found.');
	const channelId = num(existing.channel_id);
	await ensureChannelAccess(channelId, memberId);
	if (numNull(existing.author_id) !== memberId && !isAdmin) {
		throw new ChatError(403, 'You can only delete your own messages.');
	}

	await db`UPDATE chat_messages SET deleted_at = now() WHERE id = ${messageId}`;
	if (existing.parent_id) {
		await db`UPDATE chat_messages SET reply_count = GREATEST(reply_count - 1, 0) WHERE id = ${existing.parent_id}`;
	}
	await publishChatEvent({ type: 'message:delete', channelId, messageId, parentId: numNull(existing.parent_id) });
}

export async function toggleReaction(messageId: number, memberId: number, emoji: string): Promise<Record<string, number[]>> {
	const db = sql();
	const [msg] = await db`SELECT id, channel_id, parent_id FROM chat_messages WHERE id = ${messageId} AND deleted_at IS NULL`;
	if (!msg) throw new ChatError(404, 'Message not found.');
	const channelId = num(msg.channel_id);
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });

	const deleted = await db`DELETE FROM chat_reactions WHERE message_id = ${messageId} AND member_id = ${memberId} AND emoji = ${emoji}`;
	if (deleted.count === 0) {
		await db`INSERT INTO chat_reactions (message_id, member_id, emoji) VALUES (${messageId}, ${memberId}, ${emoji}) ON CONFLICT DO NOTHING`;
	}

	const rows = await db`SELECT member_id, emoji FROM chat_reactions WHERE message_id = ${messageId} ORDER BY created_at ASC`;
	const reactions: Record<string, number[]> = {};
	for (const r of rows) {
		const e = String(r.emoji);
		reactions[e] = [...(reactions[e] ?? []), num(r.member_id)];
	}
	await publishChatEvent({ type: 'reaction', channelId, messageId, parentId: numNull(msg.parent_id) });
	return reactions;
}

export async function toggleSavedMessage(messageId: number, memberId: number): Promise<boolean> {
	const db = sql();
	const [msg] = await db`SELECT id, channel_id FROM chat_messages WHERE id = ${messageId} AND deleted_at IS NULL`;
	if (!msg) throw new ChatError(404, 'Message not found.');
	await ensureChannelAccess(num(msg.channel_id), memberId);

	const del = await db`DELETE FROM chat_saved_messages WHERE member_id = ${memberId} AND message_id = ${messageId}`;
	if (del.count > 0) return false;
	await db`INSERT INTO chat_saved_messages (member_id, message_id) VALUES (${memberId}, ${messageId}) ON CONFLICT DO NOTHING`;
	return true;
}

export async function listUserThreads(memberId: number, limit = 30): Promise<ChatMessage[]> {
	const db = sql();
	const rows = await db`
		SELECT DISTINCT p.*
		FROM chat_messages p
		JOIN chat_channels c ON c.id = p.channel_id
		LEFT JOIN chat_channel_members cm ON cm.channel_id = c.id AND cm.member_id = ${memberId}
		WHERE p.deleted_at IS NULL
		  AND p.parent_id IS NULL
		  AND p.reply_count > 0
		  AND (c.kind = 'public' OR cm.member_id IS NOT NULL)
		  AND (
			p.author_id = ${memberId}
			OR EXISTS (
				SELECT 1 FROM chat_messages r
				WHERE r.parent_id = p.id AND r.author_id = ${memberId} AND r.deleted_at IS NULL
			)
		  )
		ORDER BY p.last_reply_at DESC NULLS LAST, p.id DESC
		LIMIT ${limit}`;
	return hydrateMessages(rows, memberId);
}

export async function listSavedMessages(memberId: number, limit = 50): Promise<ChatMessage[]> {
	const db = sql();
	const rows = await db`
		SELECT m.*
		FROM chat_saved_messages s
		JOIN chat_messages m ON m.id = s.message_id
		JOIN chat_channels c ON c.id = m.channel_id
		LEFT JOIN chat_channel_members cm ON cm.channel_id = c.id AND cm.member_id = ${memberId}
		WHERE s.member_id = ${memberId}
		  AND m.deleted_at IS NULL
		  AND (c.kind = 'public' OR cm.member_id IS NOT NULL)
		ORDER BY s.created_at DESC
		LIMIT ${limit}`;
	return hydrateMessages(rows, memberId);
}

export async function listChannelFilesAndLinks(
	channelId: number,
	memberId: number,
): Promise<{ attachments: ChatAttachment[]; links: { url: string; messageId: number; authorId: number | null; createdAt: string; snippet: string }[] }> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	const db = sql();
	const [attRows, msgRows] = await Promise.all([
		db`
			SELECT a.*
			FROM chat_attachments a
			JOIN chat_messages m ON m.id = a.message_id
			WHERE a.channel_id = ${channelId} AND m.deleted_at IS NULL
			ORDER BY a.created_at DESC
			LIMIT 120`,
		db`
			SELECT id, author_id, body, created_at
			FROM chat_messages
			WHERE channel_id = ${channelId}
			  AND deleted_at IS NULL
			  AND body ~* 'https?://'
			ORDER BY id DESC
			LIMIT 120`,
	]);

	const attachments: ChatAttachment[] = attRows.map((ar) => ({
		id: num(ar.id),
		messageId: num(ar.message_id),
		channelId: num(ar.channel_id),
		mediaId: numNull(ar.media_id),
		projectFileId: numNull(ar.project_file_id),
		title: String(ar.title),
		url: String(ar.url),
		mimeType: String(ar.mime_type ?? ''),
		fileKind: (ar.file_kind as FileKind) ?? 'file',
		sizeBytes: numNull(ar.size_bytes),
		width: numNull(ar.width),
		height: numNull(ar.height),
		driveFileId: ar.drive_file_id ? String(ar.drive_file_id) : null,
		createdAt: iso(ar.created_at),
	}));

	const seenUrls = new Set<string>();
	const links: { url: string; messageId: number; authorId: number | null; createdAt: string; snippet: string }[] = [];
	for (const m of msgRows) {
		const body = String(m.body ?? '');
		for (const url of extractUrls(body)) {
			if (seenUrls.has(url)) continue;
			seenUrls.add(url);
			links.push({
				url,
				messageId: num(m.id),
				authorId: numNull(m.author_id),
				createdAt: iso(m.created_at),
				snippet: messageSnippet(body),
			});
		}
	}

	return { attachments, links };
}

export async function searchMessages(memberId: number, rawQuery: string, limit = 30): Promise<ChatMessage[]> {
	const parsed = parseChatSearchQuery(rawQuery);
	if (!parsed.text && !parsed.inChannel && !parsed.fromMember && !parsed.hasFile && !parsed.hasLink) {
		return [];
	}

	const db = sql();
	const likeText = parsed.text ? `%${parsed.text}%` : null;
	const inSlug = parsed.inChannel ? parsed.inChannel.toLowerCase() : null;
	const fromLike = parsed.fromMember ? `${parsed.fromMember.toLowerCase()}%` : null;

	const rows = await db`
		SELECT m.*
		FROM chat_messages m
		JOIN chat_channels c ON c.id = m.channel_id
		LEFT JOIN chat_channel_members cm ON cm.channel_id = c.id AND cm.member_id = ${memberId}
		LEFT JOIN members au ON au.id = m.author_id
		WHERE m.deleted_at IS NULL
		  AND c.archived_at IS NULL
		  AND (c.kind = 'public' OR cm.member_id IS NOT NULL)
		  ${
				parsed.text
					? db`AND (m.body_tsv @@ plainto_tsquery('simple', ${parsed.text}) OR m.body ILIKE ${likeText})`
					: db``
			}
		  ${inSlug ? db`AND (lower(c.slug) = ${inSlug} OR lower(c.name) = ${inSlug})` : db``}
		  ${fromLike ? db`AND lower(au.name) LIKE ${fromLike}` : db``}
		  ${parsed.hasFile ? db`AND EXISTS (SELECT 1 FROM chat_attachments a WHERE a.message_id = m.id)` : db``}
		  ${parsed.hasLink ? db`AND m.body ~* 'https?://'` : db``}
		ORDER BY m.id DESC
		LIMIT ${Math.min(limit, 60)}`;

	return hydrateMessages(rows, memberId);
}

export async function storeChatMedia(
	channelId: number,
	memberId: number,
	input: {
		filename: string;
		bytes: Uint8Array;
		width?: number | null;
		height?: number | null;
		originalBytes?: number | null;
	},
): Promise<{
	mediaId: number;
	url: string;
	mimeType: string;
	title: string;
	sizeBytes: number;
	width: number | null;
	height: number | null;
}> {
	await ensureChannelAccess(channelId, memberId, { autoJoinPublic: true });
	if (input.bytes.byteLength === 0) throw new ChatError(400, 'Image is empty.');
	if (input.bytes.byteLength > MAX_COMPRESSED_IMAGE_BYTES) {
		throw new ChatError(413, 'Image exceeds the 2 MB compressed limit. Upload large originals via Google Drive.');
	}

	const mimeType = detectImageMime(input.bytes);
	if (!mimeType) {
		throw new ChatError(415, 'Only WebP, PNG, JPEG, or GIF images are supported for inline chat media.');
	}

	const sha256 = createHash('sha256').update(input.bytes).digest('hex');
	const safeName = (input.filename || 'image.webp').replace(/[^\w.\- ()]/g, '_').slice(0, 120);
	const buf = Buffer.from(input.bytes);

	const [row] = await sql()`
		INSERT INTO chat_media (channel_id, uploaded_by, filename, mime_type, width, height, original_bytes, compressed_bytes, sha256, data)
		VALUES (
			${channelId},
			${memberId},
			${safeName},
			${mimeType},
			${input.width ?? null},
			${input.height ?? null},
			${input.originalBytes ?? input.bytes.byteLength},
			${input.bytes.byteLength},
			${sha256},
			${buf}
		)
		RETURNING id`;

	const mediaId = num(row.id);
	return {
		mediaId,
		url: `/api/chat/media/${mediaId}`,
		mimeType,
		title: safeName,
		sizeBytes: input.bytes.byteLength,
		width: input.width ?? null,
		height: input.height ?? null,
	};
}

export async function getChatMedia(
	mediaId: number,
	memberId: number,
): Promise<{ data: Uint8Array; mimeType: string; filename: string; sha256: string } | null> {
	const [r] = await sql()`SELECT channel_id, mime_type, filename, sha256, data FROM chat_media WHERE id = ${mediaId}`;
	if (!r) return null;
	await ensureChannelAccess(num(r.channel_id), memberId);
	return {
		data: r.data as Uint8Array,
		mimeType: String(r.mime_type),
		filename: String(r.filename),
		sha256: String(r.sha256),
	};
}

export async function createIssueFromChatMessage(
	messageId: number,
	memberId: number,
	input: {
		projectId: number;
		title: string;
		description?: string;
		priority: 'urgent' | 'high' | 'medium' | 'low';
		type: 'epic' | 'task' | 'subtask';
		assigneeId: number | null;
	},
): Promise<{ issue: Issue; replyMessage: ChatMessage }> {
	const msg = await getMessageById(messageId, memberId);
	if (!msg) throw new ChatError(404, 'Message not found.');

	const threadRootId = msg.parentId ?? msg.id;
	const sourceLink = `/chat/${msg.channelId}?thread=${threadRootId}`;
	const description = (input.description?.trim() || msg.body.trim()) + `\n\n---\n_Created from [Nomi Chat thread](${sourceLink})_`;

	const issue = await createIssue(
		{
			projectId: input.projectId,
			type: input.type,
			parentId: null,
			sprintId: null,
			title: input.title,
			description,
			status: 'todo',
			priority: input.priority,
			assigneeId: input.assigneeId,
			startDate: null,
			dueDate: null,
			estimate: '',
			recur: '',
			labels: ['from-chat'],
			githubBranch: '',
			githubPrUrl: '',
			wikiSlug: '',
			releaseTag: '',
			blockedByIds: [],
		},
		memberId,
	);

	// Copy any attachments on the message into the new issue's project_files
	for (const att of msg.attachments) {
		await createProjectFile({
			projectId: input.projectId,
			issueId: issue.id,
			title: att.title,
			url: att.url,
			mimeType: att.mimeType,
			fileKind: att.fileKind,
			sizeBytes: att.sizeBytes,
			driveFileId: att.driveFileId,
			driveOwnerUserId: null,
			managedByPortal: false,
			addedBy: memberId,
		});
	}

	// Update original message metadata with created issue link
	const db = sql();
	const nextMeta: ChatMessageMetadata = {
		...msg.metadata,
		issueKeys: [...new Set([...(msg.metadata.issueKeys ?? []), issue.key])],
		createdIssueId: issue.id,
		createdIssueKey: issue.key,
		createdIssueTitle: issue.title,
	};
	await db`UPDATE chat_messages SET metadata = ${db.json(nextMeta)} WHERE id = ${msg.id}`;
	await publishChatEvent({ type: 'message:update', channelId: msg.channelId, messageId: msg.id, parentId: msg.parentId });

	// Post compact system confirmation in the thread
	const replyMessage = await createMessage(msg.channelId, null, {
		parentId: threadRootId,
		botName: 'Portal',
		body: `Tracked as **${issue.key}** — ${issue.title}`,
		extraMetadata: {
			issueKeys: [issue.key],
			createdIssueId: issue.id,
			createdIssueKey: issue.key,
			createdIssueTitle: issue.title,
		},
	});

	const freshIssue = (await getIssueById(issue.id)) ?? issue;
	return { issue: freshIssue, replyMessage };
}
