import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test', ANALYTICS_VISITOR_SECRET: 'a-long-random-secret' } }));

const { POST } = await import('./+server');

const chrome = 'Mozilla/5.0 (Linux; Android 14) Chrome/131.0';
const view = { kind: 'view', path: '/waitlist', referrer_host: 'www.instagram.com', utm_source: 'instagram', utm_medium: '', utm_campaign: '' };

type Sent = { body?: string; address?: string; headers?: Record<string, string>; cookies?: Record<string, string> };

function sent(backend: ReturnType<typeof fakeBackend>, { body = JSON.stringify(view), address = '36.71.4.10', headers = {}, cookies = {} }: Sent = {}) {
	const event = fakeEvent({ url: 'https://nomi.build/waitlist/events', fetch: backend.fetch, cookies });
	const request = new Request(event.url, { method: 'POST', headers: { 'Content-Type': 'application/json', 'User-Agent': chrome, ...headers }, body });
	return { event, run: () => POST({ ...event, request, getClientAddress: () => address } as never) };
}

describe('POST /waitlist/events', () => {
	it('passes the event on with a visitor id made here, not one the browser sent', async () => {
		const backend = fakeBackend(() => new Response(null, { status: 204 }));
		const response = await sent(backend, { body: JSON.stringify({ ...view, visitor_id: 'from-the-browser' }) }).run();
		expect(response.status).toBe(204);
		expect(backend.calls).toHaveLength(1);
		expect(backend.calls[0].url).toBe('http://api.test/api/waitlist/events');
		const { visitor_id, ...rest } = backend.calls[0].body as Record<string, string>;
		expect(rest).toEqual(view);
		expect(visitor_id).toMatch(/^[0-9a-f]{64}$/);
	});

	it('gives one address and browser the same id, and another address another', async () => {
		const backend = fakeBackend(() => new Response(null, { status: 204 }));
		await sent(backend).run();
		await sent(backend).run();
		await sent(backend, { address: '36.71.4.11' }).run();
		const ids = backend.calls.map((call) => (call.body as { visitor_id: string }).visitor_id);
		expect(ids[0]).toBe(ids[1]);
		expect(ids[2]).not.toBe(ids[0]);
	});

	it('records nothing for a browser that asks not to be tracked', async () => {
		const backend = fakeBackend(() => new Response(null, { status: 204 }));
		expect((await sent(backend, { headers: { 'Sec-GPC': '1' } }).run()).status).toBe(204);
		expect((await sent(backend, { headers: { DNT: '1' } }).run()).status).toBe(204);
		expect(backend.calls).toHaveLength(0);
	});

	it('clears the visitor cookie an earlier version left behind', async () => {
		const backend = fakeBackend(() => new Response(null, { status: 204 }));
		const { event, run } = sent(backend, { cookies: { nm_vid: 'old-id' } });
		await run();
		expect(event.jar.has('nm_vid')).toBe(false);
	});

	it('refuses a body that is too large or is not one event', async () => {
		const backend = fakeBackend(() => new Response(null, { status: 204 }));
		expect((await sent(backend, { body: 'x'.repeat(2049) }).run()).status).toBe(413);
		expect((await sent(backend, { body: 'not json' }).run()).status).toBe(400);
		expect((await sent(backend, { body: '[1,2]' }).run()).status).toBe(400);
		expect(backend.calls).toHaveLength(0);
	});

	it('says 400 when the backend refuses the event, and 204 when it cannot be reached', async () => {
		expect((await sent(fakeBackend(() => new Response(null, { status: 400 }))).run()).status).toBe(400);
		expect((await sent(fakeBackend(() => 'unreachable')).run()).status).toBe(204);
	});

	it('still records the visit when the client address cannot be read', async () => {
		const backend = fakeBackend(() => new Response(null, { status: 204 }));
		const event = fakeEvent({ url: 'https://nomi.build/waitlist/events', fetch: backend.fetch });
		const request = new Request(event.url, { method: 'POST', headers: { 'User-Agent': chrome }, body: JSON.stringify(view) });
		const getClientAddress = () => {
			throw new Error('Address header was specified with ADDRESS_HEADER=x-forwarded-for but is absent from request');
		};
		expect((await POST({ ...event, request, getClientAddress } as never)).status).toBe(204);
		expect(backend.calls).toHaveLength(1);
	});
});
