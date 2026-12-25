import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { runWithOwnDb, sql } from './db';
import { openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('a database connection for one request', () => {
	let db: TestDb;
	beforeAll(async () => void (db = await openTestDb()));
	afterAll(() => db?.close());

	const url = () => process.env.REFS_TEST_DATABASE_URL!;

	it('is its own for each request, and is closed afterwards', async () => {
		const shared = sql();
		const closing: Promise<unknown>[] = [];
		const used = await Promise.all([1, 2].map(() => runWithOwnDb(url(), async () => { await sql()`SELECT 1`; return sql(); }, (promise) => void closing.push(promise))));
		expect(new Set([...used, shared]).size).toBe(3);
		expect(closing).toHaveLength(2);
		await Promise.all(closing);
		await expect(used[0]`SELECT 1`).rejects.toThrow();
		expect(sql()).toBe(shared);
	});

	it('is closed when the request fails', async () => {
		const closing: Promise<unknown>[] = [];
		await expect(runWithOwnDb(url(), () => Promise.reject(new Error('broken')), (promise) => void closing.push(promise))).rejects.toThrow('broken');
		expect(closing).toHaveLength(1);
		await Promise.all(closing);
	});

	it('keeps lists as lists', async () => {
		await runWithOwnDb(url(), async () => {
			const [row] = await sql()`SELECT ${['poster', 'logo']}::text[] AS kinds`;
			expect(row.kinds).toEqual(['poster', 'logo']);
		}, () => {});
	});
});
