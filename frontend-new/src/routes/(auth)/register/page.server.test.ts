import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { actions, load } = await import('./+page.server');

const openBeta = { open: true, closed_message: '', launch_date: '2027-02-07', beta: 'open' as const };
const closedBeta = { ...openBeta, beta: 'closed' as const };
const verification = { challenge_id: 'c9', purpose: 'register', email: 'n******@nomi.test', expires_in: 600, resend_in: 60, sends_left: 5 };
const register = (form: Record<string, string>, answer: Parameters<typeof fakeBackend>[0], url = 'http://localhost/register', status: typeof openBeta | typeof closedBeta = openBeta) => {
	const api = fakeBackend((call) => (call.url.endsWith('/api/waitlist/status') ? json(status) : answer(call)));
	const event = fakeEvent({ url, form, fetch: api.fetch });
	return { api, event, run: () => actions.default(event as never) };
};

describe('create an account: the email alone', () => {
	it('asks for an email that looks like one before calling the backend', async () => {
		const { api, run } = register({ email: 'nope' }, () => json({}));
		expect(await run()).toMatchObject({ status: 400, data: { email: 'nope', method: 'code', fields: { email: 'email_invalid' }, alert: null } });
		expect(api.calls.filter((call) => call.method === 'POST')).toEqual([]);
	});

	it('redirects registration posts to the waitlist when waitlist mode is active', async () => {
		const { api, run } = register({ email: 'new@nomi.test' }, () => json({ verification }), 'http://localhost/register', closedBeta);
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/waitlist?from=register' });
		expect(api.calls.filter((call) => call.method === 'POST')).toEqual([]);
	});

	it('emails a code without asking for a password, and goes back to this page to change the address', async () => {
		const { api, event, run } = register({ email: 'new@nomi.test', password: 'ignored' }, () => json({ verification }), 'http://localhost/register?redirect_to=%2Fprojects');
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/verify' });
		const posts = api.calls.filter((call) => call.method === 'POST');
		expect(posts).toHaveLength(1);
		expect(posts[0]).toMatchObject({ url: 'http://api.test/api/auth/start', body: { email: 'new@nomi.test', language: 'en' } });
		expect(posts[0].body).not.toHaveProperty('password');
		expect(JSON.parse(event.jar.get('pending_sign_in')!)).toEqual({ challengeId: 'c9', email: 'n••••••@nomi.test', isNew: true, redirectTo: '/projects', from: 'register' });
	});

	it('joins the workspace an invite is for, through the code', async () => {
		const { api, run } = register({ email: 'new@nomi.test' }, () => json({ verification }), 'http://localhost/register?redirect_to=%2Finvite%2FXk29&email=new%40nomi.test');
		await thrown(run);
		expect(api.calls.find((call) => call.method === 'POST')?.body).toMatchObject({ email: 'new@nomi.test', invite_code: 'Xk29' });
	});

	it('says the backend’s refusals, and sends a closed beta to the waitlist', async () => {
		expect(await register({ email: 'temp@yopmail.com' }, () => json({ error: 'disposable_email' }, 400)).run()).toMatchObject({
			status: 400,
			data: { fields: { email: 'email_disposable' } },
		});
		expect(await register({ email: 'new@nomi.test' }, () => json({ error: 'too_many_codes' }, 429)).run()).toMatchObject({ status: 429, data: { alert: { kind: 'too_many_codes' } } });
		expect(await register({ email: 'new@nomi.test' }, () => 'unreachable').run()).toMatchObject({ status: 503, data: { alert: { kind: 'unreachable' } } });
		expect(await thrown(register({ email: 'new@nomi.test' }, () => json({ error: 'beta_closed' }, 403)).run)).toMatchObject({
			status: 303,
			location: '/waitlist?from=register&email=new%40nomi.test',
		});
		for (const kind of ['registration_disabled', 'auth_restricted'] as const) {
			expect(await register({ email: 'new@nomi.test' }, () => json({ error: kind }, 403)).run()).toMatchObject({
				status: 403,
				data: { alert: { kind } },
			});
		}
	});
});

describe('create an account: the page', () => {
	it('is the indexed front door: split beside the value panel, with its own title and structured data', async () => {
		const event = fakeEvent({ url: 'http://localhost/register?utm_source=x', fetch: fakeBackend(() => json({ available: true })).fetch });
		expect(await load(event as never)).toMatchObject({
			layout: 'split',
			seo: { title: 'Sign up for Nomi · Build apps for your business by chat', robots: 'index', structured: { '@type': 'SoftwareApplication', offers: { priceCurrency: 'IDR' } } },
		});
	});

	it('knows the invite it came from and the address it was sent to', async () => {
		const event = fakeEvent({ url: 'http://localhost/register?redirect_to=%2Finvite%2FXk29&email=new%40nomi.test', fetch: fakeBackend(() => json({ available: true })).fetch });
		expect(await load(event as never)).toMatchObject({ google: true, invite: 'Xk29', email: 'new@nomi.test', redirectTo: '/invite/Xk29' });
	});

	it('has no invite otherwise, and sends someone signed in on', async () => {
		expect(await load(fakeEvent({ url: 'http://localhost/register', fetch: fakeBackend(() => json({ available: false })).fetch }) as never)).toMatchObject({ invite: null, email: '' });
		expect(await thrown(() => load(fakeEvent({ url: 'http://localhost/register', locals: { accessToken: 'a1' } }) as never))).toMatchObject({ status: 303, location: '/' });
	});

	it('redirects to the waitlist when waitlist mode is active', async () => {
		const api = fakeBackend((call) => (call.url.endsWith('/api/waitlist/status') ? json(closedBeta) : json({ available: true })));
		expect(await thrown(() => load(fakeEvent({ url: 'http://localhost/register', fetch: api.fetch }) as never))).toMatchObject({
			status: 303,
			location: '/waitlist?from=register',
		});
	});
});
