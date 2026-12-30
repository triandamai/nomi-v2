import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { GET } = await import('./+server');

describe('admin projects orgs endpoint', () => {
	it('proxies active organizations with optional query', async () => {
		const api = fakeBackend(() => json({ organizations: [{ id: 'o1', name: 'Acme' }], total: 1 }));
		const response = await GET(fakeEvent({ url: 'http://localhost/admin/projects/orgs?query=acme', fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(response.status).toBe(200);
		expect(await response.json()).toEqual({ organizations: [{ id: 'o1', name: 'Acme' }], total: 1 });
		expect(api.calls[0].url).toBe('http://api.test/api/admin/organizations?active_only=true&page_size=100&query=acme');
	});

	it('omits empty query and forwards error status', async () => {
		const api = fakeBackend(() => json({ error: 'forbidden' }, 403));
		const response = await GET(fakeEvent({ url: 'http://localhost/admin/projects/orgs', fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(response.status).toBe(403);
		expect(api.calls[0].url).toBe('http://api.test/api/admin/organizations?active_only=true&page_size=100');
	});
});
