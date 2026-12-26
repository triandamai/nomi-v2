import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { GET, POST } = await import('./+server');

describe('browser notifications for this device', () => {
	it('passes the key on, and the answer when there is none', async () => {
		const ready = fakeBackend(() => json({ public_key: 'k' }));
		expect(await (await GET(fakeEvent({ fetch: ready.fetch, locals: { accessToken: 't' } }) as never)).json()).toEqual({ public_key: 'k' });
		const missing = fakeBackend(() => new Response('', { status: 404 }));
		expect((await GET(fakeEvent({ fetch: missing.fetch, locals: { accessToken: 't' } }) as never)).status).toBe(404);
	});

	it('saves only the address and keys the browser made', async () => {
		const api = fakeBackend(() => new Response(null, { status: 204 }));
		const made = { endpoint: 'https://push.example/1', keys: { p256dh: 'p', auth: 'a' } };
		const event = { ...fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }), request: new Request('http://localhost/settings/notifications/push', { method: 'POST', body: JSON.stringify({ ...made, expirationTime: null }) }) };
		expect((await POST(event as never)).status).toBe(204);
		expect(api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/devices/web-push', body: made });
		expect(api.calls[0].body).not.toHaveProperty('expirationTime');
	});
});
