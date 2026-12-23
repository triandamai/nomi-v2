import type { RequestEvent } from '@sveltejs/kit';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { handle } from './hooks.server';
import { GET } from './routes/picture/[id]/[size]/+server';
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
		const [, , id, size] = url.pathname.split('/');
		const event = {
			url,
			request: new Request(url, { headers }),
			locals: {},
			params: { id, size },
			cookies: { get: () => token || undefined },
			setHeaders: () => {},
		} as unknown as RequestEvent;
		const resolve = (inner: RequestEvent) => (path.startsWith('/picture/') ? GET(inner as Parameters<typeof GET>[0]) : new Response('page'));
		try {
			return await handle({ event, resolve } as unknown as Parameters<typeof handle>[0]);
		} catch (thrown) {
			return thrown as { status: number; location?: string };
		}
	};

	it.each(['/', '/?q=kopi', '/ref/0276', '/ref/0276/edit', '/removed', '/people', '/anything'])('sends a stranger from %s to sign in', async (path) => {
		expect(await visit(path)).toMatchObject({ status: 303, location: path === '/' ? '/login' : `/login?next=${encodeURIComponent(path)}` });
	});

	it.each(['/picture/0276/small', '/picture/0276/large', '/picture/9999/small', '/counts', '/counts?kind=poster'])('gives a stranger nothing at %s', async (path) => {
		expect(await visit(path)).toMatchObject({ status: 401 });
		expect(await visit(path, { token: 'made-up' })).toMatchObject({ status: 401 });
	});

	it.each(['/login', '/setup', '/invite/abc', '/health'])('leaves %s open', async (path) => {
		expect(await visit(path)).toMatchObject({ status: 200 });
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

	it('has no other size', async () => {
		expect(await visit('/picture/0276/original', { token: session })).toMatchObject({ status: 404 });
	});

	it('stops showing a removed picture at once, even one the browser has kept', async () => {
		const first = (await visit('/picture/0276/small', { token: session })) as Response;
		await setRemoved('0276', true, personId);
		expect(await visit('/picture/0276/small', { token: session, headers: { 'if-none-match': first.headers.get('etag')! } })).toMatchObject({ status: 404 });
	});
});
