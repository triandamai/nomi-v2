import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test', PREVIEW_GRANT_SECRET: 'play-test-secret-play-test-secret' } }));

const { load, actions } = await import('./+page.server');

const STATUS = { open: true, full: false, used_tokens: 2_800_000, budget_tokens: 10_000_000, model: 'DeepSeek V4 Flash', keep_days: 7 };
const PROJECT = { id: 'p1', name: 'Kasir Kopi Senja', session_id: 's1', files_version: 4, files: [{ path: 'index.html', content_type: 'text/html', size_bytes: 900 }], stack: 'static' };
const REPLY = { id: 'm2', sender: 'assistant', content: 'Kasirnya udah jadi.', content_blocks: null, created_at: '2026-12-12T09:00:00Z', my_feedback: null, agent_display_name: 'Koda', memory_count: 0 };

type Routes = Record<string, (call: BackendCall) => Response | 'unreachable'>;

function backend(routes: Routes) {
	return fakeBackend((call) => {
		const path = call.url.replace('http://api.test', '').split('?')[0];
		const route = routes[`${call.method} ${path}`];
		return route ? route(call) : json({ error: 'not_found' }, 404);
	});
}

const common: Routes = {
	'GET /api/playground/status': () => json(STATUS),
	'GET /api/waitlist/status': () => json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' }),
};

const visitor: Routes = {
	...common,
	'GET /api/platform/access': () => json({ playground: true }),
	'GET /api/projects': () => json({ projects: [{ id: 'p1' }] }),
	'GET /api/projects/p1': () => json(PROJECT),
	'GET /api/sessions/s1/messages': () => json({ messages: [REPLY] }),
	'GET /api/projects/p1/deploy': () => json({ available: true, url: null, publishes: [] }),
	'GET /api/usage/brief': () => json({ plan: { monthly_tokens: 300_000 }, tokens_used: 90_000 }),
};

const visit = (routes: Routes, locals: Partial<App.Locals> = {}) => {
	const api = backend(routes);
	const event = fakeEvent({ url: 'http://localhost/play', fetch: api.fetch, locals });
	return { api, event, run: () => load(event as never) };
};

const act = (name: keyof typeof actions, routes: Routes, form: Record<string, string>, locals: Partial<App.Locals> = {}) => {
	const api = backend(routes);
	const event = { ...fakeEvent({ url: `http://localhost/play?/${name}`, form, fetch: api.fetch, locals }), getClientAddress: () => '203.0.113.7' };
	return { api, event, run: () => actions[name](event as never) };
};

describe('/play', () => {
	it('shows a newcomer the start screen with what is left of the demo', async () => {
		const page = (await visit(common).run()) as Record<string, unknown>;
		expect(page).toMatchObject({ build: null, launchDate: '2027-02-07', status: { open: true, usedTokens: 2_800_000, model: 'DeepSeek V4 Flash', keepDays: 7 } });
	});

	it('sends someone with an account to a new chat', async () => {
		const routes = { ...common, 'GET /api/platform/access': () => json({ playground: false }) };
		expect(await thrown(visit(routes, { accessToken: 't' }).run)).toMatchObject({ status: 303, location: '/chat/new' });
	});

	it('opens a visitor’s project with its chat, preview and their own allowance', async () => {
		const page = (await visit(visitor, { accessToken: 'visitor-token' }).run()) as { build: Record<string, unknown> };
		expect(page.build).toMatchObject({ id: 'p1', name: 'Kasir Kopi Senja', sessionId: 's1', canPublish: true, live: null, publishing: false, usedUp: false, usage: { used: 90_000, allowance: 300_000 } });
		expect(page.build.preview).toMatch(/^\/projects\/p1\/preview\/~.+\/$/);
		expect((page.build.messages as { content_html: string }[])[0].content_html).toContain('Kasirnya udah jadi.');
	});

	it('sees a demo whose tokens ran out in its last reply', async () => {
		const spent = { ...REPLY, content: 'Token demo udah habis.', content_blocks: [{ kind: 'run_failed', failure_kind: 'playground_used_up' }] };
		const page = (await visit({ ...visitor, 'GET /api/sessions/s1/messages': () => json({ messages: [spent] }) }, { accessToken: 't' }).run()) as { build: { usedUp: boolean } };
		expect(page.build.usedUp).toBe(true);
	});

	it('starts a visit, makes the project and sends the first ask in one go', async () => {
		const routes: Routes = {
			...common,
			'POST /api/playground/session': () => json({ access_token: 'visitor-token', refresh_token: 'visitor-refresh' }, 201),
			'POST /api/projects': () => json({ session_id: 's1', project_id: 'p1' }, 201),
			'POST /api/sessions/s1/messages': () => json({ user_message: {} }, 202),
		};
		const { api, event, run } = act('start', routes, { prompt: 'Bikinin kasir warung kopi' });
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/play' });
		expect(api.calls.map((call) => `${call.method} ${call.url.replace('http://api.test', '')}`)).toEqual([
			'POST /api/playground/session',
			'POST /api/projects',
			'POST /api/sessions/s1/messages',
		]);
		expect(api.calls[0].headers['x-forwarded-for']).toBe('203.0.113.7');
		expect(api.calls[1].headers.authorization).toBe('Bearer visitor-token');
		expect(api.calls[2].body).toEqual({ text: 'Bikinin kasir warung kopi' });
		expect(event.jar.get('refresh_token')).toBe('visitor-refresh');
	});

	it('keeps the ask and says why when the demo can’t start', async () => {
		expect(await act('start', common, { prompt: '  ' }).run()).toMatchObject({ status: 400, data: { problem: 'empty' } });
		for (const [status, error, problem, code] of [
			[409, 'playground_full', 'full', 409],
			[503, 'playground_off', 'off', 503],
			[429, 'rate_limited', 'rate_limited', 429],
		] as const) {
			const routes = { ...common, 'POST /api/playground/session': () => json({ error }, status) };
			expect(await act('start', routes, { prompt: 'Rekap stok gudang' }).run()).toMatchObject({ status: code, data: { problem, prompt: 'Rekap stok gudang' } });
		}
	});

	it('passes a follow-up to Koda in the project’s chat', async () => {
		const routes = { ...visitor, 'POST /api/sessions/s1/messages': () => json({ user_message: {} }, 202) };
		const { api, run } = act('send', routes, { prompt: 'Tambahin menu Es teh Rp 8.000' }, { accessToken: 't' });
		expect(await run()).toEqual({ sent: true });
		expect(api.calls.at(-1)).toMatchObject({ method: 'POST', body: { text: 'Tambahin menu Es teh Rp 8.000' } });
	});

	it('publishes the visitor’s project and passes on a refusal', async () => {
		const ok = act('publish', { ...visitor, 'POST /api/projects/p1/deploy/publish': () => json({ id: 'd1', status: 'running' }, 202) }, {}, { accessToken: 't' });
		expect(await ok.run()).toEqual({ publishing: true });
		const nothing = act('publish', { ...visitor, 'POST /api/projects/p1/deploy/publish': () => json({ error: "there's nothing to publish yet" }, 422) }, {}, { accessToken: 't' });
		expect(await nothing.run()).toMatchObject({ status: 422, data: { problem: 'publish_failed', message: "there's nothing to publish yet" } });
	});
});
