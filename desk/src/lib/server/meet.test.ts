import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { CallError, createMeetRoom, meetConfigured } from './meet';

const env = { ...process.env };
const jsonRes = (status: number, body: unknown) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

describe('Meet client', () => {
	beforeEach(() => {
		process.env.MEET_URL = 'https://meet.nomi.test/';
		process.env.MEET_APP_CLIENT_ID = 'portal-app';
		process.env.MEET_APP_CLIENT_SECRET = 'portal-secret';
		delete process.env.MEET_API_URL;
	});
	afterEach(() => {
		process.env = { ...env };
		vi.unstubAllGlobals();
	});

	it('is off until all three settings are present', () => {
		expect(meetConfigured()).toBe(true);
		delete process.env.MEET_APP_CLIENT_SECRET;
		expect(meetConfigured()).toBe(false);
	});

	it('gets a token for the caller, then makes a trusted room', async () => {
		const calls: { url: string; init: RequestInit }[] = [];
		vi.stubGlobal('fetch', async (url: string, init: RequestInit) => {
			calls.push({ url, init });
			if (url.endsWith('/application/token/')) return jsonRes(200, { access_token: 'tok-1', token_type: 'Bearer', expires_in: 3600 });
			return jsonRes(201, { id: 'b4c1-uuid', slug: 'abc-defg-hij', access_level: 'trusted' });
		});
		const room = await createMeetRoom('budi.santoso@nomi.build');
		expect(room).toEqual({ id: 'b4c1-uuid', slug: 'abc-defg-hij', url: 'https://meet.nomi.test/abc-defg-hij' });
		expect(calls[0].url).toBe('https://meet.nomi.test/external-api/v1.0/application/token/');
		expect(JSON.parse(String(calls[0].init.body))).toEqual({ client_id: 'portal-app', client_secret: 'portal-secret', grant_type: 'client_credentials', scope: 'budi.santoso@nomi.build' });
		expect(calls[1].url).toBe('https://meet.nomi.test/external-api/v1.0/rooms/');
		expect((calls[1].init.headers as Record<string, string>).authorization).toBe('Bearer tok-1');
		expect(JSON.parse(String(calls[1].init.body))).toEqual({ access_level: 'trusted' });
	});

	it('talks to an internal API address when one is set, but links people to the public one', async () => {
		process.env.MEET_API_URL = 'http://meet-backend:8000';
		const urls: string[] = [];
		vi.stubGlobal('fetch', async (url: string) => {
			urls.push(url);
			return url.endsWith('/token/') ? jsonRes(200, { access_token: 't' }) : jsonRes(201, { id: 'r', slug: 'aaa-bbbb-ccc' });
		});
		const room = await createMeetRoom('a@nomi.build');
		expect(urls[0].startsWith('http://meet-backend:8000/external-api/')).toBe(true);
		expect(room.url).toBe('https://meet.nomi.test/aaa-bbbb-ccc');
	});

	it('says plainly what went wrong', async () => {
		vi.stubGlobal('fetch', async () => {
			throw new TypeError('fetch failed');
		});
		await expect(createMeetRoom('a@nomi.build')).rejects.toThrow("Calls aren't available right now. Meet didn't respond.");
		vi.stubGlobal('fetch', async () => jsonRes(401, { detail: 'Invalid credentials' }));
		await expect(createMeetRoom('a@nomi.build')).rejects.toThrow(/refused the Portal's credentials/);
		vi.stubGlobal('fetch', async () => jsonRes(404, { error: 'invalid_scope' }));
		await expect(createMeetRoom('a@nomi.build')).rejects.toThrow(/can't add new people/);
		vi.stubGlobal('fetch', async (url: string) => (url.endsWith('/token/') ? jsonRes(200, { access_token: 't' }) : jsonRes(500, {})));
		await expect(createMeetRoom('a@nomi.build')).rejects.toBeInstanceOf(CallError);
	});

	it('refuses when not set up', async () => {
		delete process.env.MEET_URL;
		await expect(createMeetRoom('a@nomi.build')).rejects.toThrow(/not set up/);
	});
});
