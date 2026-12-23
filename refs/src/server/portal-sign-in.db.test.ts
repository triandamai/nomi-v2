import { createHash } from 'node:crypto';
import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { listPeople, setDisabled, setUp, signIn, type Person } from './accounts';
import { leaveForPortal, portalSettings, returnFromPortal, type Portal } from './portal-sign-in';
import { openTestDb, type TestDb } from './test-db';

const suite = process.env.REFS_TEST_DATABASE_URL ? describe : describe.skip;
const SITE = 'https://refs.nomi.build';
const settings = { REFS_PORTAL_URL: 'https://portal.nomi.build/', REFS_PORTAL_CLIENT_ID: 'refs', REFS_PORTAL_CLIENT_SECRET: 'shh' };

describe('leaving for Portal', () => {
	it.each(Object.keys(settings))('is off without %s', (name) => {
		expect(portalSettings({ ...settings, [name]: '' })).toBeNull();
	});

	it('asks for the name and address, and comes back to this site', () => {
		const { address, trip } = leaveForPortal(portalSettings(settings)!, SITE, '/boards');
		const { origin, pathname, searchParams } = new URL(address);
		expect(`${origin}${pathname}`).toBe('https://portal.nomi.build/oidc/authorize');
		expect(Object.fromEntries(searchParams)).toEqual({
			response_type: 'code',
			client_id: 'refs',
			redirect_uri: 'https://refs.nomi.build/login/portal/back',
			scope: 'openid email profile',
			state: trip.state,
			code_challenge: createHash('sha256').update(trip.verifier).digest('base64url'),
			code_challenge_method: 'S256',
		});
		expect(trip.next).toBe('/boards');
		expect(address).not.toContain('shh');
		expect(address).not.toContain(trip.verifier);
	});
});

suite('coming back from Portal', () => {
	let db: TestDb;
	let server: Server;
	let portal: Portal;
	let admin: Person;
	let who: Record<string, unknown>;
	let exchanged: URLSearchParams[];

	const comeBack = (change: Record<string, string> = {}) => {
		const { trip } = leaveForPortal(portal, SITE, '/');
		return returnFromPortal(portal, SITE, new URLSearchParams({ code: 'good', state: trip.state, ...change }), trip);
	};

	beforeAll(async () => {
		db = await openTestDb();
		process.env.REFS_SETUP_TOKEN = 'setup-token-for-tests';
		const made = await setUp({ email: 'mario@nomi.build', name: 'Mario', password: 'sepuluh-huruf-lebih', token: 'setup-token-for-tests' });
		if ('problem' in made) throw new Error(made.problem);
		admin = made.person;
		server = createServer(async (request, response) => {
			const answer = (status: number, body: object) => response.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(body));
			if (request.url === '/oidc/userinfo') return request.headers.authorization === 'Bearer pass' ? answer(200, who) : answer(401, {});
			let body = '';
			for await (const part of request) body += part;
			const form = new URLSearchParams(body);
			exchanged.push(form);
			return form.get('code') === 'good' ? answer(200, { access_token: 'pass' }) : answer(400, { error: 'invalid_grant' });
		});
		await new Promise<void>((ready) => server.listen(0, '127.0.0.1', ready));
		portal = { url: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, clientId: 'refs', clientSecret: 'shh' };
	});
	beforeEach(() => {
		exchanged = [];
		who = { email: 'Budi@nomi.build', email_verified: true, name: 'Budi Santoso' };
	});
	afterAll(async () => {
		server?.close();
		await db?.close();
	});

	it('proves which site is asking', async () => {
		await comeBack();
		expect(Object.fromEntries(exchanged[0])).toMatchObject({ grant_type: 'authorization_code', code: 'good', redirect_uri: `${SITE}/login/portal/back`, client_id: 'refs', client_secret: 'shh', code_verifier: expect.stringMatching(/.{43}/) });
	});

	it('makes an account the first time, and finds it again after that', async () => {
		who = { email: 'Siti@nomi.build', email_verified: true, name: 'Siti Rahma' };
		const first = await comeBack();
		expect(first).toMatchObject({ person: { email: 'siti@nomi.build', name: 'Siti Rahma', role: 'member' } });
		expect(await comeBack()).toEqual(first);
		expect((await listPeople()).filter(({ email }) => email === 'siti@nomi.build')).toHaveLength(1);
		expect(await signIn('siti@nomi.build', '')).toHaveProperty('problem');
	});

	it('signs an admin in to the account they already have', async () => {
		who = { email: 'mario@nomi.build', email_verified: true, name: 'Another name' };
		expect(await comeBack()).toEqual({ person: admin });
	});

	it('keeps out a person who was turned off here', async () => {
		who = { email: 'dewi@nomi.build', email_verified: true, name: 'Dewi' };
		const made = await comeBack();
		if (!('person' in made)) throw new Error(made.refused);
		await setDisabled(made.person.id, true, admin.id);
		expect(await comeBack()).toEqual({ refused: 'off' });
	});

	it.each([
		{ email: 'budi@gmail.com', email_verified: true, name: 'Budi' },
		{ email: 'budi@nomi.build', email_verified: false, name: 'Budi' },
		{ email: 'budi@nomi.build', name: 'Budi' },
		{ name: 'Budi' },
	])('refuses an address that is not the team’s: %j', async (stranger) => {
		who = stranger;
		expect(await comeBack()).toEqual({ refused: 'address' });
	});

	it.each<Record<string, string>>([{ state: 'other' }, { code: 'bad' }, { code: '' }, { error: 'access_denied' }])('refuses a broken return: %j', async (change) => {
		expect(await comeBack(change)).toEqual({ refused: 'failed' });
	});

	it('refuses a return that did not start here', async () => {
		expect(await returnFromPortal(portal, SITE, new URLSearchParams({ code: 'good', state: '' }), null)).toEqual({ refused: 'failed' });
		expect(exchanged).toEqual([]);
	});

	it('says that Portal does not answer', async () => {
		const { trip } = leaveForPortal(portal, SITE, '/');
		const away = { ...portal, url: 'http://127.0.0.1:9' };
		expect(await returnFromPortal(away, SITE, new URLSearchParams({ code: 'good', state: trip.state }), trip)).toEqual({ refused: 'failed' });
	});
});
