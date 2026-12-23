import type { RequestEvent } from '@sveltejs/kit';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { handle } from './hooks.server';
import { GET } from './routes/picture/[id]/[size]/+server';
import { GET as GET_REMOVED } from './routes/removed/[id]/+server';
import { setUp, startSession } from '$server/accounts';
import { pictureStore } from '$server/pictures';
import { setRemoved } from '$server/refs';
import { openTestDb, sampleRef, type TestDb } from '$server/test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('who can see what', () => {
	let db: TestDb;
	let folder: string;
	let session: string;
	let personId: number;

	beforeAll(async () => {
		db = await openTestDb();
		folder = await mkdtemp(join(tmpdir(), 'refs-access-'));
		process.env.REFS_PICTURES_DIR = folder;
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		await pictureStore(process.env).save('0276/small.webp', new TextEncoder().encode('picture'));
		await db.add(sampleRef('0276'));
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if (!('person' in made)) throw new Error(made.problem);
		personId = made.person.id;
		session = (await startSession(personId)).token;
	});
	afterAll(async () => {
		await db?.close();
		await rm(folder, { recursive: true, force: true });
	});

	const visit = async (path: string, { token = '', headers = {} as Record<string, string> } = {}) => {
		const url = new URL(path, 'http://localhost:5190');
		const [, page, id, size] = url.pathname.split('/');
		const event = {
			url,
			request: new Request(url, { headers }),
			locals: {},
			params: { id, size },
			cookies: { get: () => token || undefined },
			setHeaders: () => {},
		} as unknown as RequestEvent;
		const resolve = (inner: RequestEvent) => {
			if (page === 'picture') return GET(inner as Parameters<typeof GET>[0]);
			if (page === 'removed' && id) return GET_REMOVED(inner as unknown as Parameters<typeof GET_REMOVED>[0]);
			return new Response('page');
		};
		try {
			return await handle({ event, resolve } as unknown as Parameters<typeof handle>[0]);
		} catch (thrown) {
			return thrown as { status: number; location?: string };
		}
	};

	it.each(['/', '/?q=kopi', '/ref/0276', '/ref/0276/edit', '/removed', '/people', '/waiting', '/boards', '/boards/abc', '/anything'])('sends a stranger from %s to sign in', async (path) => {
		expect(await visit(path)).toMatchObject({ status: 303, location: path === '/' ? '/login' : `/login?next=${encodeURIComponent(path)}` });
	});

	it.each(['/picture/0276/small', '/picture/0276/large', '/picture/9999/small', '/counts', '/counts?kind=poster', '/boards/abc/save', '/boards/choose'])('gives a stranger nothing at %s', async (path) => {
		expect(await visit(path)).toMatchObject({ status: 401 });
		expect(await visit(path, { token: 'made-up' })).toMatchObject({ status: 401 });
	});

	it.each(['/login', '/login/portal', '/login/portal/back', '/setup', '/invite/abc', '/health', '/api/uploads/abc'])('leaves %s open', async (path) => {
		expect(await visit(path)).toMatchObject({ status: 200 });
	});

	it('refuses a large body everywhere but at the agents’ addresses', async () => {
		const headers = { 'content-length': String(600 * 1024) };
		for (const path of ['/login', '/setup', '/invite/abc']) expect(await visit(path, { headers })).toMatchObject({ status: 413 });
		expect(await visit('/login', { headers: { 'transfer-encoding': 'chunked' } })).toMatchObject({ status: 413 });
		expect(await visit('/login', { headers: { 'content-length': '100' } })).toMatchObject({ status: 200 });
		expect(await visit('/api/uploads/abc', { headers })).toMatchObject({ status: 200 });
	});

	it('shows a picture to the team and never lets others keep a copy', async () => {
		const response = (await visit('/picture/0276/small', { token: session })) as Response;
		expect(await response.text()).toBe('picture');
		expect(response.headers.get('cache-control')).toBe('private, no-cache');
		expect(response.headers.get('content-type')).toBe('image/webp');
		expect(response.headers.get('x-robots-tag')).toBe('noindex, nofollow');
	});

	it('answers "not changed" when the browser already has the picture', async () => {
		const first = (await visit('/picture/0276/small', { token: session })) as Response;
		const again = await visit('/picture/0276/small', { token: session, headers: { 'if-none-match': first.headers.get('etag')! } });
		expect(again).toMatchObject({ status: 304 });
	});

	it('shows the team the picture of a design that waits for a check', async () => {
		await pictureStore(process.env).save('0300/small.webp', new TextEncoder().encode('waiting picture'));
		await db.add(sampleRef('0300', { state: 'waiting' }));
		expect(await ((await visit('/picture/0300/small', { token: session })) as Response).text()).toBe('waiting picture');
		expect(await visit('/picture/0300/small')).toMatchObject({ status: 401 });
	});

	it('has no other size', async () => {
		expect(await visit('/picture/0276/original', { token: session })).toMatchObject({ status: 404 });
	});

	it('stops showing a removed picture at once, even one the browser has kept', async () => {
		const first = (await visit('/picture/0276/small', { token: session })) as Response;
		await setRemoved(['0276'], true, personId);
		expect(await visit('/picture/0276/small', { token: session, headers: { 'if-none-match': first.headers.get('etag')! } })).toMatchObject({ status: 404 });
	});

	it('shows a removed picture only to the team, and only in Removed', async () => {
		expect(await visit('/removed/0276')).toMatchObject({ status: 401 });
		expect(await ((await visit('/removed/0276', { token: session })) as Response).text()).toBe('picture');
		await setRemoved(['0276'], false, personId);
		expect(await visit('/removed/0276', { token: session })).toMatchObject({ status: 404 });
	});
});
