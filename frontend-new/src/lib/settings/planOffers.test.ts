import { describe, expect, it } from 'vitest';
import type { PlanOffer } from '$lib/adapters/api';
import { planIncludes, planPrice } from './planOffers';

const pro: PlanOffer = {
	id: 'pro',
	slug: 'pro',
	name: 'Pro',
	description: '',
	monthly_tokens: 1_600_000,
	price_label: 'Rp 249.000 / month',
	price_idr: 249_000,
	features: ['The whole crew'],
	card_tone: 'dusk',
	promo_label: null,
	promo_price_label: null,
	promo_price_idr: null,
	promo_ends_at: null,
	is_default: false,
	is_active: true,
	sort_order: 2,
	max_projects: 15,
	max_org_members: 5,
	max_custom_crew: 5,
	max_storage_mb: 2048,
	custom_domain: true,
};
const month = { id: '1', months: 1, discount_percent: 0 };
const year = { id: '12', months: 12, discount_percent: 20 };

describe('plan cards', () => {
	it('lists what admin set on the plan', () => {
		expect(planIncludes(pro).map((line) => line.text)).toEqual(['1.6M tokens a month', '15 projects', '2 GB of storage', '5 people per workspace', '5 crew of your own', 'Your own domain', 'The whole crew']);
	});

	it('says how many pictures a month come with a plan, right after its tokens', () => {
		const lines = (monthly_pictures?: number) => planIncludes({ ...pro, monthly_pictures }).map((line) => line.text);
		expect(lines(100).slice(0, 3)).toEqual(['1.6M tokens a month', '100 AI pictures a month', '15 projects']);
		expect(lines(1)).toContain('1 AI picture a month');
		for (const none of [lines(0), lines()]) expect(none.join()).not.toContain('picture');
	});

	it('leaves out what a small plan doesn’t have, and says what has no limit', () => {
		const repeated = { ...pro, features: ['The whole crew', 'The whole crew'] };
		expect(planIncludes(repeated).map((line) => line.key)).toContain('0:The whole crew');
		expect(planIncludes(repeated).map((line) => line.key)).toContain('1:The whole crew');
		const free = { ...pro, features: [], max_projects: 1, max_org_members: 1, max_custom_crew: 0, max_storage_mb: 100, custom_domain: false };
		expect(planIncludes(free).map((line) => line.text)).toEqual(['1.6M tokens a month', '1 project', '100 MB of storage']);
		const max = { ...pro, features: [], max_projects: null, max_org_members: null, max_custom_crew: null, max_storage_mb: null };
		expect(planIncludes(max).map((line) => line.text)).toEqual(['1.6M tokens a month', 'Unlimited projects', 'Unlimited people', 'Unlimited crew of your own', 'Your own domain']);
	});

	it('prices a month, a year and a promo the way the payment does', () => {
		expect(planPrice(pro, month)).toEqual({ month: 249_000, before: null, total: 249_000 });
		expect(planPrice(pro, year)).toEqual({ month: 199_200, before: 249_000, total: 2_390_400 });
		expect(planPrice({ ...pro, promo_price_idr: 199_000 }, month)).toEqual({ month: 199_000, before: 249_000, total: 199_000 });
		expect(planPrice({ ...pro, price_idr: null }, month)).toBeNull();
	});
});
