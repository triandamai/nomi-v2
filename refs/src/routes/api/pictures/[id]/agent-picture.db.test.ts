import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { RequestEvent } from '@sveltejs/kit';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { handle } from '../../../../hooks.server';
import { setUp } from '$server/accounts';
import { makeKey } from '$server/agent-keys';
import { sql } from '$server/db';
import { pictureKey, pictureStore } from '$server/pictures';
import { openTestDb, sampleRef, type TestDb } from '$server/test-db';
import { GET } from './+server';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('/api/pictures', () => {
	let db: TestDb;
	let folder: string;
	let key: string;

	beforeAll(async () => {
		db = await openTestDb();
		await db.add(sampleRef('0001'), sampleRef('0002', { state: 'hidden' }));
		await sql()`UPDATE refs SET picture_tag = 'abc'`;
		folder = await mkdtemp(join(tmpdir(), 'refs-pictures-'));
		process.env.REFS_PICTURES_DIR = folder;
		for (const id of ['0001', '0002']) await pictureStore(process.env).save(pictureKey(id, 'large'), new Uint8Array([1, 2, 3]));
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		const answer = await makeKey('Nomi', made.person, false);
		if ('problem' in answer) throw new Error(answer.problem);
		key = answer.key;
	});
	afterAll(async () => {
		await rm(folder, { recursive: true });
		await db.close();
	});

	const get = async (id: string, headers: Record<string, string>) => {
		const url = new URL(`http://localhost:5190/api/pictures/${id}`);
		const event = { url, request: new Request(url, { headers }), locals: {}, params: { id }, cookies: { get: () => undefined }, setHeaders: () => {} } as unknown as RequestEvent;
		return handle({ event, resolve: (inner: RequestEvent) => (GET as unknown as (event: RequestEvent) => Promise<Response>)(inner) } as unknown as Parameters<typeof handle>[0]);
	};

	it('gives an agent with a key the picture', async () => {
		const response = await get('0001', { authorization: `Bearer ${key}` });
		expect([response.status, response.headers.get('content-type')]).toEqual([200, 'image/webp']);
		expect([...new Uint8Array(await response.arrayBuffer())]).toEqual([1, 2, 3]);
	});

	it.each(['', 'Bearer refs_wrong'])('refuses "%s"', async (authorization) => {
		expect((await get('0001', { authorization })).status).toBe(401);
	});

	it.each(['0002', 'gone'])('has no picture of %s', async (id) => {
		await expect(get(id, { authorization: `Bearer ${key}` })).rejects.toMatchObject({ status: 404 });
	});
});
