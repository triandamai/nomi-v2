import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { GET } = await import('./+server');

describe('downloading the data export', () => {
	it('hands over the backend’s zip, named as it named it', async () => {
		const backend = fakeBackend(() => new Response('PKzip', { status: 200, headers: { 'content-type': 'application/zip', 'content-disposition': 'attachment; filename="nomi-data-2027-01-02.zip"' } }));
		const response = await GET(fakeEvent({ fetch: backend.fetch, locals: { accessToken: 't' } }) as never);
		expect(backend.calls[0].url).toBe('http://api.test/api/account/export/download');
		expect(response.status).toBe(200);
		expect(response.headers.get('content-type')).toBe('application/zip');
		expect(response.headers.get('content-disposition')).toContain('nomi-data-2027-01-02.zip');
		expect(await response.text()).toBe('PKzip');
	});

	it('is a 404 when nothing is ready', async () => {
		const backend = fakeBackend(() => new Response('no export is ready', { status: 404 }));
		const thrown = await Promise.resolve(GET(fakeEvent({ fetch: backend.fetch, locals: { accessToken: 't' } }) as never)).catch((error) => error);
		expect(thrown).toMatchObject({ status: 404 });
	});
});
