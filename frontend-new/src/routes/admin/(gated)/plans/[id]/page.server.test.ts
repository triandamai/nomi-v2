import { describe, expect, it, vi } from 'vitest';
import { fakeBackend, fakeEvent, json, thrown, type BackendCall } from '$lib/server/testing/fakeEvent';
import type { Plan } from '$lib/admin/api';
import { planFromForm, planToInput } from '$lib/admin/plans';

vi.mock('$env/dynamic/private', () => ({ env: { API_URL: 'http://api.test' } }));

const { load, actions } = await import('./+page.server');

const plan = { id: 'p1', slug: 'pro', name: 'Pro', subscribers: 3, all_models: false, model_ids: ['m1'] };
const models = [
	{ id: 'm1', label: 'Gemini Flash', provider: 'gemini', enabled: true },
	{ id: 'm2', label: 'Claude Sonnet', provider: 'anthropic', enabled: true },
];
const form = {
	name: ' Pro ',
	slug: 'pro',
	description: 'For a busy warung',
	monthly_tokens: '5 000 000',
	monthly_pictures: '100',
	price_label: 'Rp 99.000 / month',
	price_idr: '',
	features: 'Everything in Free\n\nPriority answers\n',
	card_tone: 'ember',
	promo_label: '',
	promo_price_label: '',
	promo_price_idr: '',
	promo_ends_at: '',
	is_active: 'on',
	sort_order: '2',
	max_projects: '15',
	max_orgs: '3',
	max_org_members: '10',
	max_custom_crew: '5',
	max_storage_mb: '2048',
	custom_domain: 'on',
	sandbox_size: 'default',
	all_models: 'on',
};

function event(id: string, options: { form?: Record<string, string>; answer?: (call: BackendCall) => Response } = {}) {
	const api = fakeBackend(options.answer ?? ((call) => (call.url.endsWith('/models') ? json(models) : json([plan]))));
	return { api, event: fakeEvent({ url: `http://localhost/admin/plans/${id}`, params: { id }, form: options.form, fetch: api.fetch, locals: { accessToken: 't' } }) as never };
}

describe('a plan', () => {
	it('opens a new plan empty with models, and an existing one from the list (there is no single-plan endpoint)', async () => {
		expect(await load(event('new').event)).toMatchObject({ plan: null, models });
		const existing = event('p1');
		expect(await load(existing.event)).toMatchObject({ title: 'Pro', plan: { ok: true, data: plan }, models });
		expect(existing.api.calls.map((c) => c.url)).toEqual(['http://api.test/api/admin/plans', 'http://api.test/api/admin/settings/llm/models']);
		await expect(load(event('nope').event)).rejects.toMatchObject({ status: 404 });

		// If the caller cannot read models (e.g. plans-only admin), the page still opens with an empty list.
		const noModels = event('p1', { answer: (call) => (call.url.endsWith('/models') ? json({ error: 'forbidden' }, 403) : json([plan])) });
		expect(await load(noModels.event)).toMatchObject({ plan: { ok: true, data: plan }, models: [] });
	});

	it('creates a plan from the form, features one per line', async () => {
		const { api, event: saving } = event('new', { form: { ...form, price_idr: '99.000' }, answer: () => json({ id: 'p9' }, 201) });
		expect(await thrown(() => actions.save(saving))).toMatchObject({ status: 303, location: '/admin/plans/p9' });
		expect(api.calls[0]).toMatchObject({
			method: 'POST',
			url: 'http://api.test/api/admin/plans',
			body: {
				slug: 'pro',
				name: 'Pro',
				description: 'For a busy warung',
				monthly_tokens: 5_000_000,
				monthly_pictures: 100,
				price_label: 'Rp 99.000 / month',
				price_idr: 99_000,
				features: ['Everything in Free', 'Priority answers'],
				card_tone: 'ember',
				promo_label: null,
				promo_price_label: null,
				promo_price_idr: null,
				promo_ends_at: null,
				is_active: true,
				sort_order: 2,
				max_projects: 15,
				max_orgs: 3,
				max_org_members: 10,
				max_custom_crew: 5,
				max_storage_mb: 2048,
				custom_domain: true,
				sandbox_size: 'default',
				all_models: true,
				model_ids: [],
			},
		});
	});

	it('saves an existing plan, hidden and with a promotion until a day, restricted to selected models', async () => {
		const { api, event: saving } = event('p1', {
			form: {
				...form,
				is_active: '',
				price_idr: '',
				promo_label: 'Ramadan',
				promo_price_label: 'Rp 49.000',
				promo_price_idr: '49 000',
				promo_ends_at: '2026-12-31',
				max_projects: '',
				max_storage_mb: '500',
				custom_domain: '',
				sandbox_size: 'small',
				all_models: '',
				model_ids: 'm1',
			},
			answer: () => json(plan),
		});
		expect(await actions.save(saving)).toMatchObject({ action: 'save', ok: true });
		expect(api.calls[0]).toMatchObject({ method: 'PUT', url: 'http://api.test/api/admin/plans/p1' });
		expect(api.calls[0].body).toMatchObject({
			is_active: false,
			price_idr: null,
			promo_label: 'Ramadan',
			promo_price_label: 'Rp 49.000',
			promo_price_idr: 49_000,
			promo_ends_at: '2026-12-31T23:59:59.000Z',
			max_projects: null,
			max_storage_mb: 500,
			custom_domain: false,
			sandbox_size: 'small',
			all_models: false,
			model_ids: ['m1'],
		});

		// Multiple model_ids values are deduplicated and cleared when all_models is turned back on.
		const multi = new FormData();
		for (const [k, v] of Object.entries({ ...form, all_models: '' })) multi.set(k, v);
		multi.append('model_ids', 'm1');
		multi.append('model_ids', 'm2');
		multi.append('model_ids', 'm1');
		const restricted = planFromForm(multi);
		expect(restricted).toMatchObject({ ok: true, input: { all_models: false, model_ids: ['m1', 'm2'] } });

		multi.set('all_models', 'on');
		const all = planFromForm(multi);
		expect(all).toMatchObject({ ok: true, input: { all_models: true, model_ids: [] } });
	});

	it('refuses what the backend would, before sending', async () => {
		for (const wrong of [
			{ name: '' },
			{ slug: 'Pro Plan' },
			{ monthly_tokens: '0' },
			{ monthly_tokens: 'many' },
			{ monthly_pictures: '' },
			{ monthly_pictures: '-1' },
			{ monthly_pictures: 'many' },
			{ monthly_pictures: '2.5' },
			{ monthly_pictures: '2,5' },
			{ price_idr: '0' },
			{ price_idr: '-1000' },
			{ promo_price_idr: '-1' },
			{ card_tone: 'neon' },
			{ promo_ends_at: 'soon' },
			{ sort_order: 'first' },
			{ max_projects: '-1' },
			{ max_storage_mb: 'abc' },
			{ sandbox_size: 'huge' },
		]) {
			const { api, event: saving } = event('p1', { form: { ...form, ...wrong } });
			expect(await actions.save(saving)).toMatchObject({ status: 400, data: { action: 'save', ok: false } });
			expect(api.calls).toEqual([]);
		}
	});

	it('can leave pictures out of a plan, and says how the number is written', async () => {
		const { api, event: saving } = event('p1', { form: { ...form, monthly_pictures: '0' }, answer: () => json(plan) });
		expect(await actions.save(saving)).toMatchObject({ ok: true });
		expect(api.calls[0].body).toMatchObject({ monthly_pictures: 0 });
		const written = event('p1', { form: { ...form, monthly_pictures: '1.000' }, answer: () => json(plan) });
		await actions.save(written.event);
		expect(written.api.calls[0].body).toMatchObject({ monthly_pictures: 1000 });
		const { event: empty } = event('p1', { form: { ...form, monthly_pictures: '' } });
		expect(await actions.save(empty)).toMatchObject({ data: { problem: { message: 'Pictures a month is a whole number. 0 means none.' } } });
	});

	it('keeps the pictures when a plan is only switched on or off', () => {
		const pro = { ...plan, monthly_pictures: 100 } as unknown as Plan;
		expect(planToInput(pro, { is_active: false })).toMatchObject({ monthly_pictures: 100, is_active: false });
	});

	it('gives each kind of work the model picked for it, and the default where none is', async () => {
		const jobs = { job_chat: 'm1', job_files: '', job_coding: 'm2', job_design: '', job_design_pictures: '', job_make_pictures: 'meta/muse-image-2' };
		const { api, event: saving } = event('p1', { form: { ...form, ...jobs }, answer: () => json(plan) });
		expect(await actions.save(saving)).toMatchObject({ ok: true });
		const models = { chat: 'm1', files: null, coding: 'm2', design: null, design_pictures: null, make_pictures: 'meta/muse-image-2' };
		expect(api.calls[0].body).toMatchObject({ models });
		expect(planToInput({ ...plan, models } as unknown as Plan, { is_active: false })).toMatchObject({ models });

		const older = event('p1', { form, answer: () => json(plan) });
		await actions.save(older.event);
		expect(older.api.calls[0].body).not.toHaveProperty('models');
	});

	it('deletes a plan and goes back to the list, or says why it can’t', async () => {
		const gone = event('p1', { answer: () => new Response(null, { status: 204 }) });
		expect(await thrown(() => actions.delete(gone.event))).toMatchObject({ status: 303, location: '/admin/plans' });
		expect(gone.api.calls[0]).toMatchObject({ method: 'DELETE', url: 'http://api.test/api/admin/plans/p1' });

		const used = event('p1', { answer: () => json({ error: 'people are or were on this plan; hide it instead' }, 409) });
		expect(await actions.delete(used.event)).toMatchObject({ status: 409, data: { problem: { message: 'people are or were on this plan; hide it instead' } } });
	});
});
