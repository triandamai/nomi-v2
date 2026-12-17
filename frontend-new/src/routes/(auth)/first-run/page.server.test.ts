import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown, type BackendCall } from '$lib/server/testing/fakeEvent';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { actions, load } = await import('./+page.server');

const signedIn = { locals: { accessToken: 'a1' } };

type Backend = { onboarding?: unknown; legal?: unknown; profile?: unknown; orgs?: unknown; plan?: unknown; plans?: unknown; terms?: unknown; memory?: unknown; checkout?: unknown };

const open = (step: number, answers: Record<string, unknown> = {}) => ({ needed: true, step, skipped: false, answers: { role: null, business_type: null, team_size: null, heard_from: null, heard_from_other: null, ...answers } });
const legalOwed = { outdated: true, documents: [{ document: 'terms', current_version: '1.2', accepted_version: null }, { document: 'privacy', current_version: '1.1', accepted_version: null }] };
const legalDone = { outdated: false, documents: [{ document: 'terms', current_version: '1.2', accepted_version: '1.2' }, { document: 'privacy', current_version: '1.1', accepted_version: '1.1' }] };

const plan = (over: Record<string, unknown>) => ({
	description: '',
	monthly_tokens: 0,
	features: [],
	card_tone: '',
	promo_label: null,
	promo_price_label: null,
	promo_ends_at: null,
	is_default: false,
	is_active: true,
	price_idr: null,
	promo_price_idr: null,
	...over,
});
const plans = (over: Record<string, unknown> = {}) => ({
	plans: [
		plan({ id: 'p-free', slug: 'free', name: 'Gratis', price_label: 'Gratis', is_default: true, sort_order: 0 }),
		plan({ id: 'p-starter', slug: 'starter', name: 'Starter', price_label: 'Rp99.000/bulan', price_idr: 99000, features: ['30 build sebulan', 'Domain sendiri', 'Ekspor kapan saja', 'Dukungan email'], sort_order: 1 }),
		plan({ id: 'p-pro', slug: 'pro', name: 'Pro', price_label: 'Segera hadir', sort_order: 2 }),
	],
	current_plan_id: 'p-free',
	monthly_tokens: 0,
	custom_quota: false,
	override_until: null,
	checkout_available: true,
	...over,
});

function backend(state: Backend) {
	return fakeBackend((call: BackendCall) => {
		const path = call.url.replace('http://api.test', '');
		if (path === '/api/onboarding' && call.method === 'GET') return state.onboarding ? json(state.onboarding) : json({ error: 'internal' }, 500);
		if (path === '/api/onboarding') {
			const { step = 1, ...answers } = (call.body as Record<string, unknown>) ?? {};
			return json(open(step as number, answers));
		}
		if (path === '/api/onboarding/complete') return json({ ...open(5), needed: false });
		if (path === '/api/legal/status') return json(state.legal ?? legalDone);
		if (path === '/api/legal/accept') return json({});
		if (path === '/api/profile') return json(state.profile ?? { display_name: 'Budi Santoso', email: 'budi@warungkopi.id' });
		if (path === '/api/orgs') return json(state.orgs ?? [{ id: 'org-1', name: 'Budi’s space' }]);
		if (path.startsWith('/api/orgs/')) return json({});
		if (path === '/api/me/plan') return json(state.plan ?? { plan: { name: 'Gratis' }, builds: { left: 5 } });
		if (path === '/api/memory/profile') return json(state.memory ?? { text: '' });
		if (path === '/api/plans') return json(state.plans ?? plans());
		if (path === '/api/billing/terms') return json(state.terms ?? [{ id: 't1', months: 1, discount_percent: 0, label: '1 month', is_active: true, sort_order: 0 }, { id: 't12', months: 12, discount_percent: 20, label: '12 months', is_active: true, sort_order: 2 }]);
		if (path === '/api/billing/checkout') return state.checkout === 'refused' ? json({ error: 'payments_not_configured' }, 503) : json({ payment_id: 'pay-12', status: 'pending', invoice_url: 'https://pay.example/inv-12' });
		if (path.endsWith('/checkout')) return state.checkout === 'refused' ? json({ error: 'payments_not_configured' }, 503) : json({ url: 'https://pay.example/inv-1' });
		return json({}, 404);
	});
}

const page = (url: string, state: Backend) => fakeEvent({ url, fetch: backend(state).fetch, ...signedIn });

describe('onboarding: which step', () => {
	it('needs a sign-in, and comes back here after it', async () => {
		const event = fakeEvent({ url: 'http://localhost/first-run?redirect_to=%2Finvite%2FXk29' });
		expect(await thrown(() => load(event as never))).toMatchObject({ status: 303, location: '/sign-in?redirect_to=%2Ffirst-run%3Fredirect_to%3D%252Finvite%252FXk29' });
	});

	it('lets through anyone with no onboarding, or when the backend cannot say', async () => {
		expect(await thrown(() => load(page('http://localhost/first-run?redirect_to=%2Fchats', { onboarding: { ...open(5), needed: false } }) as never))).toMatchObject({ status: 303, location: '/chats' });
		expect(await thrown(() => load(page('http://localhost/first-run', {}) as never))).toMatchObject({ status: 303, location: '/' });
	});

	it('starts with the terms when they are owed, as step 1 of 5, in the onboarding layout', async () => {
		const data = (await load(page('http://localhost/first-run', { onboarding: open(1), legal: legalOwed }) as never)) as Record<string, unknown>;
		expect(data).toMatchObject({ layout: 'onboarding', step: 'consent', index: 0, total: 5, back: null, documents: { terms: '1.2', privacy: '1.1' } });
	});

	it('skips the terms already agreed to, so the name is step 1 of 4', async () => {
		const data = (await load(page('http://localhost/first-run', { onboarding: open(1), legal: legalDone }) as never)) as Record<string, unknown>;
		expect(data).toMatchObject({ step: 'name', index: 0, total: 4, name: 'Budi Santoso' });
	});

	it('resumes at the saved step with its answers, and can go back but not ahead', async () => {
		const saved = (await load(page('http://localhost/first-run', { onboarding: open(4, { role: 'founder' }) }) as never)) as Record<string, unknown>;
		expect(saved).toMatchObject({ step: 'business', index: 2, back: '/first-run?step=role', workspace: 'Budi’s space', answers: { role: 'founder' } });
		const earlier = (await load(page('http://localhost/first-run?step=name', { onboarding: open(4) }) as never)) as Record<string, unknown>;
		expect(earlier).toMatchObject({ step: 'name' });
		const ahead = (await load(page('http://localhost/first-run?step=heard', { onboarding: open(3) }) as never)) as Record<string, unknown>;
		expect(ahead).toMatchObject({ step: 'role' });
	});

	it('finishes with the next plan from Admin to upgrade to, and the plan line', async () => {
		const data = (await load(page('http://localhost/first-run?step=finish', { onboarding: open(5) }) as never)) as Record<string, unknown>;
		expect(data).toMatchObject({
			step: 'finish',
			currentPlan: { name: 'Gratis', price: 'Gratis' },
			offer: { id: 'p-starter', name: 'Starter', price: 'Rp99.000/bulan', priceIdr: 99000, features: ['30 build sebulan', 'Domain sendiri', 'Ekspor kapan saja', 'Dukungan email'] },
			upgrades: [{ id: 'p-starter', name: 'Starter', price: 'Rp99.000/bulan', priceIdr: 99000 }],
			annualTerm: { months: 12, discountPercent: 20 },
			planLine: 'Gratis: 5 builds left this month. No credit card needed.',
		});
	});

	it('offers nothing when no higher plan can be bought, or when joining an invite', async () => {
		const unpriced = (await load(page('http://localhost/first-run?step=finish', { onboarding: open(5), plans: plans({ checkout_available: false }) }) as never)) as Record<string, unknown>;
		expect(unpriced).toMatchObject({ offer: null, upgrades: [] });
		const invited = (await load(page('http://localhost/first-run?step=finish&redirect_to=%2Finvite%2FXk29', { onboarding: open(5) }) as never)) as Record<string, unknown>;
		expect(invited).toMatchObject({ offer: null, upgrades: [], invite: true, redirectTo: '/invite/Xk29' });
	});
});

describe('onboarding: saving each step', () => {
	const post = (action: keyof typeof actions, form: Record<string, string>, state: Backend = {}, url = 'http://localhost/first-run') => {
		const api = backend(state);
		return { api, run: () => actions[action](fakeEvent({ url, form, fetch: api.fetch, ...signedIn }) as never) };
	};
	const sent = (api: ReturnType<typeof backend>, path: string, method = 'PUT') => api.calls.filter((c) => c.url === `http://api.test${path}` && c.method === method).map((c) => c.body);

	it('wants the box ticked, then agrees and moves to the name', async () => {
		expect(await post('consent', {}).run()).toMatchObject({ status: 400, data: { step: 'consent', fields: { agree: 'required' } } });
		const { api, run } = post('consent', { agree: 'on' });
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/first-run?step=name' });
		expect(sent(api, '/api/legal/accept', 'POST')).toHaveLength(1);
		expect(sent(api, '/api/onboarding')).toEqual([{ step: 2 }]);
	});

	it('needs the name, then saves it and keeps the invite in the link', async () => {
		expect(await post('name', { name: '  ' }).run()).toMatchObject({ status: 400, data: { fields: { name: 'required' } } });
		const { api, run } = post('name', { name: ' Budi ' }, {}, 'http://localhost/first-run?redirect_to=%2Finvite%2FXk29');
		expect(await thrown(run)).toMatchObject({ status: 303, location: '/first-run?step=role&redirect_to=%2Finvite%2FXk29' });
		expect(sent(api, '/api/profile')).toEqual([{ display_name: 'Budi' }]);
		expect(sent(api, '/api/onboarding')).toEqual([{ step: 3 }]);
	});

	it('saves the role, or moves on without one when skipped or unknown', async () => {
		const picked = post('role', { role: 'business_owner' });
		expect(await thrown(picked.run)).toMatchObject({ location: '/first-run?step=business' });
		expect(sent(picked.api, '/api/onboarding')).toEqual([{ role: 'business_owner', step: 4 }]);
		const skipped = post('role', { role: 'founder', skip: '1' });
		await thrown(skipped.run);
		expect(sent(skipped.api, '/api/onboarding')).toEqual([{ step: 4 }]);
		const unknown = post('role', { role: 'astronaut' });
		await thrown(unknown.run);
		expect(sent(unknown.api, '/api/onboarding')).toEqual([{ step: 4 }]);
	});

	it('saves the business, renames the workspace and fills an empty memory', async () => {
		const { api, run } = post('business', { workspace: 'Kopi Budi', type: 'food_beverage', size: '6_10' });
		expect(await thrown(run)).toMatchObject({ location: '/first-run?step=heard' });
		expect(sent(api, '/api/onboarding')).toEqual([{ business_type: 'food_beverage', team_size: '6_10', step: 5 }]);
		expect(sent(api, '/api/orgs/org-1', 'PATCH')).toEqual([{ name: 'Kopi Budi' }]);
		expect(sent(api, '/api/memory/profile')).toEqual([{ text: 'Business name: Kopi Budi\nIndustry: Food and drink\nTeam size: 6–10 people' }]);
	});

	it('leaves memory the person already has, needs a workspace name unless joining an invite, and can be skipped', async () => {
		const kept = post('business', { workspace: 'Toko Roti Sari', type: 'retail' }, { memory: { text: 'Saya jualan roti.' } });
		await thrown(kept.run);
		expect(sent(kept.api, '/api/memory/profile')).toEqual([]);
		expect(await post('business', { workspace: '' }).run()).toMatchObject({ status: 400, data: { fields: { workspace: 'required' } } });
		const invited = post('business', { size: '1_5' }, {}, 'http://localhost/first-run?redirect_to=%2Finvite%2FXk29');
		expect(await thrown(invited.run)).toMatchObject({ status: 303 });
		expect(sent(invited.api, '/api/orgs/org-1', 'PATCH')).toEqual([]);
		const skipped = post('business', { workspace: '', skip: '1' });
		expect(await thrown(skipped.run)).toMatchObject({ location: '/first-run?step=heard' });
		expect(sent(skipped.api, '/api/onboarding')).toEqual([{ step: 5 }]);
	});

	it('takes where they heard of Nomi, or skips it, then finishes', async () => {
		const tapped = post('heard', { heard: 'tiktok' });
		expect(await thrown(tapped.run)).toMatchObject({ location: '/first-run?step=finish' });
		expect(sent(tapped.api, '/api/onboarding')).toEqual([{ heard_from: 'tiktok', step: 5 }]);
		const skipped = post('heard', { heard: 'tiktok', skip: '1' });
		expect(await thrown(skipped.run)).toMatchObject({ location: '/first-run?step=finish' });
		expect(sent(skipped.api, '/api/onboarding')).toEqual([{ step: 5 }]);
	});

	it('starts building on Home, or opens the invite instead', async () => {
		const start = post('start', {});
		expect(await thrown(start.run)).toMatchObject({ location: '/' });
		expect(sent(start.api, '/api/onboarding/complete', 'POST')).toEqual([{ skipped: false }]);
		const invite = post('start', {}, {}, 'http://localhost/first-run?redirect_to=%2Finvite%2FXk29');
		expect(await thrown(invite.run)).toMatchObject({ location: '/invite/Xk29' });
	});

	it('upgrades through the payment page, staying on the finish screen when it cannot open', async () => {
		const upgrade = post('upgrade', { plan: 'p-starter' });
		expect(await thrown(upgrade.run)).toMatchObject({ location: 'https://pay.example/inv-1' });
		expect(sent(upgrade.api, '/api/onboarding/complete', 'POST')).toEqual([{ skipped: false }]);
		const refused = post('upgrade', { plan: 'p-starter' }, { checkout: 'refused' });
		expect(await refused.run()).toMatchObject({ status: 503, data: { step: 'finish', failed: 'checkout' } });
		expect(sent(refused.api, '/api/onboarding/complete', 'POST')).toEqual([]);
		const annual = post('upgrade', { plan: 'p-starter', months: '12' });
		expect(await thrown(annual.run)).toMatchObject({ location: 'https://pay.example/inv-12' });
		expect(sent(annual.api, '/api/billing/checkout', 'POST')).toEqual([{ plan_id: 'p-starter', months: 12 }]);
	});

	it('says so when a step could not be saved, keeping what was typed', async () => {
		const failing = fakeBackend(() => json({ error: 'internal' }, 500));
		const result = await actions.name(fakeEvent({ url: 'http://localhost/first-run', form: { name: 'Budi' }, fetch: failing.fetch, ...signedIn }) as never);
		expect(result).toMatchObject({ status: 500, data: { step: 'name', failed: 'save', values: { name: 'Budi' } } });
	});
});
