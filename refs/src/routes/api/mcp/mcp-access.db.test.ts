import type { RequestEvent } from '@sveltejs/kit';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { handle } from '../../../hooks.server';
import { setUp } from '$server/accounts';
import { listKeys, makeKey, turnOffKey } from '$server/agent-keys';
import { openTestDb, sampleRef, type TestDb } from '$server/test-db';
import { DELETE, GET, POST } from './+server';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('/api/mcp', () => {
	let db: TestDb;
	let key: string;
	let admin: Parameters<typeof makeKey>[1];

	beforeAll(async () => {
		db = await openTestDb();
		await db.add(sampleRef('0001', { title: 'Kopi Kenangan poster' }));
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		admin = made.person;
		const answer = await makeKey('Claude Code', admin, false);
		if ('problem' in answer) throw new Error(answer.problem);
		key = answer.key;
	});
	afterAll(() => db?.close());

	const send = async (body: unknown, authorization = `Bearer ${key}`, method = 'POST') => {
		const url = new URL('http://localhost:5190/api/mcp');
		const request = new Request(url, { method, headers: { authorization, 'content-type': 'application/json' }, body: method === 'POST' ? (typeof body === 'string' ? body : JSON.stringify(body)) : undefined });
		const event = { url, request, locals: {}, params: {}, cookies: { get: () => undefined }, setHeaders: () => {} } as unknown as RequestEvent;
		const routes = { POST, GET, DELETE } as unknown as Record<string, (event: RequestEvent) => Promise<Response>>;
		return handle({ event, resolve: (inner: RequestEvent) => routes[method](inner) } as unknown as Parameters<typeof handle>[0]);
	};
	const ping = { jsonrpc: '2.0', id: 1, method: 'ping' };

	it('answers an agent with a key, without a sign-in', async () => {
		const response = await send(ping);
		expect([response.status, await response.json()]).toEqual([200, { jsonrpc: '2.0', id: 1, result: {} }]);
	});

	it.each(['', 'Bearer', 'Bearer refs_wrong', 'Basic abc'])('refuses "%s"', async (authorization) => {
		const response = await send(ping, authorization);
		expect(response.status).toBe(401);
		expect(response.headers.get('www-authenticate')).toContain('Bearer');
		expect((await response.json()).error.message).toBe('Send a working key from the People page: Authorization: Bearer refs_…');
	});

	it('answers a list of requests, and says nothing to a notification', async () => {
		expect(await (await send([ping, { ...ping, id: 2 }])).json()).toHaveLength(2);
		const quiet = await send({ jsonrpc: '2.0', method: 'notifications/initialized' });
		expect([quiet.status, await quiet.text()]).toEqual([202, '']);
	});

	it('answers a list one request at a time, so a long list cannot use up the server', async () => {
		const answers = await (await send(Array.from({ length: 5 }, (_, id) => ({ ...ping, id })))).json();
		expect(answers.map(({ id }: { id: number }) => id)).toEqual([0, 1, 2, 3, 4]);
		expect((await (await send([])).json()).error.code).toBe(-32600);
	});

	it('explains a body that is not JSON', async () => {
		const response = await send('{');
		expect([response.status, (await response.json()).error.code]).toEqual([400, -32700]);
	});

	it.each(['GET', 'DELETE'])('has no %s', async (method) => {
		expect((await send(null, undefined, method)).status).toBe(405);
	});

	it('has no limit on calls: 1,000 searches in a row all answer', async () => {
		for (let i = 0; i < 1000; i += 1) {
			const response = await send({ jsonrpc: '2.0', id: i, method: 'tools/call', params: { name: 'search_refs', arguments: { kind: 'poster', pictures: false } } });
			if (response.status !== 200 || (await response.json()).result.isError) throw new Error(`Search ${i + 1} failed.`);
		}
	}, 60_000);

	it('refuses a key right after it is turned off', async () => {
		await turnOffKey((await listKeys(admin))[0].id, admin);
		expect((await send(ping)).status).toBe(401);
	});
});
