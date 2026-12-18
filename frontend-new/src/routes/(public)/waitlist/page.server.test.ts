import { describe, expect, it } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

const { actions, load } = await import('./+page.server');

const join = (answer: Response | 'unreachable', form: Record<string, string> = { email: 'sari@warungkopi.id', business_type: 'umkm', building: 'Kasir + stok', utm_source: 'instagram' }) => {
	const backend = fakeBackend(() => answer);
	const event = { ...fakeEvent({ url: 'http://localhost/waitlist?/join', form, fetch: backend.fetch }), getClientAddress: () => '203.0.113.7' };
	return { backend, event, result: actions.join(event as never) };
};

describe('joining the waiting list', () => {
	it('passes the form, the campaign and the visitor’s address to the backend, then shows the crew’s welcome', async () => {
		const { backend, event, result } = join(new Response(null, { status: 202 }));
		expect(await thrown(() => result)).toMatchObject({ status: 303, location: '/waitlist/joined' });
		expect(JSON.parse(event.jar.get('nm_wl_joined') ?? '')).toEqual({ email: 'sari@warungkopi.id', building: 'Kasir + stok' });
		expect(event.cookieOptions.get('nm_wl_joined')).toMatchObject({ path: '/waitlist', httpOnly: true, sameSite: 'lax' });
		expect(backend.calls[0].url).toMatch(/\/api\/waitlist$/);
		expect(backend.calls[0].headers['x-forwarded-for']).toBe('203.0.113.7');
		expect(backend.calls[0].body).toMatchObject({ email: 'sari@warungkopi.id', business_type: 'umkm', building: 'Kasir + stok', utm_source: 'instagram' });
	});

	it('says what went wrong in words the form shows', async () => {
		expect(await join(json({ error: 'disposable_email' }, 400)).result).toMatchObject({ status: 400, data: { problem: 'email_disposable' } });
		expect(await join(json({ error: 'invalid_email_domain' }, 400)).result).toMatchObject({ status: 400, data: { problem: 'email_domain_invalid' } });
		expect(await join(json({ error: 'captcha_failed' }, 400)).result).toMatchObject({ status: 400, data: { problem: 'captcha_failed' } });
		expect(await join(json({ error: 'waitlist_closed' }, 409)).result).toMatchObject({ status: 409, data: { problem: 'closed' } });
		expect(await join(json({ error: 'rate_limited' }, 429)).result).toMatchObject({ status: 429, data: { problem: 'rate_limited' } });
		expect(await join('unreachable').result).toMatchObject({ status: 503, data: { problem: 'failed' } });
	});

	it('refuses an address that isn’t one before asking the backend', async () => {
		const { backend, result } = join(new Response(null, { status: 202 }), { email: 'bukan-email' });
		expect(await result).toMatchObject({ status: 400, data: { problem: 'email_invalid', values: { email: 'bukan-email' } } });
		expect(backend.calls).toHaveLength(0);
	});

	it('carries a visitor sent from sign in with their address, and stays open when the backend can’t say', async () => {
		const page = await load(fakeEvent({ url: 'http://localhost/waitlist?from=sign-in&email=budi%40gmail.com' }) as never);
		expect(page).toMatchObject({
			fromAuth: true,
			email: 'budi@gmail.com',
			refCode: '',
			referrer: null,
			status: { open: true, beta: 'open', launchDate: '2027-02-07' },
			launchVideo: { video: null, showStage: false },
		});
	});

	it('resolves a valid referral code and forwards ref_code on join', async () => {
		const backend = fakeBackend((call) => {
			if (call.url.endsWith('/api/waitlist/referrer/ALICE123')) return json({ valid: true, display_name: 'Alice W.' });
			return json({ open: true, closed_message: '', launch_date: '2027-02-07', beta: 'closed' });
		});
		const page = await load(fakeEvent({ url: 'http://localhost/waitlist?ref=alice123', fetch: backend.fetch }) as never);
		expect(page).toMatchObject({ refCode: 'ALICE123', referrer: { code: 'ALICE123', displayName: 'Alice W.' } });

		const joined = join(new Response(null, { status: 202 }), { email: 'bob@warungkopi.id', ref_code: 'alice123' });
		expect(await thrown(() => joined.result)).toMatchObject({ status: 303, location: '/waitlist/joined' });
		expect(joined.backend.calls[0].body).toMatchObject({ email: 'bob@warungkopi.id', ref_code: 'ALICE123' });
	});
});
