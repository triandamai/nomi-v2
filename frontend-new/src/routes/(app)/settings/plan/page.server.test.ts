import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const form = (body: Record<string, string>, answer: Parameters<typeof fakeBackend>[0]) => {
	const api = fakeBackend(answer);
	return { api, event: fakeEvent({ url: 'http://localhost/settings/plan', fetch: api.fetch, locals: { accessToken: 'token' }, form: body }) };
};

describe('Settings › Plan & usage', () => {
	it('names itself and loads the month in the address', async () => {
		const api = fakeBackend((call) => json(call.url.includes('/api/usage') ? { month: '2026-09' } : {}));
		const data = await load(fakeEvent({ url: 'http://localhost/settings/plan?month=2026-09', fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ title: 'Plan & usage', csv: '/settings/plan/usage.csv?month=2026-09', usage: { month: '2026-09' } });
	});

	it('shows the error page without the usage', async () => {
		const api = fakeBackend(() => 'unreachable');
		expect(await thrown(() => load(fakeEvent({ url: 'http://localhost/settings/plan', fetch: api.fetch, locals: { accessToken: 'token' } }) as never))).toMatchObject({ status: 503 });
	});

	it('checks the payment before reading plan and usage, and returns nothing without one', async () => {
		const api = fakeBackend((call) => json(call.url.includes('/api/usage') ? { month: '2026-11' } : call.url.includes('/billing/payments/') ? { id: 'pay1', status: 'paid', plan_name: 'Pro' } : {}));
		const data = await load(fakeEvent({ url: 'http://localhost/settings/plan?payment=pay1', fetch: api.fetch, locals: { accessToken: 'token' } }) as never);
		expect(data).toMatchObject({ payment: { id: 'pay1', status: 'paid', plan_name: 'Pro' } });
		expect(api.calls[0].url).toContain('/api/billing/payments/pay1');
		const none = await load(fakeEvent({ url: 'http://localhost/settings/plan', fetch: fakeBackend((call) => json(call.url.includes('/api/usage') ? { month: '2026-11' } : {})).fetch, locals: { accessToken: 'token' } }) as never);
		expect(none).toMatchObject({ payment: null });
	});

	it('joins a waitlist, or says it couldn’t', async () => {
		expect(await actions.waitlist(form({ plan: 'pro' }, () => json({ on_waitlist: true })).event as never)).toEqual({ waitlisted: 'pro' });
		expect(await actions.waitlist(form({ plan: 'gone' }, () => new Response('', { status: 404 })).event as never)).toMatchObject({ status: 502 });
	});

	it('prices a plan for the length and code picked', async () => {
		const asked = form({ plan: 'pro', months: '12', code: ' HEMAT ' }, () => json({ amount: 2_390_400 }));
		expect(await actions.quote(asked.event as never)).toEqual({ quote: { amount: 2_390_400 } });
		expect(asked.api.calls[0]).toMatchObject({ method: 'POST', url: 'http://api.test/api/billing/quote', body: { plan_id: 'pro', months: 12, code: 'HEMAT' } });
	});

	it.each([
		['We don\'t recognise that code.', 'We don’t recognise that code.'],
		['That coupon has expired.', 'That coupon has ended.'],
		['You\'ve already used that coupon.', 'You already used that coupon.'],
		['You can\'t use your own referral code.', 'You can’t use your own referral code.'],
	])('says on the code field why a code was refused: %s', async (said, shown) => {
		expect(await actions.quote(form({ plan: 'pro', code: 'X' }, () => new Response(said, { status: 400 })).event as never)).toMatchObject({ status: 400, data: { field: 'code', message: shown } });
	});

	it('opens the gateway’s page to pay, or comes back here when nothing is owed', async () => {
		const paying = form({ plan: 'pro', months: '6' }, () => json({ payment_id: 'pay1', status: 'pending', invoice_url: 'https://checkout.xendit.co/web/abc' }));
		expect(await actions.checkout(paying.event as never)).toEqual({ url: 'https://checkout.xendit.co/web/abc' });
		expect(paying.api.calls[0].body).toEqual({ plan_id: 'pro', months: 6 });
		expect(await actions.checkout(form({ plan: 'pro' }, () => json({ payment_id: 'pay2', status: 'paid', invoice_url: null })).event as never)).toEqual({ url: '/settings/plan?payment=pay2' });
	});

	it('says why paying couldn’t start, never opens a page that isn’t https, and asks for a plan', async () => {
		expect(await actions.checkout(form({ plan: 'pro' }, () => new Response('Payments aren\'t set up.', { status: 503 })).event as never)).toMatchObject({ status: 503, data: { message: 'Payments aren’t set up on this Nomi yet.' } });
		expect(await actions.checkout(form({ plan: 'pro' }, () => json({ payment_id: 'p', status: 'pending', invoice_url: 'javascript:alert(1)' })).event as never)).toMatchObject({ status: 502 });
		expect(await actions.checkout(form({}, () => json({})).event as never)).toMatchObject({ status: 400 });
		expect(await actions.checkout(form({ plan: 'pro', months: '-1' }, () => json({})).event as never)).toMatchObject({ status: 400 });
	});

	it('turns renewal on or off, and cancels a payment', async () => {
		const renewing = form({ on: 'false' }, () => json({ auto_renew: false }));
		expect(await actions.autoRenew(renewing.event as never)).toEqual({ autoRenew: false });
		expect(renewing.api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/billing/auto-renew', body: { auto_renew: false } });
		const cancelling = form({ id: 'pay1' }, () => json({ id: 'pay1', status: 'cancelled' }));
		expect(await actions.cancelPayment(cancelling.event as never)).toEqual({ cancelled: true });
		expect(cancelling.api.calls[0].url).toBe('http://api.test/api/billing/payments/pay1/cancel');
		expect(await actions.cancelPayment(form({ id: 'pay1' }, () => new Response('', { status: 409 })).event as never)).toMatchObject({ status: 409 });
	});
});
