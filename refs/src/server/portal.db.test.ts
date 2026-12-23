import type { Cookies } from '@sveltejs/kit';
import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { actions, load } from '../routes/login/+page.server';
import { invite, invitedEmail, listPeople, needsSetup, personForSession, setDisabled, setUp } from './accounts';
import { sql } from './db';
import { portalSettings } from './portal';
import { attempts } from './sign-in-guard';
import { openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;
const KEY = 'portal-key-for-tests';
const PASSWORD = 'sepuluh-huruf-lebih';

describe('the Portal settings', () => {
	it('need an address and a key', () => {
		expect(portalSettings({ REFS_PORTAL_URL: 'https://portal.nomi.build/', REFS_PORTAL_KEY: KEY })).toEqual({ address: 'https://portal.nomi.build/api/sign-in/check', key: KEY });
		expect(portalSettings({ REFS_PORTAL_URL: '', REFS_PORTAL_KEY: ' ' })).toBeNull();
	});

	it.each([{ REFS_PORTAL_URL: 'https://portal.nomi.build' }, { REFS_PORTAL_KEY: KEY }])('never fall back to local accounts when only one is set: %j', (half) => {
		expect(() => portalSettings(half)).toThrow('both');
	});

	it('never send a password without encryption, except on this computer', () => {
		expect(() => portalSettings({ REFS_PORTAL_URL: 'http://portal.nomi.build', REFS_PORTAL_KEY: KEY })).toThrow('https');
		expect(portalSettings({ REFS_PORTAL_URL: 'http://localhost:5180', REFS_PORTAL_KEY: KEY })).not.toBeNull();
	});
});

suite('signing in with a Portal email and password', () => {
	let db: TestDb;
	let server: Server;
	let asked: { authorization?: string; body: unknown }[];
	let answer: { status: number; body: unknown };
	const people = { budi: { email: 'budi@nomi.build', name: 'Budi Santoso', role: 'admin' }, sari: { email: 'sari@nomi.build', name: 'Sari Dewi', role: 'member' } };

	beforeAll(async () => {
		db = await openTestDb();
		server = createServer(async (request, response) => {
			let body = '';
			for await (const part of request) body += part;
			asked.push({ authorization: request.headers.authorization, body: JSON.parse(body) });
			if (answer.status === 302) response.writeHead(302, { location: '/elsewhere' }).end();
			else response.writeHead(answer.status, { 'content-type': 'application/json' }).end(JSON.stringify(answer.body));
		});
		await new Promise<void>((ready) => server.listen(0, '127.0.0.1', ready));
	});
	beforeEach(async () => {
		asked = [];
		answer = { status: 200, body: { person: people.budi } };
		process.env.REFS_PORTAL_URL = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
		process.env.REFS_PORTAL_KEY = KEY;
		attempts.succeeded('email:budi@nomi.build', 'email:sari@nomi.build', 'address:10.0.0.1');
		await sql()`DELETE FROM people`;
	});
	afterEach(() => {
		delete process.env.REFS_PORTAL_URL;
		delete process.env.REFS_PORTAL_KEY;
	});
	afterAll(async () => {
		server?.close();
		await db?.close();
	});

	const signIn = async (email = 'budi@nomi.build', password = PASSWORD) => {
		let session = '';
		const cookies = { set: (_: string, value: string) => void (session = value) } as unknown as Cookies;
		const request = new Request('http://localhost:5190/login', { method: 'POST', body: new URLSearchParams({ email, password }) });
		const event = { request, cookies, url: new URL('http://localhost:5190/login?next=/boards'), getClientAddress: () => '10.0.0.1' };
		try {
			const refused = (await actions.default(event as unknown as Parameters<typeof actions.default>[0])) as { data: { problem: string } };
			return { problem: refused.data.problem, session };
		} catch (thrown) {
			return { location: (thrown as { location?: string }).location, session };
		}
	};

	it('lets a person in the first time, with their name and role from Portal', async () => {
		const { location, session } = await signIn(' Budi@nomi.build ');
		expect(location).toBe('/boards');
		expect(await personForSession(session)).toMatchObject(people.budi);
		expect(asked).toEqual([{ authorization: `Bearer ${KEY}`, body: { email: 'budi@nomi.build', password: PASSWORD } }]);
	});

	it('never keeps the password', async () => {
		await signIn();
		const [{ password_hash }] = await sql()`SELECT password_hash FROM people`;
		delete process.env.REFS_PORTAL_URL;
		delete process.env.REFS_PORTAL_KEY;
		expect(password_hash).not.toContain(PASSWORD);
		expect((await signIn()).problem).toBe('That email and password don’t match.');
	});

	it('follows a role that changed in Portal, on the same account', async () => {
		await signIn();
		answer.body = { person: { ...people.budi, role: 'member' } };
		await signIn();
		expect(await listPeople()).toMatchObject([{ email: 'budi@nomi.build', role: 'member' }]);
	});

	it.each([
		[{ status: 401, body: { refused: 'mismatch' } }, 'That email and password don’t match.'],
		[{ status: 403, body: { refused: 'off' } }, 'This account is turned off. Ask an admin.'],
		[{ status: 403, body: { refused: 'first-password' } }, 'Open Portal first and choose your own password.'],
		[{ status: 429, body: { refused: 'too-many' } }, 'Too many tries. Wait 15 minutes and try again.'],
		[{ status: 401, body: { message: 'wrong key' } }, 'Portal didn’t answer. Try again in a minute.'],
		[{ status: 500, body: {} }, 'Portal didn’t answer. Try again in a minute.'],
		[{ status: 302, body: {} }, 'Portal didn’t answer. Try again in a minute.'],
		[{ status: 200, body: { person: { ...people.budi, role: 'owner' } } }, 'Portal didn’t answer. Try again in a minute.'],
		[{ status: 200, body: { person: people.sari } }, 'Portal didn’t answer. Try again in a minute.'],
	])('refuses when Portal answers %j', async (given, problem) => {
		answer = given;
		expect(await signIn()).toEqual({ problem, session: '' });
		expect(await listPeople()).toEqual([]);
	});

	it('does not count tries against a person while Portal is down', async () => {
		answer = { status: 500, body: {} };
		for (let i = 0; i < 6; i++) await signIn();
		answer = { status: 200, body: { person: people.budi } };
		expect((await signIn()).location).toBe('/boards');
	});

	it('stops asking Portal after five wrong passwords', async () => {
		answer = { status: 401, body: { refused: 'mismatch' } };
		for (let i = 0; i < 6; i++) await signIn();
		expect(asked).toHaveLength(5);
	});

	it('stops after five wrong passwords sent at the same moment', async () => {
		answer = { status: 401, body: { refused: 'mismatch' } };
		await Promise.all(Array.from({ length: 12 }, () => signIn()));
		expect(asked).toHaveLength(5);
	});

	it('keeps out a person who is turned off here', async () => {
		await signIn();
		answer.body = { person: people.sari };
		await signIn('sari@nomi.build');
		const [budi, sari] = await listPeople();
		await setDisabled(sari.id, true, budi.id);
		expect((await signIn('sari@nomi.build')).problem).toBe('This account is turned off. Ask an admin.');
	});

	it('needs no setup and no invites', async () => {
		expect(await needsSetup()).toBe(false);
		expect(await setUp({ ...people.budi, password: PASSWORD, token: 'x' })).toHaveProperty('problem');
		await signIn();
		const [{ id }] = await listPeople();
		expect(await invite('sari@nomi.build', id)).toEqual({ problem: 'Everyone on the team signs in with their Portal account.' });
		expect(await invitedEmail('any')).toBeNull();
	});

	it('says which password to use', async () => {
		const page = () => load({ locals: {}, url: new URL('http://localhost:5190/login') } as unknown as Parameters<typeof load>[0]);
		expect(await page()).toEqual({ usesPortal: true });
	});
});
