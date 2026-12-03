import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

describe('plans', () => {
	it('lists the plans with who is on each', async () => {
		const api = fakeBackend(() => json([{ id: 'p1', name: 'Free', subscribers: 12 }]));
		expect(await load(fakeEvent({ fetch: api.fetch, locals: { accessToken: 't' } }) as never)).toEqual({ plans: { ok: true, data: [{ id: 'p1', name: 'Free', subscribers: 12 }] } });
		expect(api.calls[0].url).toBe('http://api.test/api/admin/plans');
	});

	it('makes a plan the default for new people', async () => {
		const api = fakeBackend(() => new Response(null, { status: 204 }));
		const result = await actions.makeDefault(fakeEvent({ form: { id: 'p2' }, fetch: api.fetch, locals: { accessToken: 't' } }) as never);
		expect(result).toMatchObject({ action: 'makeDefault', ok: true });
		expect(api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/admin/plans/p2/default' });
	});

	it('enables and disables a plan while keeping its price and limits intact', async () => {
		const plans = [
			{
				id: 'p1',
				slug: 'free',
				name: 'Free',
				description: '',
				monthly_tokens: 500_000,
				price_label: 'Free',
				price_idr: null,
				features: [],
				card_tone: 'slate',
				promo_label: null,
				promo_price_label: null,
				promo_price_idr: null,
				promo_ends_at: null,
				is_default: true,
				is_active: true,
				sort_order: 0,
				subscribers: 12,
			},
			{
				id: 'p2',
				slug: 'pro',
				name: 'Pro',
				description: 'For a busy warung',
				monthly_tokens: 5_000_000,
				price_label: 'Rp 99.000 / month',
				price_idr: 99_000,
				features: ['Priority answers'],
				card_tone: 'ember',
				promo_label: null,
				promo_price_label: null,
				promo_price_idr: null,
				promo_ends_at: null,
				is_default: false,
				is_active: false,
				sort_order: 1,
				max_projects: 10,
				subscribers: 3,
			},
		];

		const enableApi = fakeBackend((call) => (call.method === 'GET' ? json(plans) : json({ ...plans[1], is_active: true })));
		const enabled = await actions.enable(fakeEvent({ form: { id: 'p2', is_active: 'on' }, fetch: enableApi.fetch, locals: { accessToken: 't' } }) as never);
		expect(enabled).toMatchObject({ action: 'enable', ok: true });
		expect(enableApi.calls[1]).toMatchObject({
			method: 'PUT',
			url: 'http://api.test/api/admin/plans/p2',
			body: { slug: 'pro', price_idr: 99_000, is_active: true, max_projects: 10 },
		});

		const disableDefaultApi = fakeBackend(() => json(plans));
		const refused = await actions.enable(fakeEvent({ form: { id: 'p1', is_active: '' }, fetch: disableDefaultApi.fetch, locals: { accessToken: 't' } }) as never);
		expect(refused).toMatchObject({ status: 400, data: { action: 'enable', ok: false } });
		expect(disableDefaultApi.calls).toHaveLength(1);
	});
});
