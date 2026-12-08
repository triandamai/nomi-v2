import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import { closeDb, ensureReady, sql } from './db';
import { countPushSubscriptions, deletePushSubscription, getNotificationPrefs, saveNotificationPrefs, savePushSubscription } from './push';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const run = DB_URL ? describe : describe.skip;

run('push notifications & preferences Postgres integration', () => {
	let memberId = 0;
	let userId = 0;

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = DB_URL!;
		await closeDb();
		await ensureReady();

		const db = sql();
		const [m] = await db`SELECT id FROM members ORDER BY id LIMIT 1`;
		memberId = Number(m.id);
		const [u] = await db`
			INSERT INTO users (email, name, role, member_id, password_hash)
			VALUES ('mario@nomi.build', 'Mario', 'admin', ${memberId}, 'hash')
			RETURNING id`;
		userId = Number(u.id);
	});

	afterAll(async () => {
		await closeDb();
	});

	it('persists notification sound presets, scope, and quiet hours per member', async () => {
		const initial = await getNotificationPrefs(memberId);
		expect(initial.soundPreset).toBe('knock');
		expect(initial.soundEnabled).toBe(true);
		expect(initial.notifyScope).toBe('all');

		const updated = await saveNotificationPrefs(memberId, {
			soundPreset: 'chime',
			notifyScope: 'mentions_dms',
			muteActiveChannel: false,
			dndStart: '22:30',
			dndEnd: '07:30',
		});
		expect(updated).toEqual({
			soundEnabled: true,
			soundPreset: 'chime',
			notifyScope: 'mentions_dms',
			muteActiveChannel: false,
			dndStart: '22:30',
			dndEnd: '07:30',
		});

		const reloaded = await getNotificationPrefs(memberId);
		expect(reloaded.soundPreset).toBe('chime');
		expect(reloaded.dndStart).toBe('22:30');
	});

	it('upserts and deletes browser Web Push subscriptions cleanly', async () => {
		expect(await countPushSubscriptions(userId)).toBe(0);

		const endpoint = 'https://fcm.googleapis.com/fcm/send/example-token-123';
		await savePushSubscription(userId, memberId, { endpoint, p256dh: 'BOr7_p256dh_key_value', auth: 'auth_secret_123' }, 'Mozilla/5.0');
		expect(await countPushSubscriptions(userId)).toBe(1);

		// Upsert same endpoint does not duplicate
		await savePushSubscription(userId, memberId, { endpoint, p256dh: 'BOr7_p256dh_updated', auth: 'auth_secret_456' }, 'Mozilla/5.0');
		expect(await countPushSubscriptions(userId)).toBe(1);

		await deletePushSubscription(userId, endpoint);
		expect(await countPushSubscriptions(userId)).toBe(0);
	});
});
