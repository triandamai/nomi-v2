import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { RequestEvent } from '@sveltejs/kit';
import sharp from 'sharp';
import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { sendLibrary, type Library } from '../../../../../scripts/send-library';
import { handle } from '../../../../hooks.server';
import { setUp, type Person } from '$server/accounts';
import { makeKey } from '$server/agent-keys';
import { sql } from '$server/db';
import type { BundleRef } from '$server/import-refs';
import { hashOf, pictureStore } from '$server/pictures';
import { isNearly, openTestDb, type TestDb } from '$server/test-db';
import { POST } from './+server';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;
const SITE = 'http://localhost:5190';

suite('filling the library through the site', () => {
	let db: TestDb;
	let folder: string;
	let fillKey: string;
	let addKey: string;
	let poster: BundleRef;
	let card: BundleRef;
	let original: Uint8Array;
	const oldFolder = process.env.REFS_PICTURES_DIR;

	const keyFor = async (person: Person, canAdd: boolean, canFill: boolean) => {
		const answer = await makeKey('Library', person, canAdd, canFill);
		if ('problem' in answer) throw new Error(answer.problem);
		return answer.key;
	};

	const site: typeof fetch = async (address, init) => {
		const request = new Request(address as string, init);
		const url = new URL(request.url);
		const event = { url, request, locals: {}, params: { part: url.pathname.split('/').at(-1) }, cookies: { get: () => undefined }, setHeaders: () => {} } as unknown as RequestEvent;
		return handle({ event, resolve: (inner: RequestEvent) => (POST as unknown as (event: RequestEvent) => Promise<Response>)(inner) } as unknown as Parameters<typeof handle>[0]);
	};
	const send = (library: Partial<Library>, key = fillKey, through = site) => sendLibrary({ site: SITE, key, fetch: through, waits: [0, 0] }, { designs: [], notes: [], levels: [], folders: [], ...library });
	const saved = async (id: string) => (await sql()`SELECT * FROM refs WHERE id = ${id}`)[0];

	beforeAll(async () => {
		db = await openTestDb();
		folder = await mkdtemp(join(tmpdir(), 'refs-fill-'));
		process.env.REFS_PICTURES_DIR = join(folder, 'store');
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		fillKey = await keyFor(made.person, false, true);
		addKey = await keyFor(made.person, true, false);
		original = await sharp({ create: { width: 2400, height: 3200, channels: 3, background: '#d64500' } }).png().toBuffer();
		const picture = join(folder, 'poster.png');
		await writeFile(picture, original);
		poster = { id: '0276', title: 'Temurun coffee', maker: '', sourceUrl: 'https://www.pinterest.com/pin/1/', foundIn: ['batik'], kind: 'packaging', styles: ['drawn'], topics: ['coffee'], moves: [], subject: 'food', character: 'crafted', take: 'The farmer is the hero.', skip: '', picture };
		card = { ...poster, id: 'r448', title: 'Dark tech magazine', kind: 'website', sourceUrl: null, topics: [], picture: null };
	});
	beforeEach(async () => {
		await sql()`DELETE FROM refs`;
	});
	afterAll(async () => {
		process.env.REFS_PICTURES_DIR = oldFolder;
		await db?.close();
		await rm(folder, { recursive: true, force: true });
	});

	it('saves designs with both pictures, their notes and their levels', async () => {
		const answer = await send({ designs: [poster, card], notes: [{ id: '0276', readable: 'yes', uses: ['book'], note: 'Layout: One card.' }], levels: [{ id: '0276', level: 3, look: 'One big field of orange.' }], folders: [{ id: '0276', folder: 'natural' }] });
		expect(answer).toEqual({ designs: { added: 2, updated: 0, kept: 0 }, notes: { written: 1, kept: 0, unknown: 0 }, levels: { written: 1, unknown: 0 }, folders: { written: 1, kept: 0, unknown: 0 } });
		expect(await saved('0276')).toMatchObject({ title: 'Temurun coffee', state: 'live', source_url: 'https://www.pinterest.com/pin/1/', found_in: ['batik'], picture_width: 1600, picture_height: 2133, picture_tag: hashOf(original), palette: [expect.toSatisfy((colour: string) => isNearly(colour, '#d64500'))], note: 'Layout: One card.', level: 3, look: 'One big field of orange.', folder: 'natural' });
		expect(await saved('r448')).toMatchObject({ picture_width: null, picture_tag: null, palette: [] });
		const widths = await Promise.all(['small', 'large'].map(async (size) => (await sharp(await new Response(await pictureStore(process.env).read(`0276/${size}.webp`)).arrayBuffer()).metadata()).width));
		expect(widths).toEqual([480, 1600]);
	});

	it('can be sent again, and never undoes what the team changed', async () => {
		await send({ designs: [poster, card] });
		await sql()`UPDATE refs SET state = 'hidden', edited_at = now() WHERE id = '0276'`;
		expect((await send({ designs: [poster, card] })).designs).toEqual({ added: 0, updated: 1, kept: 1 });
		expect((await saved('0276')).state).toBe('hidden');
	});

	it('tries again when the site is out for a moment, and gives up with a clear message', async () => {
		let calls = 0;
		const shaky: typeof fetch = async (...asked) => (++calls === 1 ? new Response('', { status: 503 }) : site(...asked));
		expect((await send({ designs: [card] }, fillKey, shaky)).designs.added).toBe(1);
		await expect(send({ designs: [card] }, fillKey, async () => new Response('', { status: 503 }))).rejects.toThrow('r448: the site answered 503');
	});

	it.each([
		['a key that may only add', () => addKey, 'cannot fill the library'],
		['a wrong key', () => 'refs_wrong', 'Send a working key'],
	])('refuses %s', async (_, key, problem) => {
		await expect(send({ designs: [card] }, key())).rejects.toThrow(problem);
		expect(await saved('r448')).toBeUndefined();
	});

	const post = (part: string, body: BodyInit) => site(`${SITE}/api/library/${part}`, { method: 'POST', body, headers: { authorization: `Bearer ${fillKey}` } });
	const form = (design: unknown, pictures: Record<string, Uint8Array> = {}) => {
		const data = new FormData();
		data.set('design', JSON.stringify(design));
		for (const [size, bytes] of Object.entries(pictures)) data.set(size, new Blob([bytes.slice()]));
		return data;
	};
	const { picture: _, ...plain } = { picture: null, id: 'x1', title: 'Kopi', maker: '', sourceUrl: null, foundIn: [], kind: 'poster', styles: ['type'], topics: [], moves: [], subject: 'food', character: 'calm', take: '', skip: '' };
	const look = { palette: ['#d64500'], tag: 'a'.repeat(24) };

	it.each([
		['an id that is a path', () => form({ ...plain, id: '../x' }), 'not a reference id'],
		['a title that is no text', () => form({ ...plain, title: 7 }), '"title"'],
		['an unknown detail', () => form({ ...plain, styles: ['shiny'] }), '"shiny" is not a detail'],
		['a link that is no web address', () => form({ ...plain, sourceUrl: 'javascript:alert(1)' }), 'not a web address'],
		['a picture that is not WebP', () => form({ ...plain, look }, { small: original, large: original }), 'WebP'],
		['a picture without its colours', () => form({ ...plain, look: { ...look, palette: ['red;'] } }, { small: original, large: original }), 'colours'],
		['a form without a design', () => new FormData(), 'design'],
	])('refuses %s', async (_, body, problem) => {
		const response = await post('designs', body());
		expect([response.status, (await response.json()).message]).toEqual([400, expect.stringContaining(problem)]);
		expect((await sql()`SELECT 1 FROM refs`).length).toBe(0);
	});

	it.each([
		['notes', '{"id":"0276"}', 400],
		['notes', '[{"id":"0276","readable":"maybe","uses":[],"note":"x"}]', 400],
		['levels', '[{"id":"0276","level":9,"look":""}]', 400],
		['levels', 'not json', 400],
		['folders', '[{"id":"0276","folder":"modern"}]', 400],
		['people', '[]', 404],
	])('refuses %s %s', async (part, body, status) => {
		expect((await post(part, body)).status).toBe(status);
	});
});
