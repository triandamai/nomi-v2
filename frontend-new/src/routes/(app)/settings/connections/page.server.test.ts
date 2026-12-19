import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');
const google = await import('../../../connections/google/callback/+server');
const github = await import('../../../connections/github/callback/+server');

const CHAT = '0b9a6f1e-2c3d-4e5f-8a9b-0c1d2e3f4a5b';
const run = (name: keyof typeof actions, form: Record<string, string>, answer: Parameters<typeof fakeBackend>[0] = () => new Response(null, { status: 204 })) => {
	const api = fakeBackend(answer);
	const event = fakeEvent({ url: 'http://localhost/settings/connections', form, fetch: api.fetch, locals: { accessToken: 'token' } });
	return { api, event, result: actions[name](event as never) };
};

describe('Settings › Connections', () => {
	it('names itself with how many are connected', async () => {
		const api = fakeBackend((call) => (call.url.endsWith('/github') ? json({ oauth: true, connection: { login: 'mario', kind: 'oauth' } }) : json({ google: { configured: true, email: null, services: [] }, hevy: null })));
		const data = await load(fakeEvent({ url: `http://localhost/settings/connections?resume=${CHAT}`, fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ title: 'Connections', meta: '1 connected', resume: CHAT });
	});

	it('shows the error page when nothing can be read', async () => {
		const api = fakeBackend(() => 'unreachable');
		expect(await thrown(() => load(fakeEvent({ url: 'http://localhost/settings/connections', fetch: api.fetch, locals: { accessToken: 'token' } }) as never))).toMatchObject({ status: 503 });
	});

	it('sends the person to Google with the services they chose, and the chat to come back to', async () => {
		const api = fakeBackend(() => json({ url: 'https://accounts.google.com/o' }));
		const body = new FormData();
		body.append('service', 'gmail');
		body.append('service', 'calendar');
		body.append('service', 'nonsense');
		body.append('resume', CHAT);
		const event = { ...fakeEvent({ url: 'http://localhost/settings/connections', fetch: api.fetch, locals: { accessToken: 'token' } }), request: new Request('http://localhost/settings/connections', { method: 'POST', body }) };
		expect(await thrown(() => actions.google(event as never))).toMatchObject({ status: 303, location: 'https://accounts.google.com/o' });
		// Google comes back to this app.
		expect(api.calls[0].body).toEqual({ services: ['gmail', 'calendar'], resume_session_id: CHAT, origin: 'http://localhost' });
	});

	it('asks for at least one Google service', async () => {
		const { api, result } = run('google', {});
		expect(await result).toMatchObject({ status: 400, data: { app: 'google' } });
		expect(api.calls).toEqual([]);
	});

	it('sends the person to GitHub, keeping the chat to come back to', async () => {
		const { event, result } = run('github', { resume: CHAT }, () => json({ url: 'https://github.com/login/oauth' }));
		expect(await thrown(() => result)).toMatchObject({ status: 303, location: 'https://github.com/login/oauth' });
		expect(event.jar.get('nm_github_back')).toBe(`/chat/${CHAT}`);
	});

	it('connects with a GitHub token or a Hevy key, and says when one is refused', async () => {
		expect(await run('githubToken', { token: 'ghp_x' }, () => json({ oauth: false, connection: { login: 'm' } })).result).toEqual({ connected: 'github' });
		const refused = run('hevy', { api_key: 'bad' }, () => json({ error: 'key_rejected', detail: null }, 400));
		expect(await refused.result).toMatchObject({ status: 400, data: { app: 'hevy', message: 'Hevy didn’t accept that key. Copy it again from Hevy’s settings and paste it here.' } });
		expect(await run('hevy', { api_key: ' ' }).result).toMatchObject({ status: 400 });
	});

	it('disconnects each app, and nothing else', async () => {
		const { api, result } = run('disconnect', { app: 'hevy' });
		expect(await result).toEqual({ disconnected: 'hevy' });
		expect(api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/connections/hevy' });
		expect(await run('disconnect', { app: 'slack' }).result).toMatchObject({ status: 400 });
	});

	it('loads MCP servers and catalog gracefully without failing existing page load', async () => {
		const api = fakeBackend((call) => {
			if (call.url.endsWith('/github')) return json({ oauth: true, connection: null });
			if (call.url.endsWith('/api/connections/mcp')) {
				return json({
					servers: [{ id: 's-1', name: 'figma', url: 'https://mcp.figma.com/mcp', created_at: '2026-12-01T00:00:00Z', auth_kind: 'oauth', connected: true, status: 'ok', last_used_at: null }],
					recommended: [{ name: 'figma', url: 'https://mcp.figma.com/mcp', description: 'Read Figma frames', auth: 'oauth', built_in: false }],
					callable: true,
				});
			}
			if (call.url.endsWith('/api/connections/catalog')) return json([{ id: 'github', name: 'GitHub', category: 'building', for_agent: 'coding', access: ['write'], available: true }]);
			return json({ google: { configured: true, email: null, services: [] }, hevy: null });
		});
		const data = await load(fakeEvent({ url: 'http://localhost/settings/connections', fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({
			mcpServers: [{ id: 's-1', name: 'figma' }],
			mcpCallable: true,
			mcpCatalog: [{ id: 'github' }],
		});
	});

	it('falls back to empty MCP lists when the MCP endpoints are unavailable', async () => {
		const api = fakeBackend((call) => {
			if (call.url.endsWith('/github')) return json({ oauth: true, connection: null });
			if (call.url.endsWith('/api/connections/mcp') || call.url.endsWith('/api/connections/catalog')) return 'unreachable';
			return json({ google: { configured: true, email: null, services: [] }, hevy: null });
		});
		const data = await load(fakeEvent({ url: 'http://localhost/settings/connections', fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ mcpServers: [], mcpCatalog: [] });
	});

	it('starts MCP OAuth with origin and maps errors to plain copy', async () => {
		const ok = run('mcpOAuth', { name: 'figma', url: 'https://mcp.figma.com/mcp' }, () => json({ url: 'https://www.figma.com/oauth' }));
		expect(await thrown(() => ok.result)).toMatchObject({ status: 303, location: 'https://www.figma.com/oauth' });
		expect(ok.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/connections/mcp/oauth/start',
			body: { name: 'figma', url: 'https://mcp.figma.com/mcp', origin: 'http://localhost' },
		});

		const missing = await run('mcpOAuth', { name: ' ', url: 'https://mcp.figma.com/mcp' }).result;
		expect(missing).toMatchObject({ status: 400, data: { app: 'mcp' } });

		const denied = await run('mcpOAuth', { name: 'figma', url: 'http://127.0.0.1/mcp' }, () => json({ error: 'private_url' }, 400)).result;
		expect(denied).toMatchObject({ status: 400, data: { app: 'mcp' } });
		expect((denied as { data: { message: string } }).data.message).not.toContain('private_url');
	});

	it('adds a non-OAuth MCP server and removes one by id', async () => {
		const added = run('mcpAdd', { name: 'Studio Tokens', url: 'https://tokens.example.com/mcp' }, () => json({ id: 't-1', name: 'Studio Tokens' }, 201));
		expect(await added.result).toEqual({ connected: 'mcp' });
		expect(added.api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/connections/mcp',
			body: { name: 'Studio Tokens', url: 'https://tokens.example.com/mcp' },
		});

		const invalid = await run('mcpAdd', { name: 'Bad', url: 'file:///etc/passwd' }, () => json({ error: 'invalid_url' }, 400)).result;
		expect(invalid).toMatchObject({ status: 400, data: { app: 'mcp' } });
		expect((invalid as { data: { message: string } }).data.message).not.toContain('invalid_url');

		const removed = run('mcpRemove', { id: 't-1' });
		expect(await removed.result).toEqual({ disconnected: 'mcp', removedId: 't-1' });
		expect(removed.api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/connections/mcp/t-1' });

		expect(await run('mcpRemove', { id: '' }).result).toMatchObject({ status: 400, data: { app: 'mcp' } });
	});
});

describe('coming back from Google and GitHub', () => {
	const back = (handler: (event: never) => unknown, query: string, answer: Parameters<typeof fakeBackend>[0], cookies: Record<string, string> = {}) => {
		const api = fakeBackend(answer);
		return handler(fakeEvent({ url: `http://localhost/x${query}`, fetch: api.fetch, cookies, locals: { accessToken: 'token' } }) as never);
	};

	it('finishes Google, back to the chat that asked or to Connections', async () => {
		expect(await thrown(() => back(google.GET, '?code=c&state=s', () => json({ email: 'a@b.c', services: ['gmail'], resume_session_id: CHAT })))).toMatchObject({ location: `/chat/${CHAT}?connected=google` });
		expect(await thrown(() => back(google.GET, '?code=c&state=s', () => json({ email: 'a@b.c', services: ['gmail'], resume_session_id: null })))).toMatchObject({ location: '/settings/connections?connected=google' });
	});

	it('says so when the person declined or it failed', async () => {
		expect(await thrown(() => back(google.GET, '?error=access_denied', () => json({})))).toMatchObject({ location: '/settings/connections?error=declined' });
		expect(await thrown(() => back(google.GET, '?code=c&state=s', () => new Response('bad state', { status: 400 })))).toMatchObject({ location: '/settings/connections?error=failed' });
	});

	it('finishes GitHub, back to where the person was', async () => {
		expect(await thrown(() => back(github.GET, '?code=c&state=s', () => json({ oauth: true, connection: {} }), { nm_github_back: `/chat/${CHAT}` }))).toMatchObject({ location: `/chat/${CHAT}` });
		expect(await thrown(() => back(github.GET, '?code=c&state=s', () => json({ oauth: true, connection: {} })))).toMatchObject({ location: '/settings/connections?connected=github' });
	});
});
