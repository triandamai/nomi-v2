import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import postgres from 'postgres';

vi.mock('./meet', async (orig) => {
	const real = await orig<typeof import('./meet')>();
	let n = 0;
	return {
		...real,
		meetConfigured: () => true,
		createMeetRoom: vi.fn(async (email: string) => {
			n += 1;
			if (email.startsWith('down')) throw new real.CallError("Calls aren't available right now. Meet didn't respond.");
			return { id: `room-${n}`, slug: `abc-defg-${String(n).padStart(3, '0')}`, url: `https://meet.nomi.test/abc-defg-${String(n).padStart(3, '0')}` };
		}),
	};
});

const { closeDb, ensureReady, sql } = await import('./db');
const { ChatError, createChannel, getOrCreateDm, listMessages, loadChatOverview } = await import('./chat-repo');
const { heartbeatCall, joinCall, leaveCall, reapCalls, startCall } = await import('./calls');
const { CallError, createMeetRoom } = await import('./meet');
const { subscribeChatEvents } = await import('./chat-events');

const DB_URL = process.env.DESK_TEST_DATABASE_URL;

describe.skipIf(!DB_URL)('calls in chat', () => {
	let mario = 0;
	let trian = 0;
	let brama = 0;
	let general = 0;
	const events: { type: string; channelId?: number; call?: unknown }[] = [];

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = DB_URL!;
		await closeDb();
		await ensureReady();
		const byName = async (n: string) => Number((await sql()`SELECT id FROM members WHERE lower(name) = ${n}`)[0].id);
		mario = await byName('mario');
		trian = await byName('trian');
		brama = await byName('brama');
		for (const [email, id] of [['mario@nomi.build', mario], ['trian@nomi.build', trian], ['brama@nomi.build', brama]] as const) {
			await sql()`INSERT INTO users (email, name, password_hash, role, member_id) VALUES (${email}, ${email.split('@')[0]}, 'hash', 'member', ${id})`;
		}
		general = Number((await sql()`SELECT id FROM chat_channels WHERE slug = 'general'`)[0].id);
		subscribeChatEvents(brama, (ev) => events.push(ev as never));
	});

	afterAll(async () => {
		await closeDb();
	});

	beforeEach(async () => {
		await sql()`UPDATE chat_calls SET ended_at = now() WHERE ended_at IS NULL`;
		events.length = 0;
		vi.mocked(createMeetRoom).mockClear();
	});

	it('starts one call per channel; a second start joins it', async () => {
		const first = await startCall(general, mario);
		expect(first.url).toMatch(/^https:\/\/meet\.nomi\.test\/abc-defg-/);
		expect(first.participantIds).toEqual([mario]);
		const second = await startCall(general, trian);
		expect(second.id).toBe(first.id);
		expect(second.participantIds).toEqual([mario, trian]);
		expect(createMeetRoom).toHaveBeenCalledTimes(1);
		expect(createMeetRoom).toHaveBeenCalledWith('mario@nomi.build');
		const ov = await loadChatOverview(brama);
		expect(ov.callsEnabled).toBe(true);
		expect(ov.calls.find((c) => c.channelId === general)?.participantIds).toEqual([mario, trian]);
	});

	it('posts the call as a message from the person who started it', async () => {
		const call = await startCall(general, mario);
		const { messages } = await listMessages(general, mario, {});
		const msg = messages.find((m) => m.metadata.call?.id === call.id)!;
		expect(msg.authorId).toBe(mario);
		expect(msg.body).toBe('Started a call');
		expect(events.some((e) => e.type === 'call:update' && e.channelId === general)).toBe(true);
	});

	it('ends a call two minutes after the last person leaves and says how long it ran', async () => {
		const call = await startCall(general, mario);
		await joinCall(general, trian);
		await leaveCall(general, mario);
		expect((await heartbeatCall(general, trian))?.participantIds).toEqual([trian]);
		await leaveCall(general, trian);
		expect(await reapCalls()).toBe(0);
		await sql()`UPDATE chat_calls SET started_at = now() - interval '14 minutes', empty_since = now() - interval '3 minutes' WHERE id = ${call.id}`;
		await sql()`UPDATE chat_call_participants SET left_at = now() - interval '3 minutes' WHERE call_id = ${call.id}`;
		expect(await reapCalls()).toBe(1);
		const { messages } = await listMessages(general, mario, {});
		const rec = messages.find((m) => m.metadata.call?.id === call.id)!.metadata.call!;
		expect(rec.endedAt).toBeTruthy();
		expect(rec.durationSec).toBeGreaterThanOrEqual(10 * 60);
		expect(rec.participantIds).toEqual([mario, trian]);
		expect(events.some((e) => e.type === 'call:update' && e.channelId === general && e.call === null)).toBe(true);
		await expect(joinCall(general, brama)).rejects.toMatchObject({ status: 404 });
	});

	it('drops people whose call window stopped checking in', async () => {
		const call = await startCall(general, mario);
		await joinCall(general, trian);
		await sql()`UPDATE chat_call_participants SET last_seen_at = now() - interval '2 minutes' WHERE call_id = ${call.id} AND member_id = ${trian}`;
		const after = await heartbeatCall(general, mario);
		expect(after?.participantIds).toEqual([mario]);
		expect(await heartbeatCall(general, trian)).toBeNull();
	});

	it('keeps private conversations private', async () => {
		const dm = await getOrCreateDm([trian], mario);
		await expect(startCall(dm.id, brama)).rejects.toBeInstanceOf(ChatError);
		await expect(joinCall(dm.id, brama)).rejects.toMatchObject({ status: 403 });
		const priv = await createChannel({ name: 'founders-only', topic: '', description: '', kind: 'private', projectId: null, teamId: null, memberIds: [trian] }, mario);
		await startCall(priv.id, mario);
		expect((await loadChatOverview(brama)).calls.some((c) => c.channelId === priv.id)).toBe(false);
	});

	it('creates nothing when Meet is down', async () => {
		await sql()`UPDATE users SET email = 'down-brama@nomi.build' WHERE member_id = ${brama}`;
		const random = Number((await sql()`SELECT id FROM chat_channels WHERE slug = 'random'`)[0].id);
		await expect(startCall(random, brama)).rejects.toBeInstanceOf(CallError);
		expect((await sql()`SELECT count(*)::int AS n FROM chat_calls WHERE channel_id = ${random}`)[0].n).toBe(0);
		await sql()`UPDATE users SET email = 'brama@nomi.build' WHERE member_id = ${brama}`;
	});
});
