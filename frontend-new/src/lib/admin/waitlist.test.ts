import { describe, expect, it } from 'vitest';
import { change, DEFAULT_RANGE, insightsOf, RANGES, ratio, weekly, type Summary } from './waitlist';

const base = {
	from: '2026-11-16',
	to: '2026-12-13',
	total: 12,
	by_status: [],
	by_source: [],
	by_business_type: [],
	by_locale: [],
	by_utm_source: [],
	visitors: 40,
	submits: 8,
	conversion: 0.2,
	playground_clicks: 3,
	days: [],
	settings: { status: 'open', closed_message: '', launch_date: '2027-02-07', updated_at: '2026-12-01T00:00:00Z' },
	beta: { beta: 'closed', staff_domains: ['nomi.build'], changed_at: '2026-12-01T00:00:00Z' },
} satisfies Summary;

describe('waitlist analytics', () => {
	it('offers week, four weeks, quarter and year, four weeks first', () => {
		expect(RANGES).toEqual([7, 28, 90, 365]);
		expect(DEFAULT_RANGE).toBe(28);
	});

	it('reads an older summary without the detail as empty detail, never as made-up numbers', () => {
		const old = insightsOf(base);
		expect(old.previous).toEqual({ visitors: 0, submits: 0, verified: 0, campaign: 0 });
		expect(old.funnel).toEqual({ visitors: 40, manifesto_clicks: 0, submitted: 8, verified: 0, joined: 0 });
		expect([old.landing_pages, old.referrers, old.utm_sources, old.utm_mediums, old.utm_campaigns, old.period_business_types]).toEqual([[], [], [], [], [], []]);
		expect(old.detailed).toBe(false);
		const full = insightsOf({ ...base, verified: 5, campaign: 2, pending: 4, previous: { visitors: 30, submits: 6, verified: 3, campaign: 1 }, funnel: { visitors: 40, manifesto_clicks: 12, submitted: 8, verified: 5, joined: 1 }, referrers: [{ key: 'instagram.com', visits: 20, signups: 5 }] });
		expect(full.detailed).toBe(true);
		expect(full.pending).toBe(4);
		expect(full.referrers[0].key).toBe('instagram.com');
	});

	it('says how signups moved against the period before', () => {
		expect(change(12, 10)).toEqual({ direction: 'up', percent: 20 });
		expect(change(7, 10)).toEqual({ direction: 'down', percent: 30 });
		expect(change(10, 10)).toEqual({ direction: 'same', percent: 0 });
		expect(change(4, 0)).toEqual({ direction: 'new', percent: 0 });
		expect(change(0, 0)).toEqual({ direction: 'same', percent: 0 });
	});

	it('divides safely', () => {
		expect(ratio(2, 8)).toBe(0.25);
		expect(ratio(3, 0)).toBe(0);
	});

	it('folds a year of days into weeks that start on the first day', () => {
		const days = Array.from({ length: 10 }, (_, i) => ({ date: `2026-12-${String(i + 1).padStart(2, '0')}`, visitors: 2, submits: 1 }));
		expect(weekly(days)).toEqual([
			{ date: '2026-12-01', visitors: 14, submits: 7 },
			{ date: '2026-12-08', visitors: 6, submits: 3 },
		]);
	});
});
