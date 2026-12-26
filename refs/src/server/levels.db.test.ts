import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { sql } from './db';
import { importLevels } from './levels';
import { importNotes, notesForAgents } from './notes';
import { openTestDb, sampleRef, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('levels', () => {
	let db: TestDb;

	beforeAll(async () => {
		db = await openTestDb();
		await db.add(sampleRef('0001'), sampleRef('0002'));
		await importNotes(sql(), ['0001', '0002'].map((id) => ({ id, readable: 'yes' as const, uses: ['pay'], note: 'Layout: One card.' })));
	});
	afterAll(() => db?.close());

	it('tells an agent how strong a design looks and why', async () => {
		expect(await importLevels(sql(), [{ id: '0001', level: 3, look: ' Black on cream, huge numbers. ' }, { id: 'gone', level: 1 }])).toEqual({ written: 1, unknown: 1 });
		expect(await notesForAgents()).toMatchObject([{ id: '0001', level: 3, look: 'Black on cream, huge numbers.' }, { id: '0002', level: 0, look: '' }]);
	});

	it.each([
		['a level that does not exist', { id: '0001', level: 4, look: 'Huge.' }, '0001'],
		['a strong design without a reason', { id: '0002', level: 3 }, '0002'],
	])('refuses %s', async (_, wrong, id) => {
		await expect(importLevels(sql(), [wrong])).rejects.toThrow(id);
	});
});
