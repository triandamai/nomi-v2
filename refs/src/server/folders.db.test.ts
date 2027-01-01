import { afterAll, beforeEach, describe, expect, it } from 'vitest';
import { FOLDERS } from '$refs/categories';
import { importFolders, styleFolders } from './folders';
import { notesForAgents } from './notes';
import { openRef, saveRef, type RefEdit } from './refs';
import { sql } from './db';
import { openTestDb, sampleRef, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('style folders', () => {
	let db: TestDb;

	beforeEach(async () => {
		await db?.close();
		db = await openTestDb();
		await sql()`INSERT INTO people (id, email, name, password_hash) VALUES (7, 'mario@nomi.build', 'Mario', 'x')`;
	});
	afterAll(() => db?.close());

	const folderOf = async (id: string) => (await openRef(id))?.folder;
	const editOf = async (id: string, changes: Partial<RefEdit>): Promise<RefEdit> => ({ ...(await openRef(id))!, ...changes });

	it('puts designs in their style and says which it does not know', async () => {
		await db.add(sampleRef('0001'), sampleRef('0002'));
		expect(await importFolders(sql(), [{ id: '0001', folder: 'retro' }, { id: 'gone', folder: 'bold' }])).toEqual({ written: 1, kept: 0, unknown: 1 });
		expect([await folderOf('0001'), await folderOf('0002')]).toEqual(['retro', '']);
	});

	it('refuses a style that does not exist', async () => {
		await expect(importFolders(sql(), [{ id: '0001', folder: 'modern' }])).rejects.toThrow('0001: "modern" is not a style');
	});

	it('never moves a design that a person moved', async () => {
		await db.add(sampleRef('0001', { folder: 'retro' }), sampleRef('0002', { folder: 'retro' }));
		expect(await saveRef('0001', await editOf('0001', { folder: 'natural' }), 7)).toBeNull();
		expect(await saveRef('0002', await editOf('0002', { title: 'Another title' }), 7)).toBeNull();
		expect(await importFolders(sql(), [{ id: '0001', folder: 'bold' }, { id: '0002', folder: 'bold' }])).toEqual({ written: 1, kept: 1, unknown: 0 });
		expect([await folderOf('0001'), await folderOf('0002')]).toEqual(['natural', 'bold']);
	});

	it('shows every style in order, with its number of designs and real screens as covers', async () => {
		await db.add(
			sampleRef('0001', { folder: 'bold' }),
			sampleRef('0002', { folder: 'bold', kind: 'website' }),
			sampleRef('0003', { folder: 'bold', kind: 'app', styles: ['demo'] }),
			sampleRef('0004', { folder: 'bold', kind: 'dashboard' }),
			sampleRef('0005', { folder: 'bold', state: 'hidden' }),
			sampleRef('0006', { folder: 'bold', width: null, height: null }),
			sampleRef('0007'),
		);
		const shown = await styleFolders();
		expect(shown.map(({ key }) => key)).toEqual(FOLDERS.map(({ key }) => key));
		const bold = shown.find(({ key }) => key === 'bold')!;
		expect(bold.total).toBe(4);
		expect(bold.covers.slice(0, 2).map(({ id }) => id).sort()).toEqual(['0002', '0004']);
		expect(bold.covers[2].id).toBe('0001');
		expect(shown.find(({ key }) => key === 'soft')).toMatchObject({ total: 0, covers: [] });
	});

	it('tells an agent the style of each design', async () => {
		await db.add(sampleRef('0001', { folder: 'elegant', readable: 'yes', uses: ['pay'], note: 'Layout: One card.' }));
		expect(await notesForAgents()).toMatchObject([{ id: '0001', folder: 'elegant' }]);
	});
});
