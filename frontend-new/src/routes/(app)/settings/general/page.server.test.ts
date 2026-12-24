import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const answers: Record<string, unknown> = {
	'/api/profile': { email: 'sari@example.com' },
	'/api/auth/google': { configured: true, password: true, google_email: null },
	'/api/devices': [
		{ id: 'here', current: true },
		{ id: 'phone', current: false },
		{ id: 'tablet', current: false },
	],
	'/api/preferences': { theme: 'dark', timezone: 'Asia/Jakarta', language: 'en', has_stored_timezone: true },
	'/api/notifications/preferences': { email_account: true, email_promos: false },
	'/api/notifications/reminder-preferences': { push_reminders: true, quiet_hours: null },
};
const backend = (answer?: Parameters<typeof fakeBackend>[0]) =>
	fakeBackend(answer ?? ((call) => (call.method === 'GET' ? json(answers[call.url.replace('http://api.test', '')]) : new Response(null, { status: 204 }))));
const run = (name: keyof typeof actions, form: Record<string, string>, answer?: Parameters<typeof fakeBackend>[0]) => {
	const api = backend(answer);
	return { api, result: actions[name](fakeEvent({ url: 'http://localhost/settings/general', form, fetch: api.fetch, locals: { accessToken: 'token' } }) as never) };
};

describe('Settings › General', () => {
	it('names itself and loads what it shows', async () => {
		const api = backend();
		const data = await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ title: 'Account', v4: true, email: 'sari@example.com', methods: { password: true } });
	});

	it('shows the error page when it can’t load', async () => {
		const api = backend(() => 'unreachable');
		expect(await thrown(() => load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 'token' } }) as never))).toMatchObject({ status: 503 });
	});

	it('sends the person to Google to add their account', async () => {
		const { result } = run('linkGoogle', {}, () => json({ url: 'https://accounts.google.com/o?x=1' }));
		expect(await thrown(() => result)).toMatchObject({ status: 303, location: 'https://accounts.google.com/o?x=1' });
	});

	it('removes Google, or says why it can’t', async () => {
		expect(await run('unlinkGoogle', {}).result).toEqual({ unlinked: true });
		const only = run('unlinkGoogle', {}, () => new Response('Google is the only way you sign in. Set a password first.', { status: 409 }));
		expect(await only.result).toMatchObject({ status: 409, data: { message: 'Google is the only way you sign in. Set a password first.' } });
	});

	it('signs out every device but this one', async () => {
		const { api, result } = run('signOutOthers', {});
		expect(await result).toEqual({ signedOut: true });
		expect(api.calls.map((call) => [call.method, call.url])).toEqual([['POST', 'http://api.test/api/auth/sign-out-others']]);
	});

	it('saves which emails they get', async () => {
		const { api, result } = run('emails', { email_account: 'false', email_promos: 'true' }, () => json({ email_account: false, email_promos: true }));
		expect(await result).toEqual({ emails: { email_account: false, email_promos: true } });
		expect(api.calls[0].body).toEqual({ email_account: false, email_promos: true });
	});

	it('saves reminder pushes and quiet hours, refusing a time that isn’t one', async () => {
		const answer = (call: { method: string }) => (call.method === 'PUT' ? json({ push_reminders: false, quiet_hours: { start: '22:00', end: '06:00' } }) : json({}));
		const pushes = run('reminders', { push_reminders: 'false' }, answer);
		expect(await pushes.result).toEqual({ reminders: { push_reminders: false, quiet_hours: { start: '22:00', end: '06:00' } } });
		expect(pushes.api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/notifications/reminder-preferences', body: { push_reminders: false } });
		const quiet = run('reminders', { quiet: '22:00-06:00' }, answer);
		await quiet.result;
		expect(quiet.api.calls[0].body).toEqual({ quiet_hours: { start: '22:00', end: '06:00' } });
		const off = run('reminders', { quiet: 'off' }, answer);
		await off.result;
		expect(off.api.calls[0].body).toEqual({ quiet_hours: null });
		const bad = run('reminders', { quiet: '25:00-06:00' }, answer);
		expect(await bad.result).toMatchObject({ status: 400 });
		expect(bad.api.calls).toEqual([]);
	});

	describe('changing the email, with a code to the new address', () => {
		const sent = { challenge_id: 'c9', purpose: 'change_email', email: 'n**@nomi.test', expires_in: 600, resend_in: 60, sends_left: 4 };

		it('sends the code, or says why it can’t on the field', async () => {
			const started = run('emailStart', { email: ' New@Nomi.test ', password: 'old-horse-1' }, () => json(sent));
			expect(await started.result).toEqual({ code: { challengeId: 'c9', email: 'n••@nomi.test', minutes: 10 } });
			expect(started.api.calls[0]).toMatchObject({ url: 'http://api.test/api/account/email', method: 'POST', body: { email: 'New@Nomi.test', password: 'old-horse-1' } });
			for (const [answer, message] of [
				[json({ error: 'email_taken' }, 409), 'There’s already an account with this email. Sign in instead.'],
				[json({ error: 'same_email' }, 400), 'That’s the address you have now.'],
				[json({ error: 'invalid_email' }, 400), 'That doesn’t look like an email address.'],
			] as const) {
				expect(await run('emailStart', { email: 'x@nomi.test', password: 'old-horse-1' }, () => answer.clone()).result).toMatchObject({ data: { field: 'email', message } });
			}
			expect(await run('emailStart', { email: 'x@nomi.test' }).result).toMatchObject({ status: 400, data: { field: 'password' } });
			const empty = run('emailStart', { email: 'nope' });
			expect(await empty.result).toMatchObject({ status: 400, data: { field: 'email' } });
			expect(empty.api.calls).toEqual([]);
		});

		it('moves the account with the code, and says what went wrong with one', async () => {
			const moved = run('emailVerify', { challenge_id: 'c9', code: '048 917' }, () => json({ email: 'new@nomi.test' }));
			expect(await moved.result).toEqual({ email: 'new@nomi.test' });
			expect(moved.api.calls[0]).toMatchObject({ url: 'http://api.test/api/account/email/verify', body: { challenge_id: 'c9', code: '048917' } });
			expect(await run('emailVerify', { challenge_id: 'c9', code: '111111' }, () => json({ error: 'wrong_code', attempts_left: 2 }, 400)).result).toMatchObject({
				status: 400,
				data: { field: 'code', message: 'That code isn’t right. 2 tries left.' },
			});
			expect(await run('emailVerify', { challenge_id: 'c9', code: '111111' }, () => json({ error: 'expired' }, 410)).result).toMatchObject({ data: { field: 'code', ended: true } });
			expect(await run('emailVerify', { challenge_id: 'c9', code: '111111' }, () => json({ error: 'too_many_attempts' }, 410)).result).toMatchObject({ data: { ended: true } });
			const short = run('emailVerify', { challenge_id: 'c9', code: '12' });
			expect(await short.result).toMatchObject({ status: 400, data: { field: 'code' } });
			expect(short.api.calls).toEqual([]);
		});
	});

	describe('deleting the account', () => {
		it('emails a code for an account to close without its password', async () => {
			const sent = run('deleteCode', {}, () => json({ challenge_id: 'd1', purpose: 'delete_account', email: 's***@example.com', expires_in: 600, resend_in: 60, sends_left: 4 }));
			expect(await sent.result).toEqual({ code: { challengeId: 'd1', email: 's•••@example.com', minutes: 10 } });
			expect(sent.api.calls[0]).toMatchObject({ url: 'http://api.test/api/account/delete/code', method: 'POST' });
		});

		it('closes it with the password or a code, signs this device out and says so on sign in', async () => {
			const api = backend(() => new Response(null, { status: 204 }));
			const event = fakeEvent({ url: 'http://localhost/settings/general', form: { password: 'old-horse-1' }, fetch: api.fetch, locals: { accessToken: 'token' }, cookies: { access_token: 'token', refresh_token: 'r' } });
			expect(await thrown(() => actions.deleteAccount(event as never))).toMatchObject({ status: 303, location: '/sign-in?closed=1' });
			expect(api.calls[0]).toMatchObject({ url: 'http://api.test/api/account', method: 'DELETE', body: { password: 'old-horse-1' } });
			expect(event.jar.has('access_token')).toBe(false);
			const coded = run('deleteAccount', { challenge_id: 'd1', code: '048917' }, () => new Response(null, { status: 204 }));
			await thrown(() => coded.result);
			expect(coded.api.calls[0].body).toEqual({ challenge_id: 'd1', code: '048917' });
		});

		it('names the workspaces to hand over first, and says a wrong password or code on its field', async () => {
			const orgs = [{ id: 'o1', name: 'Warung Bu Sari' }];
			expect(await run('deleteAccount', { password: 'pw' }, () => json({ error: 'sole_owner', orgs }, 409)).result).toMatchObject({ status: 409, data: { soleOwner: orgs } });
			expect(await run('deleteAccount', { password: 'nope' }, () => json({ error: 'wrong_password' }, 403)).result).toMatchObject({
				status: 403,
				data: { field: 'password', message: 'That isn’t your current password.' },
			});
			expect(await run('deleteAccount', { challenge_id: 'd1', code: '111111' }, () => json({ error: 'wrong_code', attempts_left: 4 }, 400)).result).toMatchObject({
				data: { field: 'code', message: 'That code isn’t right. 4 tries left.' },
			});
			const neither = run('deleteAccount', {});
			expect(await neither.result).toMatchObject({ status: 400, data: { field: 'password' } });
			expect(neither.api.calls).toEqual([]);
		});
	});

	describe('the password, changed while signed in', () => {
		it('checks the new one is long enough and typed twice alike before asking the backend', async () => {
			for (const [form, field, message] of [
				[{ current: 'old-horse-1', next: 'short', confirm: 'short' }, 'next', 'Use at least 8 characters.'],
				[{ current: 'old-horse-1', next: 'brand-new-horse', confirm: 'brand-new-hors' }, 'confirm', 'The two passwords don’t match.'],
			] as const) {
				const { api, result } = run('password', form);
				expect(await result).toMatchObject({ status: 400, data: { field, message } });
				expect(api.calls).toEqual([]);
			}
		});

		it('changes it with the current one, or sets a first one without', async () => {
			const changed = run('password', { current: 'old-horse-1', next: 'brand-new-horse', confirm: 'brand-new-horse' });
			expect(await changed.result).toMatchObject({ password: 'changed' });
			expect(changed.api.calls[0]).toMatchObject({ url: 'http://api.test/api/auth/password', method: 'PUT', body: { current_password: 'old-horse-1', new_password: 'brand-new-horse' } });
			const set = run('password', { next: 'brand-new-horse', confirm: 'brand-new-horse' });
			expect(await set.result).toMatchObject({ password: 'set' });
			expect(set.api.calls[0]).toMatchObject({ body: { new_password: 'brand-new-horse' } });
			expect(set.api.calls[0].body).not.toHaveProperty('current_password');
		});

		it('says the backend’s refusals on the field they’re about', async () => {
			expect(await run('password', { current: 'nope', next: 'brand-new-horse', confirm: 'brand-new-horse' }, () => json({ error: 'wrong_password' }, 403)).result).toMatchObject({
				status: 403,
				data: { field: 'current', message: 'That isn’t your current password.' },
			});
			expect(await run('password', { current: 'old', next: 'brand-new-horse', confirm: 'brand-new-horse' }, () => json({ error: 'too_short' }, 400)).result).toMatchObject({
				status: 400,
				data: { field: 'next', message: 'Use at least 8 characters.' },
			});
			expect(await run('password', { next: 'brand-new-horse', confirm: 'brand-new-horse' }, () => json({ error: 'failed' }, 500)).result).toMatchObject({ status: 500, data: { message: expect.any(String) } });
		});
	});
});
