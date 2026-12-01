import { describe, expect, it } from 'vitest';
import { addDays, weekStart, parseSlotTime } from './dates';
import { rotationOwner, rotationDates } from './rotation';
import { postState, statsDue, weekCounts, weekNeeds, engagementRate } from './schedule';
import type { Post, Settings } from './types';

const settings: Settings = {
	slots: [
		{ day: 'Tue', time: '17.00–20.00' },
		{ day: 'Thu', time: '17.00–20.00' },
		{ day: 'Sat', time: '09.00–12.00' },
		{ day: 'Sun', time: '11.00–14.00' },
	],
	anchor: '2026-11-30',
	rotation: [1, 2, 3, 4, 5, 6],
	targets: { reels: 3, x: 3, days: 3, dm: 10 },
	rotationFilledUntil: null,
	meetingUrl: null,
};

const post = (p: Partial<Post>): Post => ({
	id: 1, title: 'A post', account: 'personal', ownerId: 1, platform: 'Instagram', format: 'Reel', pillar: '',
	status: 'scheduled', date: '2026-12-02', time: '', driveUrl: '', postUrl: '', caption: '', refs: [],
	stats: null, statsAt: null, ideaId: null, createdBy: null, createdAt: '2026-12-01T00:00:00Z', updatedAt: '2026-12-01T00:00:00Z', ...p,
});

describe('dates', () => {
	it('starts weeks on Monday', () => {
		expect(weekStart('2026-12-01')).toBe('2026-11-30');
		expect(weekStart('2026-12-06')).toBe('2026-11-30');
		expect(weekStart('2026-12-07')).toBe('2026-12-07');
	});
	it('adds days across months and years', () => {
		expect(addDays('2026-12-30', 3)).toBe('2027-01-02');
		expect(addDays('2026-03-01', -1)).toBe('2026-02-28');
	});
	it('reads the start of a slot as HH:MM', () => {
		expect(parseSlotTime('17.00–20.00')).toBe('17:00');
		expect(parseSlotTime('9.30')).toBe('09:30');
		expect(parseSlotTime('')).toBe('');
	});
});

describe('@nomibuild rotation', () => {
	it('hands each slot to the next person in order, week after week', () => {
		const owners = ['2026-12-01', '2026-12-03', '2026-12-05', '2026-12-06', '2026-12-08', '2026-12-10', '2026-12-12'].map((d) => rotationOwner(settings, d));
		expect(owners).toEqual([1, 2, 3, 4, 5, 6, 1]);
	});
	it('works before the anchor week too', () => {
		expect(rotationOwner(settings, '2026-11-29')).toBe(6); // the Sunday before
	});
	it('has no owner on a day without a slot', () => {
		expect(rotationOwner(settings, '2026-12-02')).toBeNull();
	});
	it('lists the slot dates from a day on, for a number of weeks', () => {
		const dates = rotationDates(settings, '2026-12-04', 1);
		expect(dates.map((d) => d.date)).toEqual(['2026-12-05', '2026-12-06']);
		expect(dates[0]).toMatchObject({ ownerId: 3, time: '09:00' });
	});
});

describe('post state', () => {
	it('flags a scheduled post whose day has passed', () => {
		expect(postState(post({ date: '2026-11-30' }), '2026-12-01')).toBe('missed');
		expect(postState(post({ date: '2026-12-01' }), '2026-12-01')).toBe('scheduled');
		expect(postState(post({ status: 'posted', date: '2026-11-01' }), '2026-12-01')).toBe('posted');
	});
	it('asks for stats two days after posting', () => {
		expect(statsDue(post({ status: 'posted', date: '2026-11-29' }), '2026-12-01')).toBe(true);
		expect(statsDue(post({ status: 'posted', date: '2026-11-30' }), '2026-12-01')).toBe(false);
		expect(statsDue(post({ status: 'posted', date: '2026-11-20', stats: { views: 10 } }), '2026-12-01')).toBe(false);
	});
	it('computes engagement over views', () => {
		expect(engagementRate({ views: 1000, likes: 50, comments: 10, shares: 5, saves: 15 })).toBeCloseTo(0.08);
		expect(engagementRate({ views: 0, likes: 5 })).toBe(0);
	});
});

describe('founder weekly targets', () => {
	const posts = [
		post({ id: 1, platform: 'Instagram', date: '2026-12-01', status: 'posted' }),
		post({ id: 2, platform: 'TikTok', date: '2026-12-03' }),
		post({ id: 3, platform: 'X', format: 'Post', date: '2026-12-03' }),
		post({ id: 4, platform: 'X', format: 'Post', date: '2026-12-03', status: 'draft' }),
		post({ id: 5, platform: 'X', format: 'Post', date: '2026-12-03', ownerId: 2 }),
		post({ id: 6, platform: 'Instagram', date: '2026-12-03', account: 'nomi' }),
	];
	it('counts only that founder’s personal, non-draft posts in the week', () => {
		const c = weekCounts(posts, 1, '2026-11-30');
		expect(c.reels).toEqual({ done: 1, planned: 1 });
		expect(c.x).toEqual({ done: 0, planned: 1 });
		expect(c.days).toBe(2);
	});
	it('says how many posts are still missing', () => {
		expect(weekNeeds(posts, 1, '2026-11-30', settings.targets)).toBe(3); // 1 reel + 2 X
		expect(weekNeeds(posts, 3, '2026-11-30', settings.targets)).toBe(6);
	});
});
