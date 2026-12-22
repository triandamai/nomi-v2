import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import postgres from 'postgres';
import { PATCH } from '../../routes/api/sora-labs/lessons/[id]/+server';
import { GET as pull } from '../../routes/api/sora-labs/sync/pull/+server';
import { GET, POST } from '../../routes/api/sora-labs/lessons/+server';
import type { User } from '$lib/domain/types';
import { closeDb, ensureReady, sql } from './db';

const DB_URL = process.env.DESK_TEST_DATABASE_URL;
const run = DB_URL ? describe : describe.skip;

run('Sora lessons in Portal', () => {
	let mario: User;

	beforeAll(async () => {
		const admin = postgres(DB_URL!, { onnotice: () => {} });
		await admin`DROP SCHEMA public CASCADE`;
		await admin`CREATE SCHEMA public`;
		await admin.end();
		process.env.DATABASE_URL = DB_URL!;
		await closeDb();
		await ensureReady();
		const [u] = await sql()`
			INSERT INTO users (email, name, password_hash, role, must_reset)
			VALUES ('mario@nomi.build', 'Mario', 'scrypt$stub$stub', 'member', false) RETURNING id`;
		mario = { id: Number(u.id), email: 'mario@nomi.build', name: 'Mario', role: 'member', memberId: null, mustReset: false, isFounder: false, canEditWiki: false };
	});
	beforeEach(async () => void (await sql()`DELETE FROM sora_lessons`));
	afterAll(closeDb);

	const call = async (handler: unknown, options: { body?: unknown; id?: string; agent?: boolean; signedOut?: boolean } = {}) => {
		const event = {
			locals: { user: options.signedOut ? null : mario, ...(options.agent && { agentTokenId: 7, agentTokenName: 'Lab on Mac' }) },
			params: { id: options.id },
			url: new URL('http://portal.test/'),
			request: new Request('http://portal.test/', { method: 'POST', body: JSON.stringify(options.body ?? {}) }),
		};
		try {
			const response = await (handler as (event: unknown) => Promise<Response>)(event);
			return { status: response.status, body: await response.json() };
		} catch (thrown) {
			const { status, body } = thrown as { status: number; body: unknown };
			return { status, body };
		}
	};
	const propose = async (summary: string, options = {}) => call(POST, { body: { lessons: [{ summary, vertical: 'fnb' }] }, ...options });
	const listed = async () => (await call(GET)).body.lessons;

	it('a proposed lesson waits for a person, and says who proposed it', async () => {
		expect((await propose('Use tabular numerals.', { agent: true })).body).toMatchObject({ added: 1, known: 0, refused: [] });
		expect(await listed()).toMatchObject([{ summary: 'Use tabular numerals.', vertical: 'fnb', status: 'pending', proposed_by: 'Lab on Mac', decided_by: null }]);
	});

	it('the same lesson sent again stays one lesson, and keeps its decision', async () => {
		await propose('Use tabular numerals.');
		const [{ id }] = await listed();
		await call(PATCH, { id, body: { from: 'pending', status: 'declined' } });
		expect((await propose('  use TABULAR numerals. ')).body).toMatchObject({ added: 0, known: 1 });
		expect(await listed()).toMatchObject([{ status: 'declined' }]);
	});

	it('says which lessons it refused, and keeps the good ones', async () => {
		const { status, body } = await call(POST, { body: { lessons: [{ summary: 'See https://a.id' }, { summary: 'Leave room around the main button.' }] } });
		expect(status).toBe(200);
		expect(body).toMatchObject({ added: 1, refused: [{ summary: 'See https://a.id', problem: 'Leave out links.' }] });
	});

	it('a person decides, an agent can’t', async () => {
		await propose('Use tabular numerals.');
		const [{ id }] = await listed();
		expect((await call(PATCH, { id, agent: true, body: { from: 'pending', status: 'approved' } })).status).toBe(403);
		expect((await call(PATCH, { id, signedOut: true, body: { from: 'pending', status: 'approved' } })).status).toBe(401);
		expect((await listed())[0].status).toBe('pending');
		expect((await call(PATCH, { id, body: { from: 'pending', status: 'approved' } })).body.lesson).toMatchObject({ status: 'approved', decided_by: 'Mario' });
	});

	it('a teammate’s earlier decision isn’t overwritten by a stale screen', async () => {
		await propose('Use tabular numerals.');
		const [{ id }] = await listed();
		await call(PATCH, { id, body: { from: 'pending', status: 'declined' } });
		const late = await call(PATCH, { id, body: { from: 'pending', status: 'approved' } });
		expect(late).toMatchObject({ status: 409, body: { message: 'Mario already decided this one.' } });
		expect((await listed())[0].status).toBe('declined');
	});

	it('the wording can be improved while approving, under the same rules', async () => {
		await propose('Use tabular numerals.');
		const [{ id }] = await listed();
		expect((await call(PATCH, { id, body: { from: 'pending', status: 'approved', summary: 'See https://a.id' } })).status).toBe(422);
		const { body } = await call(PATCH, { id, body: { from: 'pending', status: 'approved', summary: 'Line up prices with tabular numerals.' } });
		expect(body.lesson).toMatchObject({ summary: 'Line up prices with tabular numerals.', status: 'approved' });
	});

	it('a reworded lesson doesn’t come back when the lab sends its old wording', async () => {
		await propose('Use tabular numerals.');
		const [{ id }] = await listed();
		await call(PATCH, { id, body: { from: 'pending', status: 'approved', summary: 'Line up prices with tabular numerals.' } });
		expect((await propose('Use tabular numerals.')).body).toMatchObject({ added: 0, known: 1 });
		expect(await listed()).toHaveLength(1);
	});

	it('says so when the new wording is a lesson the team already has', async () => {
		await propose('Use tabular numerals.');
		await propose('Leave room around the main button.');
		const { id } = (await listed()).find((lesson: { summary: string }) => lesson.summary.startsWith('Leave'));
		const same = await call(PATCH, { id, body: { from: 'pending', status: 'approved', summary: 'use tabular numerals.' } });
		expect(same).toMatchObject({ status: 409, body: { message: 'Another lesson already says this.' } });
	});

	it('refuses a decision it doesn’t know and a lesson that isn’t there', async () => {
		await propose('Use tabular numerals.');
		const [{ id }] = await listed();
		expect((await call(PATCH, { id, body: { from: 'pending', status: 'maybe' } })).status).toBe(422);
		expect((await call(PATCH, { id: '00000000-0000-0000-0000-000000000000', body: { from: 'pending', status: 'approved' } })).status).toBe(404);
		expect((await call(PATCH, { id: 'nonsense', body: { from: 'pending', status: 'approved' } })).status).toBe(404);
	});

	it('the lab pulls only approved lessons, and a retired one is gone from the list', async () => {
		await propose('Use tabular numerals.');
		await propose('Leave room around the main button.');
		const [first] = await listed();
		await call(PATCH, { id: first.id, body: { from: 'pending', status: 'approved' } });
		expect((await call(pull, { agent: true })).body.approved_lessons).toEqual([
			{ id: first.id, summary: first.summary, vertical: 'fnb', modality: 'design', lesson_kind: 'visual_qa_fix' },
		]);
		await call(PATCH, { id: first.id, body: { from: 'approved', status: 'declined' } });
		expect((await call(pull, { agent: true })).body.approved_lessons).toEqual([]);
	});
});
