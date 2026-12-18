import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load: loadPage } = await import('./+page.server');
const load = async (event: never) => (await loadPage(event)) as Record<string, unknown>;

describe('the Design Studio page loader', () => {
	it('returns v4: true along with studio data, sessionId, and requested version', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/sessions/chat-42/design')) {
				return json({
					directions: { version: 1, brief_version: 1, directions: [] },
					previews: [],
					feedback: [],
					approval: null,
				});
			}
			return new Response('', { status: 404 });
		});

		const event = fakeEvent({
			fetch: backend.fetch,
			locals: { accessToken: 'tok' },
			params: { id: 'chat-42' },
			url: 'http://localhost/chat/chat-42/design?version=2',
		});

		const data = await load(event as never);
		expect(data).toMatchObject({
			v4: true,
			sessionId: 'chat-42',
			wanted: '2',
			previews: [],
			feedback: [],
			approval: null,
		});
	});

	it('throws 404 when the studio is missing or forbidden', async () => {
		const backend = fakeBackend(() => new Response('', { status: 404 }));
		const event = fakeEvent({
			fetch: backend.fetch,
			locals: { accessToken: 'tok' },
			params: { id: 'missing' },
			url: 'http://localhost/chat/missing/design',
		});

		await expect(load(event as never)).rejects.toMatchObject({ status: 404 });
	});

	it('throws 503 when the backend is unavailable', async () => {
		const backend = fakeBackend(() => new Response('', { status: 502 }));
		const event = fakeEvent({
			fetch: backend.fetch,
			locals: { accessToken: 'tok' },
			params: { id: 'chat-42' },
			url: 'http://localhost/chat/chat-42/design',
		});

		await expect(load(event as never)).rejects.toMatchObject({ status: 503 });
	});
});
