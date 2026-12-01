import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { POST } = await import('./+server');

function post(body: unknown, locals: Partial<App.Locals> = { accessToken: 't' }, status = 204) {
	const backend = fakeBackend(() => new Response(null, { status }));
	const event = fakeEvent({ fetch: backend.fetch, locals, url: 'http://localhost/legal-consent' });
	const request = new Request('http://localhost/legal-consent', { method: 'POST', body: JSON.stringify(body), headers: { 'content-type': 'application/json' } });
	return { backend, response: POST({ ...event, request } as never) };
}

describe('agreeing from the gate', () => {
	it('records the agreement as the person, 204', async () => {
		const { backend, response } = post({ marketing: false });
		expect((await response).status).toBe(204);
		expect(backend.calls[0]).toMatchObject({ url: 'http://api.test/api/legal/accept', body: { documents: ['terms', 'privacy'], channel: 'web' } });
	});

	it('takes only a real true as the marketing opt-in', async () => {
		const { backend, response } = post({ marketing: 'yes' });
		await response;
		expect(backend.calls).toHaveLength(1);
	});

	it('is refused to someone signed out, and passes the backend’s refusal on', async () => {
		expect((await post({}, {}).response).status).toBe(401);
		expect((await post({}, { accessToken: 't' }, 400).response).status).toBe(400);
	});
});
