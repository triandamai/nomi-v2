import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const callback = await import('./+server');

describe('MCP OAuth callback', () => {
	const call = (query: string, answer: Parameters<typeof fakeBackend>[0] = () => json({ id: '1', name: 'figma' })) => {
		const api = fakeBackend(answer);
		const event = fakeEvent({ url: `http://localhost/connections/mcp/callback${query}`, fetch: api.fetch, locals: { accessToken: 'token' } });
		return { api, result: thrown(() => callback.GET(event as never)) };
	};

	it('redirects to declined when the provider returns error', async () => {
		const { api, result } = call('?error=access_denied&state=s1');
		expect(await result).toMatchObject({ status: 303, location: '/settings/connections?error=declined' });
		expect(api.calls).toEqual([]);
	});

	it('redirects to declined when code or state is missing', async () => {
		expect(await call('?code=only-code').result).toMatchObject({ status: 303, location: '/settings/connections?error=declined' });
		expect(await call('?state=only-state').result).toMatchObject({ status: 303, location: '/settings/connections?error=declined' });
		expect(await call('').result).toMatchObject({ status: 303, location: '/settings/connections?error=declined' });
	});

	it('redirects to failed when the backend rejects the callback', async () => {
		const { api, result } = call('?code=c1&state=s1', () => json({ error: 'state_expired' }, 400));
		expect(await result).toMatchObject({ status: 303, location: '/settings/connections?error=failed' });
		expect(api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/connections/mcp/oauth/callback',
			body: { code: 'c1', state: 's1' },
		});
	});

	it('redirects to connected=mcp on success', async () => {
		const { api, result } = call('?code=c2&state=s2', () => json({ id: 'fig-1', name: 'figma', connected: true, status: 'ok' }));
		expect(await result).toMatchObject({ status: 303, location: '/settings/connections?connected=mcp' });
		expect(api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/connections/mcp/oauth/callback',
			body: { code: 'c2', state: 's2' },
		});
	});
});
