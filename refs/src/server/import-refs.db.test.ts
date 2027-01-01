import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { sql } from './db';
import { importRefs, type BundleRef } from './import-refs';
import { hashOf, pictureStore, type PictureStore } from './pictures';
import { isNearly, openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('importRefs', () => {
	let db: TestDb;
	let folder: string;
	let store: PictureStore;
	let poster: BundleRef;
	let recipe: BundleRef;

	beforeAll(async () => {
		db = await openTestDb();
		folder = await mkdtemp(join(tmpdir(), 'refs-import-'));
		store = pictureStore({ REFS_PICTURES_DIR: join(folder, 'store') });
		const picture = join(folder, 'poster.png');
		await writeFile(picture, await sharp({ create: { width: 2400, height: 3200, channels: 3, background: '#d64500' } }).png().toBuffer());
		poster = { id: '0276', title: 'Temurun coffee', maker: '', sourceUrl: 'https://www.pinterest.com/pin/1/', foundIn: ['batik'], kind: 'packaging', styles: ['drawn'], topics: ['coffee'], moves: [], subject: 'food', character: 'crafted', take: 'The farmer is the hero.', skip: '', picture };
		recipe = { ...poster, id: 'r448', title: 'Dark tech magazine', kind: 'website', sourceUrl: null, topics: [], picture: null };
	});
	afterAll(async () => {
		await db?.close();
		await rm(folder, { recursive: true, force: true });
	});

	const load = (...refs: BundleRef[]) => importRefs(sql(), store, refs);
	const saved = async (id: string) => (await sql()`SELECT * FROM refs WHERE id = ${id}`)[0];

	it('adds designs with two picture sizes and their main colour', async () => {
		expect(await load(poster, recipe)).toEqual({ added: 2, updated: 0, kept: 0 });
		expect(await saved('0276')).toMatchObject({ picture_width: 1600, picture_height: 2133, palette: [expect.toSatisfy((colour: string) => isNearly(colour, '#d64500'))], topics: ['coffee'] });
		expect(await saved('r448')).toMatchObject({ picture_width: null, picture_height: null, picture_tag: null, palette: [] });
		const small = await store.read('0276/small.webp');
		const { width } = await sharp(await new Response(small).arrayBuffer()).metadata();
		expect(width).toBe(480);
	});

	it('knows a picture by its original file, however it was made smaller', async () => {
		expect((await saved('0276')).picture_tag).toBe(hashOf(await readFile(poster.picture!)));
	});

	it('keeps the same number of designs when it runs again, and takes new labels', async () => {
		expect(await load({ ...poster, title: 'Kopi Temurun' }, recipe)).toEqual({ added: 0, updated: 2, kept: 0 });
		const [{ total }] = await sql()`SELECT count(*)::int AS total FROM refs`;
		expect(total).toBe(2);
		expect((await saved('0276')).title).toBe('Kopi Temurun');
	});

	it('never undoes what the team changed', async () => {
		await sql()`UPDATE refs SET title = 'Team title', state = 'hidden', edited_at = now() WHERE id = '0276'`;
		expect(await load(poster, recipe)).toEqual({ added: 0, updated: 1, kept: 1 });
		expect(await saved('0276')).toMatchObject({ title: 'Team title', state: 'hidden' });
	});

	it.each([
		['an unknown category', { styles: ['shiny'] }, '"shiny" is not a detail'],
		['no detail', { styles: [] }, 'needs at least one detail'],
		['a link that is not a web address', { sourceUrl: 'javascript:alert(1)' }, 'not a web address'],
		['a repeated id', { id: 'r448' }, 'more than once'],
	])('stops before changing anything on %s', async (_, change, problem) => {
		await expect(load(recipe, { ...poster, id: 'new1', ...change })).rejects.toThrow(problem);
		expect(await saved('new1')).toBeUndefined();
	});
});
