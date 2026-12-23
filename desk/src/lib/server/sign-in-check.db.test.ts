import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import postgres from 'postgres';
import { POST } from '../../routes/api/sign-in/check/+server';
import { hashPassword, verifyPassword } from './auth';
import { closeDb, ensureReady, sql } from './db';
import { clearFailures } from './session';

vi.mock('./auth', { spy: true });

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const run = DB_URL ? describe : describe.skip;

const KEY = 'sign-in-key-for-tests';
const PASSWORD = 'sepuluh-huruf-lebih';
const TEAM_PASSWORD = 'nomi-first-time';

run('checking a sign-in for the references site', () => {
	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = DB_URL!;
		await closeDb();
		await ensureReady();
		const password_hash = await hashPassword(PASSWORD);
		for (const [email, name, role, disabled, must_reset] of [
			['budi@nomi.build', 'Budi Santoso', 'admin', false, false],
			['sari@nomi.build', 'Sari Dewi', 'member', true, false],
			['agus@nomi.build', 'Agus Pratama', 'member', false, true],
		] as const) {
			await sql()`INSERT INTO users ${sql()({ email, name, role, disabled, must_reset, password_hash })}`;
		}
	});
	beforeEach(() => {
		process.env.DESK_SIGN_IN_KEY = KEY;
		process.env.DESK_DEFAULT_PASSWORD = TEAM_PASSWORD;
		clearFailures('budi@nomi.build', 'sari@nomi.build', 'agus@nomi.build', 'tidak.ada@nomi.build');
	});
	afterAll(async () => {
		delete process.env.DESK_SIGN_IN_KEY;
		delete process.env.DESK_DEFAULT_PASSWORD;
		await closeDb();
	});

	const check = async (email: unknown, password: unknown, key: string | null = KEY) => {
		const headers = key === null ? undefined : { authorization: `Bearer ${key}` };
		const request = new Request('http://portal.test/api/sign-in/check', { method: 'POST', headers, body: JSON.stringify({ email, password }) });
		try {
			const response = await POST({ request } as unknown as Parameters<typeof POST>[0]);
			return { status: response.status, body: await response.json() };
		} catch (thrown) {
			return { status: (thrown as { status: number }).status, body: null };
		}
	};

	it('says who the person is, and nothing that opens Portal', async () => {
		expect(await check(' Budi@nomi.build ', PASSWORD)).toEqual({ status: 200, body: { person: { email: 'budi@nomi.build', name: 'Budi Santoso', role: 'admin' } } });
		expect(await sql()`SELECT 1 FROM sessions`).toHaveLength(0);
		expect(await sql()`SELECT 1 FROM agent_tokens`).toHaveLength(0);
	});

	it('refuses a wrong password, an unknown address and one outside the team in the same words', async () => {
		for (const [email, password] of [['budi@nomi.build', 'salah'], ['tidak.ada@nomi.build', PASSWORD], ['budi@gmail.com', PASSWORD], [7, null]]) {
			expect(await check(email, password)).toEqual({ status: 401, body: { refused: 'mismatch' } });
		}
	});

	it('says an account is off only to someone who knows its password', async () => {
		expect((await check('sari@nomi.build', 'salah')).body).toEqual({ refused: 'mismatch' });
		expect((await check('sari@nomi.build', PASSWORD)).body).toEqual({ refused: 'off' });
	});

	it('sends a person with the first-time password to Portal, and makes no account', async () => {
		for (const email of ['agus@nomi.build', 'baru@nomi.build']) {
			expect((await check(email, TEAM_PASSWORD)).body).toEqual({ refused: 'first-password' });
		}
		expect((await check('agus@nomi.build', PASSWORD)).body).toEqual({ refused: 'mismatch' });
		expect(await sql()`SELECT 1 FROM users WHERE email = 'baru@nomi.build'`).toHaveLength(0);
	});

	it('stops after five wrong tries for one address, and leaves everyone else alone', async () => {
		for (let i = 0; i < 5; i++) await check('budi@nomi.build', 'salah');
		expect(await check('budi@nomi.build', PASSWORD)).toEqual({ status: 429, body: { refused: 'too-many' } });
		expect((await check('sari@nomi.build', PASSWORD)).body).toEqual({ refused: 'off' });
	});

	it('stops after five wrong tries sent at the same moment', async () => {
		const answers = await Promise.all(Array.from({ length: 12 }, () => check('budi@nomi.build', 'salah')));
		expect(answers.filter(({ status }) => status === 401)).toHaveLength(5);
		expect(answers.filter(({ status }) => status === 429)).toHaveLength(7);
	});

	it.each(['budi@nomi.build', 'agus@nomi.build', 'tidak.ada@nomi.build'])('does the same work for %s, so the time says nothing', async (email) => {
		vi.mocked(verifyPassword).mockClear();
		await check(email, 'salah');
		expect(verifyPassword).toHaveBeenCalledTimes(1);
	});

	it('answers only the site that has the key', async () => {
		for (const key of [null, '', 'another-key-for-tests']) expect((await check('budi@nomi.build', PASSWORD, key)).status).toBe(401);
		for (const setting of ['', 'short']) {
			process.env.DESK_SIGN_IN_KEY = setting;
			expect((await check('budi@nomi.build', PASSWORD, setting)).status).toBe(401);
		}
		delete process.env.DESK_SIGN_IN_KEY;
		process.env.DESK_BRAIN_TOKEN = KEY;
		expect((await check('budi@nomi.build', PASSWORD)).status).toBe(401);
		delete process.env.DESK_BRAIN_TOKEN;
	});
});
