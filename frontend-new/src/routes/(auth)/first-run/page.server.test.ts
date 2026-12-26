import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));
vi.mock('$env/dynamic/public', () => ({ env: {} }));

const { actions, load } = await import('./+page.server');

const signedIn = { locals: { accessToken: 'a1' } };

type Backend = { onboarding?: unknown; legal?: unknown; profile?: unknown };

const open = (step: number) => ({ needed: true, step, skipped: false, ask_later: false, answers: { role: null, business_type: null, team_size: null, heard_from: null } });
const legalOwed = { outdated: true, documents: [{ document: 'terms', current_version: '1.2', accepted_version: null }, { document: 'privacy', current_version: '1.1', accepted_version: null }] };
const legalDone = { outdated: false, documents: [{ document: 'terms', current_version: '1.2', accepted_version: '1.2' }, { document: 'privacy', current_version: '1.1', accepted_version: '1.1' }] };

function backend(state: Backend) {
	return fakeBackend((call: BackendCall) => {
		const path = call.url.replace('http://api.test', '');
		if (path === '/api/onboarding' && call.method === 'GET') return state.onboarding ? json(state.onboarding) : json({ error: 'internal' }, 500);
		if (path === '/api/onboarding') return json(open((call.body as { step?: number } | null)?.step ?? 1));
		if (path === '/api/onboarding/complete') return json({ ...open(5), needed: false });
		if (path === '/api/legal/status') return json(state.legal ?? legalDone);
		if (path === '/api/legal/accept') return json({});
		if (path === '/api/profile') return json(state.profile ?? { display_name: 'Budi Santoso', email: 'budi@warungkopi.id' });
		return json({}, 404);
	});
}

const HOME_WITH_PROMPT = `/?q=${encodeURIComponent('Kasir warung kopi & QRIS')}`;
const at = (redirectTo?: string) => `http://localhost/first-run${redirectTo ? `?redirect_to=${encodeURIComponent(redirectTo)}` : ''}`;
const sent = (api: ReturnType<typeof backend>, path: string, method = 'PUT') => api.calls.filter((c) => c.url === `http://api.test${path}` && c.method === method).map((c) => c.body);

function visit(url: string, state: Backend) {
	const api = backend(state);
	return { api, run: () => load(fakeEvent({ url, fetch: api.fetch, ...signedIn }) as never) as Promise<Record<string, unknown>> };
}

function post(action: keyof typeof actions, form: Record<string, string>, url = at(), state: Backend = {}) {
	const api = backend(state);
	return { api, run: () => actions[action](fakeEvent({ url, form, fetch: api.fetch, ...signedIn }) as never) };
}

describe('first run: which step', () => {
	it('needs a sign-in, and comes back here after it', async () => {
		const event = fakeEvent({ url: 'http://localhost/first-run?redirect_to=%2Finvite%2FXk29' });
		expect(await thrown(() => load(event as never))).toMatchObject({ status: 303, location: '/sign-in?redirect_to=%2Ffirst-run%3Fredirect_to%3D%252Finvite%252FXk29' });
	});

	it('lets through anyone with no onboarding, or when the backend cannot say', async () => {
		expect(await thrown(visit(at('/chats'), { onboarding: { ...open(5), needed: false } }).run)).toMatchObject({ status: 303, location: '/chats' });
		expect(await thrown(visit(at(), {}).run)).toMatchObject({ status: 303, location: '/' });
	});

	it('shows the terms first when they are owed, else only the name', async () => {
		expect(await visit(at(), { onboarding: open(1), legal: legalOwed }).run()).toMatchObject({ layout: 'onboarding', step: 'consent', documents: { terms: '1.2', privacy: '1.1' } });
		expect(await visit(at(), { onboarding: open(1) }).run()).toMatchObject({ step: 'name', name: 'Budi Santoso' });
		expect(await visit(at(), { onboarding: open(2) }).run()).toMatchObject({ step: 'name' });
	});

	it('someone halfway through the old steps is not stuck', async () => {
		for (const step of [3, 4, 5]) {
			const { api, run } = visit(at(HOME_WITH_PROMPT), { onboarding: open(step) });
			expect(await thrown(run)).toMatchObject({ status: 303, location: HOME_WITH_PROMPT });
			expect(sent(api, '/api/onboarding/complete', 'POST')).toEqual([{ skipped: false }]);
		}
		expect(await visit(at(), { onboarding: open(4), legal: legalOwed }).run()).toMatchObject({ step: 'consent' });
	});

	it('asks the name again when an old sign-up could not be finished', async () => {
		const failing = fakeBackend((call) => (call.url.endsWith('/complete') ? json({ error: 'internal' }, 500) : call.url.endsWith('/onboarding') ? json(open(4)) : json({})));
		expect(await load(fakeEvent({ url: at(), fetch: failing.fetch, ...signedIn }) as never)).toMatchObject({ step: 'name' });
	});
});

describe('first run: saving', () => {
	it('wants the box ticked, then agrees and moves to the name', async () => {
		expect(await post('consent', {}).run()).toMatchObject({ status: 400, data: { step: 'consent', fields: { agree: 'required' } } });
		const { api, run } = post('consent', { agree: 'on' }, at(HOME_WITH_PROMPT));
		expect(await thrown(run)).toMatchObject({ status: 303, location: `/first-run?${new URLSearchParams({ redirect_to: HOME_WITH_PROMPT })}` });
		expect(sent(api, '/api/legal/accept', 'POST')).toHaveLength(1);
		expect(sent(api, '/api/onboarding')).toEqual([{ step: 2 }]);
	});

	it('two steps at most before Home', async () => {
		const agreed = await thrown(post('consent', { agree: 'on' }).run);
		expect(agreed).toMatchObject({ location: '/first-run' });
		const { api, run } = post('name', { name: ' Budi ' });
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/' });
		expect(sent(api, '/api/profile')).toEqual([{ display_name: 'Budi' }]);
		expect(sent(api, '/api/onboarding/complete', 'POST')).toEqual([{ skipped: false }]);
	});

	it('needs a name, and opens the invite after it', async () => {
		expect(await post('name', { name: '  ' }).run()).toMatchObject({ status: 400, data: { fields: { name: 'required' } } });
		expect(await thrown(post('name', { name: 'Budi' }, at('/invite/Xk29')).run)).toMatchObject({ location: '/invite/Xk29' });
	});

	it('says so when the name could not be saved, keeping what was typed', async () => {
		const failing = fakeBackend(() => json({ error: 'internal' }, 500));
		const result = await actions.name(fakeEvent({ url: at(), form: { name: 'Budi' }, fetch: failing.fetch, ...signedIn }) as never);
		expect(result).toMatchObject({ status: 500, data: { step: 'name', failed: true, values: { name: 'Budi' } } });
	});
});

describe('the typed prompt survives sign-up with Google and with email', () => {
	const typed = 'Kasir warung kopi & QRIS';

	async function typeOnTheWebsite(): Promise<string> {
		const { actions: website } = await import('../../welcome/+page.server');
		const { location } = (await thrown(() => website.start(fakeEvent({ url: 'http://localhost/welcome?/start', form: { text: typed } }) as never))) as { location: string };
		return location;
	}

	async function finishFirstRun(location: string) {
		expect(location).toMatch(/^\/first-run\?/);
		const url = `http://localhost${location}`;
		const agreed = (await thrown(post('consent', { agree: 'on' }, url).run)) as { location: string };
		const named = (await thrown(post('name', { name: 'Budi' }, `http://localhost${agreed.location}`).run)) as { location: string };
		return new URL(named.location, 'http://localhost');
	}

	it('with email', async () => {
		const signIn = new URL(await typeOnTheWebsite(), 'http://localhost');
		const { withRedirect } = await import('$lib/auth/redirects');
		const home = await finishFirstRun(withRedirect('/first-run', signIn.searchParams.get('redirect_to')));
		expect([home.pathname, home.searchParams.get('q')]).toEqual(['/', typed]);
	});

	it('with Google', async () => {
		const signIn = new URL(await typeOnTheWebsite(), 'http://localhost');
		const { GOOGLE_RETURN_COOKIE } = await import('$lib/server/authFlow');
		const { GET } = await import('../../auth/google/callback/+server');
		const api = fakeBackend((call) =>
			call.url.endsWith('/api/auth/google/callback') ? json({ email: 'budi@warungkopi.id', is_new: true, linked: false, access_token: 'a1', refresh_token: 'r1' }) : json({}),
		);
		const event = fakeEvent({ url: 'http://localhost/auth/google/callback?code=c1&state=s1', cookies: { [GOOGLE_RETURN_COOKIE]: signIn.searchParams.get('redirect_to')! }, fetch: api.fetch });
		const { location } = (await thrown(() => GET(event as never))) as { location: string };
		const home = await finishFirstRun(location);
		expect([home.pathname, home.searchParams.get('q')]).toEqual(['/', typed]);
	});
});
