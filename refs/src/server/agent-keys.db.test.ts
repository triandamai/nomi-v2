import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { invite, join, setDisabled, setUp, type Person } from './accounts';
import { recordKeyUse, listKeys, makeKey, turnOffKey } from './agent-keys';
import { sql } from './db';
import { openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('agent keys', () => {
	let db: TestDb;
	let mario: Person;
	let budi: Person;

	const personIn = (answer: { person: Person } | { problem: string }) => {
		if ('problem' in answer) throw new Error(answer.problem);
		return answer.person;
	};
	const keyIn = (answer: { key: string } | { problem: string }) => {
		if ('problem' in answer) throw new Error(answer.problem);
		return answer.key;
	};

	beforeAll(async () => {
		db = await openTestDb();
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		mario = personIn(await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' }));
		const asked = await invite('budi@nomi.build', mario.id);
		if ('problem' in asked) throw new Error(asked.problem);
		budi = personIn(await join(asked.token, { name: 'Budi Santoso', password: 'sepuluh-huruf-lebih' }));
	});
	afterAll(() => db?.close());

	it('lets an agent in with its key, counts each use, and stores only a hash', async () => {
		const key = keyIn(await makeKey('Claude Code', mario, true));
		expect(key).toMatch(/^refs_[\w-]{43}$/);
		expect(await recordKeyUse(key)).toEqual({ keyId: expect.any(Number), canAdd: true, canFill: false });
		await recordKeyUse(key);
		const [row] = (await listKeys(mario)).filter(({ name }) => name === 'Claude Code');
		expect(row).toMatchObject({ uses: 2, start: key.slice(0, 9), madeBy: 'Mario', canAdd: true, off: false });
		expect(row.lastUsedAt).toBeInstanceOf(Date);
		expect(JSON.stringify(await sql()`SELECT * FROM agent_keys`)).not.toContain(key);
	});

	it('refuses a made-up key and a key without a name', async () => {
		expect(await recordKeyUse('refs_made-up')).toBeNull();
		expect(await recordKeyUse('')).toBeNull();
		expect(await makeKey('   ', mario, false)).toEqual({ problem: 'Give the key a name, such as Claude Code.' });
		expect(await makeKey('x'.repeat(61), mario, false)).toEqual({ problem: 'Use at most 60 characters.' });
	});

	it('lets only an admin make a key that fills the library, for as long as they are one', async () => {
		expect(await makeKey('Library', budi, false, true)).toEqual({ problem: 'Only an admin can make a key that fills the library.' });
		const key = keyIn(await makeKey('Library', mario, false, true));
		expect(await recordKeyUse(key)).toMatchObject({ canAdd: false, canFill: true });
		expect((await listKeys(mario)).find(({ name }) => name === 'Library')).toMatchObject({ canFill: true });
		await sql()`UPDATE people SET role = 'member' WHERE id = ${mario.id}`;
		expect(await recordKeyUse(key)).toMatchObject({ canFill: false });
		await sql()`UPDATE people SET role = 'admin' WHERE id = ${mario.id}`;
	});

	it('stops a key the moment it is turned off', async () => {
		const key = keyIn(await makeKey('Cursor', budi, false));
		const [{ id }] = await listKeys(budi);
		await turnOffKey(id, budi);
		expect(await recordKeyUse(key)).toBeNull();
	});

	it('shows members their own keys only, and lets them turn off no others', async () => {
		const key = keyIn(await makeKey('Codex', mario, false));
		const mine = (await listKeys(mario)).find(({ name }) => name === 'Codex');
		expect((await listKeys(budi)).map(({ madeBy }) => madeBy)).toEqual(['Budi Santoso']);
		await turnOffKey(mine!.id, budi);
		expect(await recordKeyUse(key)).toMatchObject({ canAdd: false });
	});

	it('stops the keys of a person who is turned off, for good', async () => {
		const key = keyIn(await makeKey('Sora', budi, false));
		await setDisabled(budi.id, true, mario.id);
		expect(await recordKeyUse(key)).toBeNull();
		await setDisabled(budi.id, false, mario.id);
		expect(await recordKeyUse(key)).toBeNull();
	});
});
