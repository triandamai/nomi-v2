import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import type { RequestEvent } from '@sveltejs/kit';
import sharp from 'sharp';
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import { PUT } from '../routes/api/uploads/[token]/+server';
import { setUp, type Person } from './accounts';
import { makeKey, recordKeyUse, turnOffKey, type Agent } from './agent-keys';
import { sql } from './db';
import { answerMcp } from './mcp';
import { platform } from './platform';
import { openRef, pictureTag, setRemoved } from './refs';
import { approveRef, countWaiting, waitingRefs } from './save-ref';
import { isNearly, openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;

const DESIGN = {
	title: 'Kopi Tuku menu board',
	source_url: 'https://example.com/kopi-tuku',
	maker: 'Studio Sejauh',
	kind: 'poster',
	styles: ['type', 'one-colour'],
	topics: 'coffee',
	subject: 'food',
	character: 'bold',
	take: 'Prices are the biggest type.',
};

suite('saving a design with an agent', () => {
	let db: TestDb;
	let folder: string;
	let mario: Person;
	let adder: Agent;
	let reader: Agent;

	const keyOf = async (name: string, canAdd: boolean) => {
		const made = await makeKey(name, mario, canAdd);
		if ('problem' in made) throw new Error(made.problem);
		return (await recordKeyUse(made.key))!;
	};
	const picture = (background: string, width = 800) => sharp({ create: { width, height: 1000, channels: 3, background } }).png().toBuffer();
	const ask = async (method: string, params: Record<string, unknown>, agent = adder) =>
		(await answerMcp({ jsonrpc: '2.0', id: 1, method, params }, { ...agent, origin: 'https://refs.nomi.build' })) as { result: any };
	const call = async (name: string, args: Record<string, unknown>, agent = adder) => {
		const { result } = await ask('tools/call', { name, arguments: args }, agent);
		return { text: result.content[0].text as string, isError: Boolean(result.isError) };
	};
	const upload = async (token: string, body: BodyInit) => {
		const request = new Request(`https://refs.nomi.build/api/uploads/${token}`, { method: 'PUT', body, ...(body instanceof ReadableStream && { duplex: 'half' }) });
		const response = await PUT({ params: { token }, request } as unknown as RequestEvent & Parameters<typeof PUT>[0]);
		return { status: response.status, text: await response.text() };
	};
	const save = async (changes: Record<string, unknown> = {}) => {
		const { text } = await call('save_ref', { ...DESIGN, ...changes });
		return { text, id: text.match(/id (\S+)\)/)?.[1] ?? '', token: text.match(/\/api\/uploads\/([\w-]+)/)?.[1] ?? '' };
	};

	beforeAll(async () => {
		db = await openTestDb();
		folder = await mkdtemp(join(tmpdir(), 'refs-save-'));
		process.env.REFS_PICTURES_DIR = folder;
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		mario = made.person;
		adder = await keyOf('Claude Code', true);
		reader = await keyOf('Sora', false);
	});
	afterAll(async () => {
		await db?.close();
		await rm(folder, { recursive: true, force: true });
	});

	it('offers save_ref only to a key that may add', async () => {
		const names = async (agent: Agent) => (await ask('tools/list', {}, agent)).result.tools.map(({ name }: { name: string }) => name);
		expect(await names(adder)).toContain('save_ref');
		expect(await names(reader)).not.toContain('save_ref');
		expect((await ask('initialize', {}, adder)).result.instructions).toContain('save_ref');
		expect((await ask('initialize', {}, reader)).result.instructions).not.toContain('save_ref');
		expect(await call('save_ref', DESIGN, reader)).toEqual({ isError: true, text: 'This key can search but not add. Make a key that can add on the People page.' });
	});

	it('keeps a new design waiting, away from every search, until a person adds it', async () => {
		const { id, token, text } = await save();
		expect(text).toContain(`curl -T picture.png -H "Content-Type: application/octet-stream" https://refs.nomi.build/api/uploads/${token}`);
		expect(await countWaiting()).toBe(0);

		expect((await upload(token, await picture('#cc2200'))).status).toBe(200);
		expect((await waitingRefs()).map((ref) => ref.id)).toEqual([id]);
		expect(await openRef(id)).toMatchObject({ state: 'waiting', title: 'Kopi Tuku menu board', maker: 'Studio Sejauh', topics: ['coffee'], width: 800, savedBy: 'Claude Code', palette: [expect.toSatisfy((colour: string) => isNearly(colour, '#cc2200'))] });
		expect(await pictureTag(id)).not.toBeNull();
		expect((await call('search_refs', { topics: 'coffee' })).text).toContain('No design fits');
		expect((await call('open_ref', { id })).isError).toBe(true);

		await approveRef(id, mario.id);
		expect(await countWaiting()).toBe(0);
		expect((await call('search_refs', { topics: 'coffee' })).text).toContain('Kopi Tuku menu board');
	});

	it('keeps every text on one line, so other agents can read the list', async () => {
		const { id } = await save({ title: 'Two\nlines', take: 'One idea.\n\nAnd why.' });
		const [saved] = await sql()`SELECT title, take FROM refs WHERE id = ${id}`;
		expect({ ...saved }).toEqual({ title: 'Two lines', take: 'One idea. And why.' });
	});

	it('takes one picture per upload address, and lets the agent try again after a bad one', async () => {
		const { id, token } = await save({ title: 'Warung sign' });
		expect(await upload(token, 'not a picture')).toMatchObject({ status: 400, text: expect.stringContaining('PNG, JPEG, WebP or GIF') });
		expect((await upload(token, '<svg xmlns="http://www.w3.org/2000/svg" width="900" height="900"/>')).status).toBe(400);
		expect((await upload(token, await picture('#0044cc', 200))).text).toContain('at least 400 pixels wide');
		expect((await upload(token, await picture('#0044cc'))).status).toBe(200);
		expect((await upload(token, await picture('#00cc44'))).status).toBe(404);
		expect((await upload('made-up', await picture('#00cc44'))).status).toBe(404);
		expect((await openRef(id))?.palette).toEqual([expect.toSatisfy((colour: string) => isNearly(colour, '#0044cc'))]);
	});

	it('keeps one picture when two arrive at the same address together', async () => {
		const { id, token } = await save({ title: 'Two at once' });
		const [red, same] = [await picture('#aa1111'), await picture('#aa1111')];
		const answers = await Promise.all([upload(token, red), upload(token, same), upload(token, await picture('#11aa11'))]);
		expect(answers.map(({ status }) => status).sort()).toEqual([200, 404, 404]);
		expect(await openRef(id)).toMatchObject({ state: 'waiting', width: 800 });
	});

	it('keeps one design when two agents send the same picture together', async () => {
		const [one, two] = [await save({ title: 'Twin one' }), await save({ title: 'Twin two' })];
		const twin = await picture('#334455');
		const answers = await Promise.all([upload(one.token, twin), upload(two.token, twin)]);
		expect(answers.map(({ status }) => status).sort()).toEqual([200, 409]);
	});

	it('takes no picture for a design that a person removed, or from a key that is off', async () => {
		const removed = await save({ title: 'Removed early' });
		await setRemoved([removed.id], true, mario.id);
		expect((await upload(removed.token, await picture('#223344'))).status).toBe(404);
		await setRemoved([removed.id], false, mario.id);
		expect((await upload(removed.token, await picture('#223344'))).status).toBe(404);

		const old = await keyOf('Old agent', true);
		const { text } = await call('save_ref', DESIGN, old);
		await turnOffKey(old.keyId, mario);
		expect((await upload(text.match(/uploads\/([\w-]+)/)![1], await picture('#223344'))).status).toBe(404);
	});

	it('never puts a waiting design in the library by bringing it back', async () => {
		const { id } = await save({ title: 'Not removed' });
		await setRemoved([id], false, mario.id);
		expect((await openRef(id))?.state).toBe('waiting');
	});

	it('takes a very long page, and explains a damaged or too large file', async () => {
		const long = await save({ title: 'Very long page' });
		expect((await upload(long.token, await sharp({ create: { width: 400, height: 20_000, channels: 3, background: '#556677' } }).png().toBuffer())).status).toBe(200);
		const { token } = await save({ title: 'Damaged' });
		const noise = await sharp({ create: { width: 800, height: 800, channels: 3, background: '#fff', noise: { type: 'gaussian', mean: 128, sigma: 40 } } }).png().toBuffer();
		expect(await upload(token, noise.subarray(0, noise.length / 2))).toEqual({ status: 400, text: 'The picture is damaged, or of a kind that cannot be read. Send it again as a PNG or JPEG.' });
		const huge = await sharp({ create: { width: 10_000, height: 6_000, channels: 3, background: '#fff' } }).png().toBuffer();
		expect(await upload(token, huge)).toMatchObject({ status: 400, text: expect.stringContaining('50 million pixels') });
	});

	it('stops reading an upload that is too large, before it is all in memory', async () => {
		const { token } = await save({ title: 'Too heavy' });
		let sent = 0;
		const endless = new ReadableStream({ pull: (stream) => { sent += 1; stream.enqueue(new Uint8Array(1024 * 1024)); if (sent === 200) stream.close(); } });
		expect((await upload(token, endless)).status).toBe(413);
		expect(sent).toBeLessThan(25);
	});

	it('says so when a page is longer than this server can make smaller', async () => {
		const { token } = await save({ title: 'Longer than allowed' });
		const usual = platform.longestSide;
		platform.longestSide = 900;
		expect(await upload(token, await picture('#654654'))).toEqual({ status: 400, text: 'A side of the picture can be at most 900 pixels. This one is 800 by 1000.' });
		platform.longestSide = usual;
	});

	it('reads nothing that is sent to an address nobody was given', async () => {
		let sent = 0;
		const endless = new ReadableStream({ pull: (stream) => { sent += 1; stream.enqueue(new Uint8Array(1024 * 1024)); if (sent === 200) stream.close(); } });
		expect((await upload('made-up', endless)).status).toBe(404);
		expect(sent).toBeLessThan(3);
	});

	it('takes the next picture while another one never finishes', async () => {
		const [stuck, next] = [await save({ title: 'Never finishes' }), await save({ title: 'Goes on' })];
		const shrink = vi.spyOn(platform, 'shrinkToWebp').mockReturnValueOnce(new Promise(() => {}));
		void upload(stuck.token, await picture('#123123'));
		await vi.waitFor(() => expect(shrink).toHaveBeenCalled());
		expect((await upload(next.token, await picture('#321321'))).status).toBe(200);
		shrink.mockRestore();
	});

	it('closes an upload address after an hour', async () => {
		const { id, token } = await save({ title: 'Too late' });
		await sql()`UPDATE refs SET upload_until = now() - interval '1 second' WHERE id = ${id}`;
		expect((await upload(token, await picture('#111111'))).status).toBe(404);
		await save({ title: 'Next one' });
		expect(await openRef(id)).toBeNull();
	});

	it('does not add the same picture twice, or one that a person removed', async () => {
		const first = await save({ title: 'Batik tag' });
		await upload(first.token, await picture('#7700aa'));
		const early = await save({ title: 'Batik tag, too early' });
		expect(await upload(early.token, await picture('#7700aa'))).toEqual({ status: 409, text: 'This picture is already waiting for a person to check it.' });
		await approveRef(first.id, mario.id);
		const again = await save({ title: 'Batik tag again' });
		expect(await upload(again.token, await picture('#7700aa'))).toEqual({ status: 409, text: `The library already has this picture (id ${first.id}).` });
		expect(await openRef(again.id)).toBeNull();

		await setRemoved([first.id], true, mario.id);
		const third = await save({ title: 'Batik tag, third time' });
		expect((await upload(third.token, await picture('#7700aa'))).text).toBe('A person removed this design from the library, so it stays out.');
	});

	it.each([
		[{ title: '' }, '"title"'],
		[{ title: 'x'.repeat(81) }, '80'],
		[{ take: undefined }, '"take"'],
		[{ take: 'x'.repeat(301) }, '300'],
		[{ kind: 'spaceship' }, 'spaceship'],
		[{ kind: ['poster', 'app'] }, 'one'],
		[{ styles: [] }, '"styles"'],
		[{ subject: undefined }, '"subject"'],
		[{ source_url: undefined }, '"source_url"'],
		[{ source_url: 'javascript:alert(1)' }, 'web address'],
		[{ picture_url: 'http://localhost/a.png' }, 'not a public web address'],
		[{ rating: 5 }, 'rating'],
	])('refuses %j and says what is wrong', async (changes, words) => {
		const before = await sql()`SELECT count(*) FROM refs`;
		const { text, isError } = await call('save_ref', { ...DESIGN, ...changes });
		expect([isError, text]).toEqual([true, expect.stringContaining(words)]);
		expect(await sql()`SELECT count(*) FROM refs`).toEqual(before);
	});
});
