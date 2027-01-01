import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { answerMcp } from './mcp';
import { pictureStore } from './pictures';
import { openTestDb, sampleRef, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

const READER = { keyId: 1, canAdd: false, origin: 'http://localhost:5190' };

type Content = { type: 'text'; text: string } | { type: 'image'; data: string; mimeType: string };

suite('the MCP', () => {
	let db: TestDb;
	let folder: string;

	beforeAll(async () => {
		db = await openTestDb();
		folder = await mkdtemp(join(tmpdir(), 'refs-mcp-'));
		process.env.REFS_PICTURES_DIR = folder;
		const long = 'Panjang sekali. '.repeat(18);
		await db.add(
			sampleRef('0001', { title: 'Kopi Kenangan poster', folder: 'nusantara', styles: ['stamp', 'one-colour'], topics: ['coffee'], subject: 'food', character: 'bold', take: 'One red field.', skip: 'The small logo.' }),
			sampleRef('0002', { title: 'Wallet Rp 249.000', kind: 'app', styles: ['dark'], topics: ['wallet-and-bank-app'], subject: 'money', uses: ['pay'], readable: 'yes', note: 'Layout: One card fills the top third.\nWorth learning: The balance is the largest number.' }),
			sampleRef('0003', { title: 'Removed poster', topics: ['coffee'], state: 'hidden' }),
			sampleRef('0004', { title: 'Mint and black recipe', kind: 'website', styles: ['dark'], width: null, height: null }),
			...Array.from({ length: 30 }, (_, i) => sampleRef(`p${i}`, { title: `Packaging ${i}`, kind: 'packaging', take: long, skip: long, topics: ['tea', 'restaurant-and-food-stall'], moves: ['stamp-frame'] })),
		);
		const webp = new Uint8Array(await sharp({ create: { width: 480, height: 640, channels: 3, background: '#cc2200' } }).webp().toBuffer());
		for (const id of ['0001', '0002', '0003', ...Array.from({ length: 30 }, (_, i) => `p${i}`)]) for (const size of ['small', 'large']) await pictureStore(process.env).save(`${id}/${size}.webp`, webp);
	});
	afterAll(async () => {
		await db?.close();
		await rm(folder, { recursive: true, force: true });
	});

	const ask = async (method: string, params: Record<string, unknown> = {}) => (await answerMcp({ jsonrpc: '2.0', id: 1, method, params }, READER)) as { result?: any; error?: { code: number; message: string } };
	const call = async (name: string, args: Record<string, unknown> = {}) => {
		const { result } = await ask('tools/call', { name, arguments: args });
		const content = result.content as Content[];
		return { isError: Boolean(result.isError), text: content.flatMap((part) => (part.type === 'text' ? [part.text] : [])).join('\n'), pictures: content.filter((part) => part.type === 'image') };
	};

	it('introduces itself, with the way to make a moodboard', async () => {
		const { result } = await ask('initialize', { protocolVersion: '2025-03-26' });
		expect(result).toMatchObject({ protocolVersion: '2025-03-26', capabilities: { tools: {} }, serverInfo: { name: 'sora-refs' } });
		expect(result.instructions).toContain('list_categories');
		expect(result.instructions).toContain('make_moodboard');
		expect((await ask('initialize', { protocolVersion: '1999-01-01' })).result.protocolVersion).toBe('2025-06-18');
		expect(await ask('ping')).toMatchObject({ result: {} });
	});

	it('finds designs of one style and names it', async () => {
		const { text } = await call('search_refs', { folder: 'Nusantara', pictures: false });
		expect(text).toContain('1 designs fit');
		expect(text).toContain('Style: Nusantara');
		expect((await call('search_refs', { text: 'wallet', pictures: false })).text).not.toContain('Style:');
		expect((await call('search_refs', { folder: 'modern' })).text).toContain('Choose from: minimalist, professional');
		expect((await call('list_categories')).text).toContain('- nusantara: Nusantara (1).');
	});

	it('offers tools that only read the library, and tools for moodboards', async () => {
		const { result } = await ask('tools/list');
		expect(result.tools.map(({ name, annotations }: any) => [name, annotations.readOnlyHint])).toEqual([['list_categories', true], ['search_refs', true], ['open_ref', true], ['make_moodboard', false], ['change_moodboard', false], ['open_moodboard', true]]);
	});

	it('stays silent on notifications and explains a call it does not know', async () => {
		expect(await answerMcp({ jsonrpc: '2.0', method: 'notifications/initialized' }, READER)).toBeNull();
		expect((await ask('tools/unknown')).error?.code).toBe(-32601);
		expect((await ask('tools/call', { name: 'delete_ref' })).error?.code).toBe(-32602);
		expect(await answerMcp({ id: 3, method: 'ping' }, READER)).toMatchObject({ id: 3, error: { code: -32600 } });
		expect(await answerMcp(null, READER)).toMatchObject({ id: null, error: { code: -32600 } });
	});

	it('lists every category with its key, rule and number of designs', async () => {
		const { text } = await call('list_categories');
		expect(text).toContain('poster: Poster (1). One upright sheet');
		expect(text).toContain('coffee: Coffee (1)');
		expect(text.length).toBeLessThan(20_000);
	});

	it('finds designs that fit, with their notes and one numbered picture', async () => {
		const { text, pictures } = await call('search_refs', { kind: 'poster', topics: ['coffee'] });
		expect(text).toContain('1. Kopi Kenangan poster (id 0001)');
		expect(text).toContain('Take: One red field.');
		expect(text).toContain('Skip: The small logo.');
		expect(text).not.toContain('Removed poster');
		expect(pictures).toMatchObject([{ mimeType: 'image/jpeg' }]);
	});

	it('takes a category by its name as well as its key', async () => {
		expect((await call('search_refs', { kind: 'App screen', styles: 'DARK' })).text).toContain('Wallet Rp 249.000');
	});

	it('still answers when a picture is broken', async () => {
		await pictureStore(process.env).save('0002/small.webp', new TextEncoder().encode('broken'));
		const { text, pictures, isError } = await call('search_refs', { kind: 'app' });
		expect([isError, pictures.length]).toEqual([false, 1]);
		expect(text).toContain('Wallet Rp 249.000');
	});

	it('leaves the picture out when asked', async () => {
		expect((await call('search_refs', { kind: 'app', pictures: false })).pictures).toEqual([]);
	});

	it('finds the notes without a picture', async () => {
		const { text, pictures } = await call('search_refs', { notes_only: true });
		expect(text).toContain('Mint and black recipe');
		expect(pictures).toEqual([]);
	});

	it('gives every design once over its pages, within the size limits', async () => {
		const first = await call('search_refs', { kind: 'packaging' });
		const mix = first.text.match(/mix: "(\w+)"/)?.[1];
		const second = await call('search_refs', { kind: 'packaging', page: 2, mix });
		const ids = [...`${first.text}\n${second.text}`.matchAll(/\(id (\w+)\)/g)].map((match) => match[1]);
		expect([ids.length, new Set(ids).size]).toEqual([30, 30]);
		expect(first.text.length).toBeLessThan(20_000);
		expect(second.text).toContain('That is the last page.');
	});

	it('says what to loosen when nothing fits', async () => {
		const { text, isError, pictures } = await call('search_refs', { kind: 'app', topics: 'coffee' });
		expect([isError, pictures]).toEqual([false, []]);
		expect(text).toContain('Without topics: 1');
		expect(text).toContain('Without kind: 1');
	});

	it.each([
		[{ kind: 'billboard' }, 'website, app, dashboard'],
		[{ colour: 'red' }, '"colour"'],
		[{ page: 0 }, 'page'],
		[{ page: 'two' }, 'page'],
		[{ page: 2 }, 'mix'],
		[{ text: 'ko\u0000pi' }, 'text'],
		[{ text: 'x'.repeat(101) }, '100'],
		[{ kind: 5 }, 'kind'],
		[{ text: ['kopi'] }, 'text'],
		[{ pictures: 'no' }, 'pictures'],
	])('refuses %j and says what is allowed', async (args, hint) => {
		const { isError, text } = await call('search_refs', args);
		expect(isError).toBe(true);
		expect(text).toContain(hint);
	});

	it('finds designs by what people do on the screen', async () => {
		const { text } = await call('search_refs', { uses: 'pay' });
		expect(text).toContain('1 designs fit');
		expect(text).toContain('What people do: Pay');
	});

	it('gives the full note of a design you open', async () => {
		const { text } = await call('open_ref', { id: '0002' });
		expect(text).toContain('Layout: One card fills the top third.\nWorth learning: The balance is the largest number.');
	});

	it('opens one design with a large picture', async () => {
		const { text, pictures } = await call('open_ref', { id: '0001' });
		expect(text).toContain('Kopi Kenangan poster');
		expect(text).toContain('Detail: Stamp or postcard, One colour leads');
		expect(pictures).toHaveLength(1);
	});

	it.each(['0003', '9999', '../0001', ''])('does not open %s', async (id) => {
		const { isError, text, pictures } = await call('open_ref', { id });
		expect([isError, pictures]).toEqual([true, []]);
		expect(text).toContain('no design');
	});
});
