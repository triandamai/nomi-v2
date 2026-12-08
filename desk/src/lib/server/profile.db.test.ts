import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import { closeDb, ensureReady, sql } from './db';
import { getMemberAvatar, loadWorkspace, ProfileError, removeMemberAvatar, setMemberAvatar, updateProfileName } from './repo';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const PNG = Uint8Array.from(Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64'));

describe.skipIf(!DB_URL)('profile: name and picture', () => {
	let prevUrl: string | undefined;
	let userId = 0;
	let marioId = 0;

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		prevUrl = process.env.DATABASE_URL;
		process.env.DATABASE_URL = DB_URL;
		await closeDb();
		await ensureReady();
		marioId = (await sql()`SELECT id FROM members WHERE name = 'Mario'`)[0].id;
		userId = (await sql()`INSERT INTO users (email, name, password_hash, role, member_id) VALUES ('mario-profile@nomi.build', 'Mario', 'hash', 'member', ${marioId}) RETURNING id`)[0].id;
	});

	afterAll(async () => {
		await closeDb();
		process.env.DATABASE_URL = prevUrl;
	});

	it('renames the account and the team member together', async () => {
		await updateProfileName(userId, marioId, '  Mario Prasetyo ');
		const [u] = await sql()`SELECT name FROM users WHERE id = ${userId}`;
		const [m] = await sql()`SELECT name FROM members WHERE id = ${marioId}`;
		expect(u.name).toBe('Mario Prasetyo');
		expect(m.name).toBe('Mario Prasetyo');
	});

	it('refuses a name a teammate already uses, or an empty one', async () => {
		await expect(updateProfileName(userId, marioId, 'Trian')).rejects.toBeInstanceOf(ProfileError);
		await expect(updateProfileName(userId, marioId, ' ')).rejects.toBeInstanceOf(ProfileError);
		await expect(updateProfileName(userId, marioId, 'x'.repeat(61))).rejects.toBeInstanceOf(ProfileError);
		expect((await sql()`SELECT name FROM members WHERE id = ${marioId}`)[0].name).toBe('Mario Prasetyo');
	});

	it('stores, serves, replaces and removes a profile picture', async () => {
		expect((await loadWorkspace()).members.find((m) => m.id === marioId)?.avatarUrl).toBeNull();
		await setMemberAvatar(marioId, PNG);
		const url = (await loadWorkspace()).members.find((m) => m.id === marioId)?.avatarUrl;
		expect(url).toMatch(new RegExp(`^/api/avatars/${marioId}\\?v=[0-9a-f]{10}$`));
		const got = await getMemberAvatar(marioId);
		expect(got?.mimeType).toBe('image/png');
		expect(Buffer.from(got!.data).equals(Buffer.from(PNG))).toBe(true);

		await removeMemberAvatar(marioId);
		expect(await getMemberAvatar(marioId)).toBeNull();
		expect((await loadWorkspace()).members.find((m) => m.id === marioId)?.avatarUrl).toBeNull();
	});

	it('refuses files that are not images, and images over 2 MB', async () => {
		await expect(setMemberAvatar(marioId, Uint8Array.from(Buffer.from('<svg onload=alert(1)>')))).rejects.toBeInstanceOf(ProfileError);
		const big = new Uint8Array(2 * 1024 * 1024 + 1);
		big.set(PNG);
		await expect(setMemberAvatar(marioId, big)).rejects.toBeInstanceOf(ProfileError);
	});
});
