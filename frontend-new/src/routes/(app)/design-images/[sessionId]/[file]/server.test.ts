import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { GET } = await import('./+server');
const png = () => new Response('png-bytes', { headers: { 'content-type': 'image/png', 'cache-control': 'private, max-age=3600' } });
const event = (url: string, answer: () => Response) => {
	const backend = fakeBackend(answer);
	return { backend, event: fakeEvent({ url, params: { sessionId: 'c1', file: 'a.png' }, cookies: { access_token: 'token' }, fetch: backend.fetch }) };
};

describe('an image Sora made, from the chat', () => {
	it('is read from the backend with the person’s sign-in and shown in the page', async () => {
		const { backend, event: request } = event('http://localhost/design-images/c1/a.png', png);
		const response = await GET(request as never);
		expect(backend.calls[0].url).toBe('http://api.test/api/sessions/c1/design/images/a.png');
		expect(response.status).toBe(200);
		expect(response.headers.get('content-type')).toBe('image/png');
		expect(response.headers.get('content-disposition')).toBeNull();
		expect(await response.text()).toBe('png-bytes');
	});

	it('downloads under its own name when asked', async () => {
		const { event: request } = event('http://localhost/design-images/c1/a.png?download', png);
		const response = await GET(request as never);
		expect(response.headers.get('content-disposition')).toBe('attachment; filename="a.png"');
	});

	it('is not found for someone who can’t open the chat', async () => {
		const { event: request } = event('http://localhost/design-images/c1/a.png', () => new Response('session not found', { status: 404 }));
		expect((await GET(request as never)).status).toBe(404);
	});
});
