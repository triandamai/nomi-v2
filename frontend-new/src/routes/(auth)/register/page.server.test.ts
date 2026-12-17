import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { actions, load } = await import('./+page.server');

const verification = { challenge_id: 'c9', purpose: 'register', email: 'n******@nomi.test', expires_in: 600, resend_in: 60, sends_left: 5 };
const register = (form: Record<string, string>, answer: Parameters<typeof fakeBackend>[0], url = 'http://localhost/register') => {
	const api = fakeBackend(answer);
	const event = fakeEvent({ url, form, fetch: api.fetch });
	return { api, event, run: () => actions.default(event as never) };
};

describe('create an account: the email alone', () => {
	it('asks for an email that looks like one before calling the backend', async () => {
		const { api, run } = register({ email: 'nope' }, () => json({}));
		expect(await run()).toMatchObject({ status: 400, data: { email: 'nope', method: 'code', fields: { email: 'email_invalid' }, alert: null } });
		expect(api.calls).toEqual([]);
	});

	it('emails a code without asking for a password, and goes back to this page to change the address', async () => {
		const { api, event, run } = register({ email: 'new@nomi.test', password: 'ignored' }, () => json({ verification }), 'http://localhost/register?redirect_to=%2Fprojects');
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/verify' });
		expect(api.calls).toHaveLength(1);
		expect(api.calls[0]).toMatchObject({ url: 'http://api.test/api/auth/start', body: { email: 'new@nomi.test', language: 'en' } });
		expect(api.calls[0].body).not.toHaveProperty('password');
		expect(JSON.parse(event.jar.get('pending_sign_in')!)).toEqual({ challengeId: 'c9', email: 'n••••••@nomi.test', isNew: true, redirectTo: '/projects', from: 'register' });
	});

	it('joins the workspace an invite is for, through the code', async () => {
		const { api, run } = register({ email: 'new@nomi.test' }, () => json({ verification }), 'http://localhost/register?redirect_to=%2Finvite%2FXk29&email=new%40nomi.test');
		await thrown(run);
		expect(api.calls[0].body).toMatchObject({ email: 'new@nomi.test', invite_code: 'Xk29' });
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
});
