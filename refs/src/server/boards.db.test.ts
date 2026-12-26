import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { isDesign, refsOn, slotsIn } from '$refs/moodboard';
import { setUp, type Person } from './accounts';
import { makeKey, recordKeyUse, type Agent } from './agent-keys';
import { addToBoard, deleteBoard, listBoards, makeBoard, openBoard, saveBoard } from './boards';
import { answerMcp } from './mcp';
import { pictureStore } from './pictures';
import { setRemoved } from './refs';
import { openTestDb, sampleRef, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;
const ids = (count: number, from = 0) => Array.from({ length: count }, (_, i) => `d${i + from}`);

suite('moodboards', () => {
	let db: TestDb;
	let folder: string;
	let mario: Person;
	let sora: Agent;

	const idOf = (made: { id: string } | { problem: string }) => {
		if ('problem' in made) throw new Error(made.problem);
		return made.id;
	};
	const call = async (name: string, args: Record<string, unknown>) => {
		const { result } = (await answerMcp({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name, arguments: args } }, { ...sora, origin: 'https://refs.nomi.build' })) as { result: any };
		return { isError: Boolean(result.isError), text: result.content[0].text as string, picture: result.content[1]?.data as string | undefined };
	};

	beforeAll(async () => {
		db = await openTestDb();
		folder = await mkdtemp(join(tmpdir(), 'refs-boards-'));
		process.env.REFS_PICTURES_DIR = folder;
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		mario = made.person;
		const key = await makeKey('Sora', mario, false);
		if ('problem' in key) throw new Error(key.problem);
		sora = (await recordKeyUse(key.key))!;
		await db.add(...ids(30).map((id) => sampleRef(id)), sampleRef('note', { width: null, height: null }), sampleRef('gone', { state: 'hidden' }), sampleRef('new', { state: 'waiting' }));
		const red = new Uint8Array(await sharp({ create: { width: 736, height: 981, channels: 3, background: '#cc2200' } }).webp().toBuffer());
		for (const id of ids(30)) for (const size of ['small', 'large'] as const) await pictureStore(process.env).save(`${id}/${size}.webp`, red);
	});
	afterAll(async () => {
		await db?.close();
		await rm(folder, { recursive: true, force: true });
	});

	it('makes a board in the smallest template, with everything needed to show it', async () => {
		const id = idOf(await makeBoard({ title: ' Kopi Gayo, soft fog ', refs: ids(5) }, { personId: mario.id }));
		const board = (await openBoard(id))!;
		expect(board).toMatchObject({ title: 'Kopi Gayo, soft fog', template: 'six', version: 1, madeBy: 'Mario' });
		expect(board.tiles).toHaveLength(6);
		expect(refsOn(board.tiles).sort()).toEqual(ids(5));
		expect(board.designs.d0).toEqual({ title: 'Design d0', width: 736, height: 981, palette: [] });
		expect((await listBoards()).map((row) => row.id)).toEqual([id]);
	});

	it.each([
		[{ title: '', refs: ['d0'] }, 'title'],
		[{ title: 'x'.repeat(81), refs: ['d0'] }, '80'],
		[{ title: 'Too many', refs: ids(24) }, '23'],
		[{ title: 'Unknown', refs: ['d0', 'nope'] }, 'nope'],
		[{ title: 'Removed', refs: ['gone'] }, 'gone'],
		[{ title: 'Waiting', refs: ['new'] }, 'new'],
		[{ title: 'A note', refs: ['note'] }, 'note'],
		[{ title: 'Too small', refs: ids(7), template: 'six' as const }, '6'],
		[{ title: 'A word from the language', refs: ['constructor'] }, 'constructor'],
	])('refuses %j', async (asked, words) => {
		expect(await makeBoard(asked, { personId: mario.id })).toEqual({ problem: expect.stringContaining(words) });
	});

	it('saves a rearranged board once, and not over a newer one', async () => {
		const id = idOf(await makeBoard({ title: 'Arrange', refs: ids(6) }, { personId: mario.id }));
		const { tiles } = (await openBoard(id))!;
		const next = { title: 'Arranged', template: 'six', tiles: [{ colour: '#0c7544' }, ...tiles.slice(1)] };
		expect(await saveBoard(id, { ...next, version: 1 })).toEqual({ version: 2 });
		expect(await openBoard(id)).toMatchObject({ title: 'Arranged', version: 2, tiles: next.tiles });
		expect(await saveBoard(id, { ...next, version: 1 })).toMatchObject({ isStale: true });
	});

	it.each([
		{ tiles: [] },
		{ tiles: Array(6).fill({ ref: 'd1', x: 0, y: 0 }) },
		{ tiles: [{ ref: 'nope', x: 0, y: 0 }, null, null, null, null, null] },
		{ tiles: [{ ref: 'd1', x: 2, y: 0 }, null, null, null, null, null] },
		{ tiles: [{ colour: 'red;}' }, null, null, null, null, null] },
		{ template: 'spiral' },
		{ title: 7 },
		{ version: '1' },
	])('refuses a broken board: %j', async (broken) => {
		const id = idOf(await makeBoard({ title: 'Broken', refs: ids(2) }, { personId: mario.id }));
		const { title, template, tiles, version } = (await openBoard(id))!;
		expect(await saveBoard(id, { title, template, tiles, version, ...broken })).toEqual({ problem: expect.any(String) });
		expect((await openBoard(id))!.version).toBe(1);
	});

	it('adds designs from the library, also when several people add at once', async () => {
		const id = idOf(await makeBoard({ title: 'Adding', refs: ['d1'] }, { personId: mario.id }));
		await Promise.all([addToBoard(id, ['d1', 'd2']), addToBoard(id, ['d3']), addToBoard(id, ['d4', 'd5', 'd6', 'd7'])]);
		const board = (await openBoard(id))!;
		expect([board.template, refsOn(board.tiles).sort()]).toEqual(['twelve', ids(7, 1)]);
		expect(await addToBoard(id, ['d8', 'gone'])).toEqual({ problem: expect.stringContaining('gone') });
		expect(await addToBoard(id, ids(22, 8))).toEqual({ problem: 'A moodboard holds 23 designs at most.' });
		expect(refsOn((await openBoard(id))!.tiles)).toHaveLength(7);
		expect(await addToBoard('nope', ['d1'])).toEqual({ problem: 'This moodboard was deleted.' });
	});

	it('drops a design that a person removes from the library', async () => {
		const id = idOf(await makeBoard({ title: 'Removal', refs: ['d28', 'd29'] }, { personId: mario.id }));
		await setRemoved(['d28'], true, mario.id);
		const board = (await openBoard(id))!;
		expect(refsOn(board.tiles)).toEqual(['d29']);
		expect(Object.keys(board.designs)).toEqual(['d29']);
	});

	it('still saves a board after one of its designs is removed from the library', async () => {
		const id = idOf(await makeBoard({ title: 'Open while removed', refs: ['d26', 'd27'] }, { personId: mario.id }));
		const { title, template, tiles, version } = (await openBoard(id))!;
		await setRemoved(['d26'], true, mario.id);
		expect(await saveBoard(id, { title, template, tiles, version })).toEqual({ version: 2 });
		expect(refsOn((await openBoard(id))!.tiles)).toEqual(['d27']);
	});

	it('says so when a saved board was deleted', async () => {
		const id = idOf(await makeBoard({ title: 'Gone', refs: ['d1'] }, { personId: mario.id }));
		const { title, template, tiles, version } = (await openBoard(id))!;
		await deleteBoard(id);
		expect(await saveBoard(id, { title, template, tiles, version })).toEqual({ problem: 'This moodboard was deleted.' });
	});

	it.each([null, 7, 'text', []])('refuses a save that is no board: %j', async (body) => {
		expect(await saveBoard('any', body)).toEqual({ problem: 'This moodboard cannot be read.' });
	});

	it('deletes a board', async () => {
		const id = idOf(await makeBoard({ title: 'Delete me', refs: [] }, { personId: mario.id }));
		await deleteBoard(id);
		expect(await openBoard(id)).toBeNull();
	});

	it('lets an agent make the same board as a person, and shows it as one picture', async () => {
		const { text, picture } = await call('make_moodboard', { title: 'Direction one, soft fog', refs: ids(12) });
		const id = text.match(/\/boards\/([\w-]+)/)![1];
		const byAgent = (await openBoard(id))!;
		const byPerson = (await openBoard(idOf(await makeBoard({ title: 'Direction one, soft fog', refs: ids(12) }, { personId: mario.id }))))!;
		expect({ ...byAgent, id: '', madeBy: '' }).toEqual({ ...byPerson, id: '', madeBy: '' });
		expect(byAgent.madeBy).toBe('Sora');
		const drawn = sharp(Buffer.from(picture!, 'base64'));
		expect(await drawn.metadata()).toMatchObject({ format: 'jpeg', width: 1440, height: 810 });
		const { x, y } = slotsIn('twelve')[0];
		const [r, g, b] = await drawn.extract({ left: x + 60, top: Math.round(y * 0.75) + 60, width: 1, height: 1 }).raw().toBuffer();
		expect(r > 180 && g < 60 && b < 30).toBe(true);
	});

	it('lets an agent change and open a board', async () => {
		const made = await call('make_moodboard', { title: 'Change me', refs: ids(6) });
		const id = made.text.match(/\/boards\/([\w-]+)/)![1];
		const before = (await openBoard(id))!.tiles;
		await call('change_moodboard', { id, title: 'Changed', swap: [1, 2] });
		const swapped = (await openBoard(id))!;
		expect([swapped.title, swapped.tiles[0], swapped.tiles[1]]).toEqual(['Changed', before[1], before[0]]);
		await call('change_moodboard', { id, add: ['d8', 'd9'], remove: ['d0'] });
		const changed = (await openBoard(id))!;
		expect([changed.template, refsOn(changed.tiles).sort()]).toEqual(['twelve', ['d1', 'd2', 'd3', 'd4', 'd5', 'd8', 'd9']]);
		const opened = await call('open_moodboard', { id });
		expect(opened.text).toContain('Changed');
		for (const tile of changed.tiles.filter(isDesign)) expect(opened.text).toContain(`(id ${tile.ref})`);
		expect(opened.picture).toBeTruthy();
	});

	it('keeps the order a person gave when an agent repeats the template', async () => {
		const id = idOf(await makeBoard({ title: 'By hand', refs: ids(6) }, { personId: mario.id }));
		const { title, template, tiles, version } = (await openBoard(id))!;
		const byHand = [...tiles].reverse();
		await saveBoard(id, { title, template, tiles: byHand, version });
		await call('change_moodboard', { id, title: 'Same layout', template: 'six' });
		expect((await openBoard(id))!.tiles).toEqual(byHand);
	});

	it('does not swap by number when the change moves every design', async () => {
		const id = idOf(await makeBoard({ title: 'Grows', refs: ids(6) }, { personId: mario.id }));
		const { tiles } = (await openBoard(id))!;
		expect(await call('change_moodboard', { id, add: ['d8'], swap: [1, 2] })).toMatchObject({ isError: true, text: expect.stringContaining('swap') });
		expect((await openBoard(id))!.tiles).toEqual(tiles);
	});

	it.each([
		['make_moodboard', { title: 'A hidden character', refs: ['d1\0'] }, '"refs"'],
		['make_moodboard', { title: 'No designs' }, '"refs"'],
		['make_moodboard', { title: 'Bad template', refs: ['d1'], template: 'spiral' }, 'six, twelve, rising, corner'],
		['open_moodboard', { id: 'nope' }, 'nope'],
		['change_moodboard', { id: 'nope', title: 'x' }, 'nope'],
	])('explains a wrong %s %j', async (name, args, words) => {
		expect(await call(name, args)).toMatchObject({ isError: true, text: expect.stringContaining(words) });
	});
});
