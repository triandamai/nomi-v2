import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import * as accounts from './accounts';
import { sql } from './db';
import { openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;
const password = 'sepuluh-huruf-lebih';

suite('accounts', () => {
	let db: TestDb;
	let admin: accounts.Person;

	beforeAll(async () => {
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		db = await openTestDb();
	});
	afterAll(() => db?.close());

	it('needs the right setup token and a team address for the first account', async () => {
		const first = { email: 'Mario@Nomi.build ', name: 'Mario', password, token: 'setup-token-for-tests' };
		expect(await accounts.needsSetup()).toBe(true);
		expect(await accounts.setUp({ ...first, token: 'wrong' })).toEqual({ problem: 'The setup token is wrong.' });
		expect(await accounts.setUp({ ...first, email: 'mario@gmail.com' })).toEqual({ problem: 'Use your @nomi.build address.' });
		expect(await accounts.setUp({ ...first, email: 'mario@evil-nomi.build' })).toEqual({ problem: 'Use your @nomi.build address.' });
		expect(await accounts.setUp({ ...first, password: 'pendek' })).toEqual({ problem: 'Use at least 10 characters.' });
		const made = await accounts.setUp(first);
		expect(made).toMatchObject({ person: { email: 'mario@nomi.build', name: 'Mario', role: 'admin' } });
		admin = (made as { person: accounts.Person }).person;
	});

	it('closes setup after the first account', async () => {
		expect(await accounts.needsSetup()).toBe(false);
		expect(await accounts.setUp({ email: 'x@nomi.build', name: 'X', password, token: 'setup-token-for-tests' })).toEqual({ problem: 'Setup is already done. Sign in instead.' });
	});

	it('signs in with the right password only', async () => {
		expect(await accounts.signIn(' MARIO@nomi.build', password)).toMatchObject({ person: { id: admin.id } });
		expect(await accounts.signIn('mario@nomi.build', 'salah-sekali')).toEqual({ problem: 'That email and password don’t match.', isWrongPassword: true });
		expect(await accounts.signIn('nobody@nomi.build', password)).toEqual({ problem: 'That email and password don’t match.', isWrongPassword: true });
	});

	it('keeps a session until sign-out, and stores only a hash of its token', async () => {
		const { token } = await accounts.startSession(admin.id);
		expect(await accounts.personForSession(token)).toMatchObject({ id: admin.id });
		expect(await sql()`SELECT 1 FROM sessions WHERE token_hash = ${token}`).toHaveLength(0);
		await accounts.endSession(token);
		expect(await accounts.personForSession(token)).toBeNull();
	});

	it('refuses an expired session', async () => {
		const { token } = await accounts.startSession(admin.id);
		await sql()`UPDATE sessions SET expires_at = now() - interval '1 minute'`;
		expect(await accounts.personForSession(token)).toBeNull();
	});

	it('lets an invite be used once', async () => {
		expect(await accounts.invite('trian@gmail.com', admin.id)).toEqual({ problem: 'Use your @nomi.build address.' });
		expect(await accounts.invite('mario@nomi.build', admin.id)).toEqual({ problem: 'mario@nomi.build already has an account.' });
		const { token } = (await accounts.invite('trian@nomi.build', admin.id)) as { token: string };
		expect(await accounts.invitedEmail(token)).toBe('trian@nomi.build');
		expect(await accounts.join(token, { name: 'Trian', password: 'pendek' })).toEqual({ problem: 'Use at least 10 characters.' });
		const answers = await Promise.all([accounts.join(token, { name: 'Trian', password }), accounts.join(token, { name: 'Trian', password })]);
		expect(answers.filter((answer) => 'person' in answer)).toHaveLength(1);
		expect(await accounts.invitedEmail(token)).toBeNull();
		expect(await accounts.signIn('trian@nomi.build', password)).toMatchObject({ person: { role: 'member' } });
	});

	it('makes an older invite useless when a new one is made', async () => {
		const older = (await accounts.invite('herry@nomi.build', admin.id)) as { token: string };
		const newer = (await accounts.invite('herry@nomi.build', admin.id)) as { token: string };
		expect(await accounts.invitedEmail(older.token)).toBeNull();
		expect(await accounts.invitedEmail(newer.token)).toBe('herry@nomi.build');
	});

	it('locks out a turned-off account at once', async () => {
		const { person } = (await accounts.signIn('trian@nomi.build', password)) as { person: accounts.Person };
		const { token } = await accounts.startSession(person.id);
		await accounts.setDisabled(person.id, true, admin.id);
		expect(await accounts.personForSession(token)).toBeNull();
		expect(await accounts.signIn('trian@nomi.build', password)).toEqual({ problem: 'This account is turned off. Ask an admin.', isWrongPassword: false });
	});

	it('does not let an admin turn off their own account', async () => {
		await accounts.setDisabled(admin.id, true, admin.id);
		expect(await accounts.signIn('mario@nomi.build', password)).toMatchObject({ person: { id: admin.id } });
	});
});
