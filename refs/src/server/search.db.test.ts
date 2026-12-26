import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { GROUP_KEYS, GROUPS, type GroupKey } from '$refs/categories';
import { openTestDb, sampleRef, type TestDb } from './test-db';
import type * as Search from './search';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

suite('searchRefs', () => {
	let db: TestDb;
	let search: typeof Search;

	beforeAll(async () => {
		db = await openTestDb();
		search = await import('./search');
		await db.add(
			sampleRef('0001', { title: 'Kopi Kenangan poster', kind: 'poster', styles: ['stamp', 'one-colour'], topics: ['coffee'], subject: 'food', character: 'bold' }),
			sampleRef('0002', { title: 'Batik Solo poster', kind: 'poster', styles: ['stamp', 'gradient'], topics: ['batik-and-cloth'], subject: 'culture', character: 'crafted', moves: ['stamp-frame'] }),
			sampleRef('0003', { title: 'Wallet Rp 249.000', kind: 'app', styles: ['dark'], topics: ['wallet-and-bank-app'], subject: 'money', character: 'calm', take: '100% of the cards look real.' }),
			sampleRef('0004', { title: 'Removed poster', kind: 'poster', styles: ['stamp'], state: 'hidden' }),
			sampleRef('0005', { title: 'Mint and black recipe', kind: 'website', styles: ['dark'], width: null, height: null }),
			sampleRef('0006', { title: 'Waiting poster', kind: 'poster', styles: ['stamp'], state: 'waiting' }),
		);
	});
	afterAll(() => db?.close());

	const idsFor = async (input: Partial<Search.SearchInput>) => (await search.searchRefs({ page: 1, mix: 'a', textCards: false, ...input })).refs.map((ref) => ref.id).sort();

	it('returns every live design with a picture when nothing is asked for', async () => {
		expect(await idsFor({})).toEqual(['0001', '0002', '0003']);
	});

	it('takes either type but needs every style', async () => {
		expect(await idsFor({ kind: ['poster', 'app'] })).toEqual(['0001', '0002', '0003']);
		expect(await idsFor({ styles: ['stamp'] })).toEqual(['0001', '0002']);
		expect(await idsFor({ styles: ['stamp', 'gradient'] })).toEqual(['0002']);
	});

	it('needs every group that is asked for', async () => {
		expect(await idsFor({ kind: ['poster'], topics: ['coffee'], character: ['bold'], subject: ['food'] })).toEqual(['0001']);
		expect(await idsFor({ kind: ['app'], topics: ['coffee'] })).toEqual([]);
	});

	it('finds every word, whatever the case, and treats % and _ as plain signs', async () => {
		expect(await idsFor({ text: 'POSTER solo' })).toEqual(['0002']);
		expect(await idsFor({ text: '100%' })).toEqual(['0003']);
		expect(await idsFor({ text: '_' })).toEqual([]);
	});

	it('shows text cards only when asked', async () => {
		expect(await idsFor({ textCards: true })).toEqual(['0005']);
	});

	it('says how many would fit without each group when nothing fits', async () => {
		const result = await search.searchRefs({ kind: ['app'], topics: ['coffee'], page: 1, mix: 'a', textCards: false });
		expect(result.total).toBe(0);
		expect(result.wider).toEqual([
			{ without: 'kind', total: 1 },
			{ without: 'topics', total: 1 },
		]);
	});

	it('keeps one order while paging, shows each design once, and mixes a new search', async () => {
		await db.add(...Array.from({ length: 60 }, (_, i) => sampleRef(`m${i}`, { kind: 'photo', styles: ['mood'] })));
		const page = async (page: number, mix: string) => (await search.searchRefs({ kind: ['photo'], page, mix, textCards: false }, 25)).refs.map((ref) => ref.id);
		const all = [...(await page(1, 'a')), ...(await page(2, 'a')), ...(await page(3, 'a'))];
		expect(all).toHaveLength(60);
		expect(new Set(all).size).toBe(60);
		expect(await page(1, 'a')).toEqual(all.slice(0, 25));
		expect(await page(1, 'b')).not.toEqual(all.slice(0, 25));
		expect(await page(9, 'a')).toEqual([]);
		expect((await search.searchRefs({ kind: ['photo'], page: 9, mix: 'a', textCards: false }, 25)).total).toBe(60);
	});

	it('counts each category exactly as its own search would', async () => {
		const counts = await search.countCategories({ page: 1, mix: 'a', textCards: false });
		for (const group of GROUP_KEYS)
			for (const { key } of GROUPS[group].options) {
				const { total } = await search.searchRefs({ [group]: [key], page: 1, mix: 'a', textCards: false } as Search.SearchInput);
				expect([group, key, counts[group][key] ?? 0]).toEqual([group, key, total]);
			}
	});

	it('counts what one more click would give', async () => {
		const counts = await search.countCategories({ styles: ['stamp'], kind: ['poster'], page: 1, mix: 'a', textCards: false });
		expect(counts.styles).toEqual({ stamp: 2, 'one-colour': 1, gradient: 1 });
		expect(counts.kind).toEqual({ poster: 2 });
		const groups: GroupKey[] = ['topics', 'subject'];
		expect(groups.map((group) => counts[group])).toEqual([{ coffee: 1, 'batik-and-cloth': 1 }, { food: 1, culture: 1 }]);
	});

	it('tells how many designs a choice would show before it is applied', async () => {
		const { total, counts } = await search.countMatches({ styles: ['stamp'], page: 1, mix: '', textCards: false });
		expect(total).toBe(2);
		expect(counts.kind).toEqual({ poster: 2 });
	});
});
