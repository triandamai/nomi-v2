import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { RefEdit } from './refs';
import * as refs from './refs';
import { searchRefs } from './search';
import { sql } from './db';
import { openTestDb, sampleRef, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('a reference', () => {
	let db: TestDb;
	let personId: number;
	const edit: RefEdit = { title: 'Kopi Temurun', take: 'The farmer is the hero.', skip: '', kind: 'packaging', folder: 'natural', styles: ['drawn'], topics: ['coffee'], moves: [], uses: [], subject: 'food', character: 'crafted', readable: '', note: '' };

	beforeAll(async () => {
		db = await openTestDb();
		[{ id: personId }] = await sql()<{ id: number }[]>`INSERT INTO people (email, name, password_hash) VALUES ('mario@nomi.build', 'Mario', 'x') RETURNING id`;
		await db.add(
			sampleRef('0001', { kind: 'poster', subject: 'food', styles: ['drawn', 'type'] }),
			sampleRef('0002', { kind: 'poster', subject: 'food', styles: ['drawn'] }),
			sampleRef('0003', { kind: 'poster', subject: 'food', styles: ['dark'] }),
			sampleRef('0004', { kind: 'website', subject: 'food', styles: ['drawn'] }),
			sampleRef('0005', { kind: 'poster', subject: 'food', styles: ['drawn'], state: 'hidden' }),
		);
	});
	afterAll(() => db?.close());

	it('opens with everything we know, or not at all', async () => {
		expect(await refs.openRef('0001')).toMatchObject({ id: '0001', kind: 'poster', styles: ['drawn', 'type'], state: 'live' });
		expect(await refs.openRef('nope')).toBeNull();
	});

	it('starts with the closest: same type and subject, and a shared style', async () => {
		await db.add(sampleRef('0006', { kind: 'poster', subject: 'travel', styles: ['drawn'] }), sampleRef('0007', { kind: 'poster', subject: 'travel', styles: ['dark'] }));
		const ids = (await refs.similarRefs((await refs.openRef('0001'))!, 12)).map((ref) => ref.id);
		expect(ids[0]).toBe('0002');
		expect(ids.slice(1).sort()).toEqual(['0003', '0006']);
	});

	it('puts the ones that share a topic first', async () => {
		const website = { kind: 'website', subject: 'shop', styles: ['mood'] };
		await db.add(sampleRef('s0', { ...website, topics: ['batik-and-cloth', 'fashion'] }));
		await db.add(...Array.from({ length: 14 }, (_, i) => sampleRef(`plain${i}`, website)));
		await db.add(sampleRef('one', { ...website, topics: ['fashion'] }), sampleRef('both', { ...website, topics: ['fashion', 'batik-and-cloth'] }));
		const ids = (await refs.similarRefs((await refs.openRef('s0'))!, 12)).map((ref) => ref.id);
		expect(ids.slice(0, 2)).toEqual(['both', 'one']);
		expect(ids).toHaveLength(12);
	});

	it('goes on as far as asked, in the same order, and knows how many there are', async () => {
		await db.add(...Array.from({ length: 31 }, (_, i) => sampleRef(`far${i}`, { kind: 'app', subject: 'health', styles: ['mood'] })));
		const opened = (await refs.openRef('far0'))!;
		const [first, all] = await Promise.all([refs.similarRefs(opened, 12), refs.similarRefs(opened, 100)]);
		expect(all).toHaveLength(30);
		expect(all.slice(0, 12)).toEqual(first);
		expect(await refs.countSimilar(opened)).toBe(30);
	});

	it('saves new categories and moves the design to them', async () => {
		expect(await refs.saveRef('0003', edit, personId)).toBeNull();
		expect(await refs.openRef('0003')).toMatchObject({ ...edit, editedBy: 'Mario' });
		const { refs: found } = await searchRefs({ topics: ['coffee'], page: 1, mix: '', textCards: false });
		expect(found.map((ref) => ref.id)).toEqual(['0003']);
	});

	it('refuses wrong categories and changes nothing', async () => {
		expect(await refs.saveRef('0001', { ...edit, styles: [] }, personId)).toBe('A design needs at least one detail.');
		expect(await refs.saveRef('0001', { ...edit, kind: '' }, personId)).toBe('Choose a type.');
		expect(await refs.saveRef('0001', { ...edit, moves: ['x'] }, personId)).toContain('"x" is not a way to build');
		expect(await refs.saveRef('0001', { ...edit, title: ' ' }, personId)).toBe('Give it a title.');
		expect(await refs.openRef('0001')).toMatchObject({ title: 'Design 0001' });
	});

	it('takes a removed design out of search and pictures, and brings it back', async () => {
		await refs.setRemoved(['0002'], true, personId);
		expect(await refs.pictureTag('0002')).toBeNull();
		expect((await refs.removedRefs()).map((ref) => ref.id).sort()).toEqual(['0002', '0005']);
		await refs.setRemoved(['0002'], false, personId);
		expect(await refs.pictureTag('0002')).toBe('tag-0002');
		expect((await refs.removedRefs()).map((ref) => ref.id)).toEqual(['0005']);
	});
});
