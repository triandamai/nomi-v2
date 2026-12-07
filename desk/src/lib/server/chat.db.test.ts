import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import { closeDb, ensureReady, sql } from './db';
import {
	ChatError,
	createChannel,
	createIssueFromChatMessage,
	createMessage,
	deleteMessage,
	getChatMedia,
	getOrCreateDm,
	listChannelFilesAndLinks,
	listMessages,
	listSavedMessages,
	listUserThreads,
	loadChatOverview,
	markChannelRead,
	searchMessages,
	storeChatMedia,
	toggleReaction,
	toggleSavedMessage,
	updateChannelPrefs,
	updateMessage,
} from './chat-repo';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const run = DB_URL ? describe : describe.skip;

// Minimal valid 1x1 WebP header + VP8 chunk
const TINY_WEBP = new Uint8Array([
	0x52, 0x49, 0x46, 0x46, 0x1a, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50, 0x56, 0x50, 0x38, 0x20, 0x0e, 0x00, 0x00, 0x00,
	0x30, 0x01, 0x00, 0x9d, 0x01, 0x2a, 0x01, 0x00, 0x01, 0x00, 0x01, 0x40, 0x25, 0xa4,
]);

run('chat-repo against Postgres', () => {
	let marioId = 0;
	let trianId = 0;
	let bramaId = 0;
	let kanProjectId = 0;

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = DB_URL!;
		await closeDb();
		await ensureReady();
		const members = await sql()`SELECT id, name FROM members ORDER BY id`;
		marioId = Number(members.find((m) => String(m.name).toLowerCase() === 'mario')?.id ?? members[0].id);
		trianId = Number(members.find((m) => String(m.name).toLowerCase() === 'trian')?.id ?? members[1].id);
		bramaId = Number(members.find((m) => String(m.name).toLowerCase() === 'brama')?.id ?? members[2].id);
		const [kan] = await sql()`SELECT id FROM projects WHERE key = 'KAN'`;
		kanProjectId = Number(kan.id);
	});

	afterAll(async () => {
		await closeDb();
	});

	it('seeds default, project, and team channels idempotently', async () => {
		const ov = await loadChatOverview(marioId);
		const slugs = ov.channels.map((c) => c.slug);
		expect(slugs).toContain('general');
		expect(slugs).toContain('ship-log');
		expect(slugs).toContain('random');
		expect(ov.channels.some((c) => c.projectId === kanProjectId)).toBe(true);
		expect(ov.channels.some((c) => c.teamId !== null)).toBe(true);
		expect(ov.recentPreview.length).toBeGreaterThan(0);
	});

	it('enforces private channel isolation and supports DMs + threads + reactions + bookmarks', async () => {
		const priv = await createChannel(
			{
				name: 'Founders Vault',
				topic: 'Private decisions',
				description: 'Only Mario & Trian',
				kind: 'private',
				projectId: null,
				teamId: null,
				memberIds: [marioId, trianId],
			},
			marioId,
		);
		expect(priv.kind).toBe('private');
		expect(priv.slug).toBe('founders-vault');

		// Brama cannot access the private channel
		const bramaOv = await loadChatOverview(bramaId);
		expect(bramaOv.channels.some((c) => c.id === priv.id)).toBe(false);
		await expect(listMessages(priv.id, bramaId)).rejects.toThrow(ChatError);

		// Mario sends message mentioning @trian & KAN-44
		const parent = await createMessage(priv.id, marioId, {
			body: 'Hey @trian please check KAN-44 and https://nomi.build/docs',
		});
		expect(parent.metadata.issueKeys).toContain('KAN-44');
		expect(parent.metadata.mentionedMemberIds).toContain(trianId);

		// Trian sees unread & mention count before marking read
		const trianBefore = await loadChatOverview(trianId);
		const privForTrian = trianBefore.channels.find((c) => c.id === priv.id)!;
		expect(privForTrian.unreadCount).toBe(1);
		expect(privForTrian.mentionCount).toBe(1);

		// Trian replies in thread with alsoSentToChannel = true
		const reply = await createMessage(priv.id, trianId, {
			parentId: parent.id,
			alsoSentToChannel: true,
			body: 'On it! Will push fix shortly.',
		});
		expect(reply.parentId).toBe(parent.id);

		const threadView = await listMessages(priv.id, marioId, { parentId: parent.id });
		expect(threadView.messages.length).toBe(2);
		expect(threadView.messages[0].replyCount).toBe(1);

		const threads = await listUserThreads(trianId);
		expect(threads.some((t) => t.id === parent.id)).toBe(true);

		// Reactions & saved bookmarks
		const reacts = await toggleReaction(parent.id, trianId, '🔥');
		expect(reacts['🔥']).toEqual([trianId]);
		const savedOn = await toggleSavedMessage(parent.id, trianId);
		expect(savedOn).toBe(true);
		const savedList = await listSavedMessages(trianId);
		expect(savedList.some((m) => m.id === parent.id)).toBe(true);

		// Edit, pin, mark read, star
		const edited = await updateMessage(parent.id, marioId, true, { body: 'Hey @trian updated KAN-44 https://nomi.build/docs', pinned: true });
		expect(edited.pinnedAt).not.toBeNull();
		expect(edited.editedAt).not.toBeNull();

		await updateChannelPrefs(priv.id, trianId, { starred: true });
		await markChannelRead(priv.id, trianId);
		const trianAfter = await loadChatOverview(trianId);
		expect(trianAfter.channels.find((c) => c.id === priv.id)!.unreadCount).toBe(0);

		// Files & Links gallery extracts the URL
		const fl = await listChannelFilesAndLinks(priv.id, marioId);
		expect(fl.links.some((l) => l.url === 'https://nomi.build/docs')).toBe(true);

		// Search scoped by private membership
		const foundByMario = await searchMessages(marioId, 'in:founders-vault has:link KAN-44');
		expect(foundByMario.some((m) => m.id === parent.id)).toBe(true);
		const foundByBrama = await searchMessages(bramaId, 'KAN-44 in:founders-vault');
		expect(foundByBrama.length).toBe(0);

		// DM idempotency
		const dm1 = await getOrCreateDm([trianId], marioId);
		const dm2 = await getOrCreateDm([marioId], trianId);
		expect(dm1.id).toBe(dm2.id);

		// Soft delete reply decrements reply_count
		await deleteMessage(reply.id, trianId, false);
		const afterDel = await listMessages(priv.id, marioId, { parentId: parent.id });
		expect(afterDel.messages.length).toBe(1);
		expect(afterDel.messages[0].replyCount).toBe(0);
	});

	it('stores WhatsApp-style compressed WebP media with magic-byte guards and creates tracked issues from messages', async () => {
		const ov = await loadChatOverview(marioId);
		const kanCh = ov.channels.find((c) => c.projectId === kanProjectId)!;

		// Reject non-image spoofed payload
		await expect(
			storeChatMedia(kanCh.id, marioId, {
				filename: 'evil.webp',
				bytes: new TextEncoder().encode('not-an-image-at-all'),
			}),
		).rejects.toThrow(ChatError);

		// Accept valid WebP image
		const stored = await storeChatMedia(kanCh.id, marioId, {
			filename: 'bug-screenshot.webp',
			bytes: TINY_WEBP,
			width: 1200,
			height: 800,
			originalBytes: 420_000,
		});
		expect(stored.mimeType).toBe('image/webp');
		expect(stored.url).toBe(`/api/chat/media/${stored.mediaId}`);

		const fetched = await getChatMedia(stored.mediaId, trianId);
		expect(fetched).not.toBeNull();
		expect(fetched!.data.byteLength).toBe(TINY_WEBP.byteLength);

		// Send message with compressed media attachment, then 1-click convert to Issue
		const msg = await createMessage(kanCh.id, marioId, {
			body: 'Checkout button clips on 390px mobile — see screenshot',
			attachments: [
				{
					mediaId: stored.mediaId,
					title: stored.title,
					url: stored.url,
					mimeType: stored.mimeType,
					fileKind: 'image',
					sizeBytes: stored.sizeBytes,
					width: 1200,
					height: 800,
				},
			],
		});

		const { issue, replyMessage } = await createIssueFromChatMessage(msg.id, marioId, {
			projectId: kanProjectId,
			title: 'Fix checkout button clip on 390px mobile',
			priority: 'high',
			type: 'task',
			assigneeId: trianId,
		});
		expect(issue.key).toMatch(/^KAN-\d+$/);
		expect(issue.fileCount).toBe(1);
		expect(replyMessage.botName).toBe('Portal');
		expect(replyMessage.body).toContain(issue.key);
	});
});
