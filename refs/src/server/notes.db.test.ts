import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { sql } from './db';
import { importRefs, type BundleRef } from './import-refs';
import { importNotes, notesForAgents, type SavedNote } from './notes';
import { pictureStore } from './pictures';
import * as refs from './refs';
import { openTestDb, sampleRef, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('notes', () => {
	let db: TestDb;
	let personId: number;
	const till: SavedNote = { id: '0001', readable: 'yes', uses: ['take-orders'], note: 'Layout: The order is on the left.' };

	beforeAll(async () => {
		db = await openTestDb();
		await db.add(
			sampleRef('0001', { title: 'Cake till', kind: 'app', subject: 'food', skip: 'Many equal boxes.' }),
			sampleRef('0002', { kind: 'app' }),
			sampleRef('0003', { kind: 'app', state: 'hidden' }),
			sampleRef('0004', { kind: 'app' }),
		);
		[{ id: personId }] = await sql()`INSERT INTO people (email, name, password_hash) VALUES ('mario@nomi.build', 'Mario', 'x') RETURNING id`;
	});
	afterAll(() => db?.close());

	const editOf = async (id: string) => {
		const { title, take, skip, kind, folder, styles, topics, moves, uses, subject, character, readable, note } = (await refs.openRef(id))!;
		return { title, take, skip, kind, folder, styles, topics, moves, uses, subject, character, readable, note };
	};

	it('gives designs their note, also one whose title a person changed', async () => {
		await refs.saveRef('0001', { ...(await editOf('0001')), title: 'Cake till on two screens' }, personId);
		expect(await importNotes(sql(), [till, { ...till, id: '0003' }, { ...till, id: 'gone' }])).toEqual({ written: 2, kept: 0, unknown: 1 });
		expect(await refs.openRef('0001')).toMatchObject({ title: 'Cake till on two screens', note: till.note, uses: ['take-orders'], readable: 'yes' });
	});

	it('takes a newer note while nobody corrected it', async () => {
		expect(await importNotes(sql(), [{ ...till, note: 'Layout: The order is on the left, 40% wide.' }])).toEqual({ written: 1, kept: 0, unknown: 0 });
	});

	it('never undoes a note that a person corrected', async () => {
		await refs.saveRef('0001', { ...(await editOf('0001')), note: 'Layout: Corrected by Mario.' }, personId);
		expect(await importNotes(sql(), [till])).toEqual({ written: 0, kept: 1, unknown: 0 });
		expect((await refs.openRef('0001'))!.note).toBe('Layout: Corrected by Mario.');
	});

	it('keeps a note when the designs are imported again', async () => {
		await importNotes(sql(), [{ ...till, id: '0002' }]);
		const { uses, note, readable, ...design } = await editOf('0002');
		const again: BundleRef = { ...design, id: '0002', maker: '', sourceUrl: null, foundIn: [], picture: null };
		await importRefs(sql(), pictureStore({ REFS_PICTURES_DIR: '/nowhere' }), [again]);
		expect(await refs.openRef('0002')).toMatchObject({ note: till.note, uses: ['take-orders'], readable: 'yes' });
	});

	it.each([
		['an unknown use', { uses: ['cashier'] }, '"cashier"'],
		['a wrong word for readable', { readable: 'maybe' }, '"maybe"'],
		['a readable design without a note', { note: ' ' }, 'has no note'],
	])('changes nothing on %s', async (_, wrong, problem) => {
		await expect(importNotes(sql(), [{ ...till, id: '0004' }, { ...till, id: '0004', ...wrong } as SavedNote])).rejects.toThrow(problem);
		expect((await refs.openRef('0004'))!.note).toBe('');
	});

	it('refuses a wrong note from the edit form', async () => {
		expect(await refs.saveRef('0001', { ...(await editOf('0001')), readable: 'maybe' }, personId)).toContain('"maybe"');
		expect(await refs.saveRef('0001', { ...(await editOf('0001')), note: 'a'.repeat(refs.LONGEST.note + 1) }, personId)).toContain('note under');
	});

	it('gives agents every findable design that has a note, and leaves out what cannot be read', async () => {
		await importNotes(sql(), [{ ...till, id: '0004', readable: 'no', uses: [], note: '' }]);
		const designs = await notesForAgents();
		expect(designs.map(({ id }) => id)).toEqual(['0001', '0002']);
		expect(designs[0]).toEqual({
			id: '0001',
			title: 'Cake till on two screens',
			kind: 'app',
			folder: '',
			subject: 'food',
			character: 'calm',
			styles: ['type'],
			topics: [],
			uses: ['take-orders'],
			readable: 'yes',
			note: 'Layout: Corrected by Mario.',
			skip: 'Many equal boxes.',
			palette: [],
			level: 0,
			look: '',
		});
	});
});
