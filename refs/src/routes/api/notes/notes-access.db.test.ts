import type { RequestEvent } from '@sveltejs/kit';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { handle } from '../../../hooks.server';
import { setUp } from '$server/accounts';
import { listKeys, makeKey, turnOffKey } from '$server/agent-keys';
import { sql } from '$server/db';
import { importNotes } from '$server/notes';
import { openTestDb, sampleRef, type TestDb } from '$server/test-db';
import { GET } from './+server';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('/api/notes', () => {
	let db: TestDb;
	let key: string;
	let admin: Parameters<typeof makeKey>[1];

	beforeAll(async () => {
		db = await openTestDb();
		await db.add(sampleRef('0001', { kind: 'app' }), sampleRef('0002', { kind: 'app' }));
		await importNotes(sql(), [{ id: '0001', readable: 'yes', uses: ['book'], note: 'Layout: A calendar on the left.' }]);
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		admin = made.person;
		const answer = await makeKey('Nomi', admin, false);
		if ('problem' in answer) throw new Error(answer.problem);
		key = answer.key;
	});
	afterAll(() => db?.close());

	const get = async (headers: Record<string, string>) => {
		const url = new URL('http://localhost:5190/api/notes');
		const event = { url, request: new Request(url, { headers }), locals: {}, params: {}, cookies: { get: () => undefined }, setHeaders: () => {} } as unknown as RequestEvent;
		return handle({ event, resolve: (inner: RequestEvent) => (GET as unknown as (event: RequestEvent) => Promise<Response>)(inner) } as unknown as Parameters<typeof handle>[0]);
	};
	const signed = () => ({ authorization: `Bearer ${key}` });

	it('gives an agent with a key every design that has a note', async () => {
		const response = await get(signed());
		expect(response.status).toBe(200);
		expect((await response.json()).designs).toMatchObject([{ id: '0001', uses: ['book'], note: 'Layout: A calendar on the left.' }]);
	});

	it('answers without the list when nothing changed', async () => {
		const etag = (await get(signed())).headers.get('etag')!;
		const same = await get({ ...signed(), 'if-none-match': etag });
		expect([same.status, await same.text()]).toEqual([304, '']);
		await importNotes(sql(), [{ id: '0002', readable: 'partly', uses: ['pay'], note: 'Layout: One card.' }]);
		expect((await get({ ...signed(), 'if-none-match': etag })).status).toBe(200);
	});

	it.each(['', 'Bearer refs_wrong'])('refuses "%s"', async (authorization) => {
		expect((await get({ authorization })).status).toBe(401);
	});

	it('refuses a key right after it is turned off', async () => {
		await turnOffKey((await listKeys(admin))[0].id, admin);
		expect((await get(signed())).status).toBe(401);
	});
});
