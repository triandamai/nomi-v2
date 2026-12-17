import { beforeEach, describe, expect, it, vi } from 'vitest';

const env: Record<string, string | undefined> = {};
vi.mock('$env/dynamic/private', () => ({ env }));

const { dailyVisitorId } = await import('./visitor');

const monday = new Date('2027-02-08T03:00:00Z');
const tuesday = new Date('2027-02-09T03:00:00Z');
const chrome = 'Mozilla/5.0 (Linux; Android 14) Chrome/131.0';

describe('daily visitor id', () => {
	beforeEach(() => {
		env.ANALYTICS_VISITOR_SECRET = 'a-long-random-secret';
	});

	it('is the same for one address and browser all day, and never shows the address', () => {
		const id = dailyVisitorId('36.71.4.10', chrome, monday);
		expect(id).toMatch(/^[0-9a-f]{64}$/);
		expect(dailyVisitorId('36.71.4.10', chrome, new Date('2027-02-08T22:59:00Z'))).toBe(id);
		expect(id).not.toContain('36.71');
	});

	it('changes the next day, so a visitor cannot be followed across days', () => {
		expect(dailyVisitorId('36.71.4.10', chrome, tuesday)).not.toBe(dailyVisitorId('36.71.4.10', chrome, monday));
	});

	it('tells apart another address or another browser', () => {
		const id = dailyVisitorId('36.71.4.10', chrome, monday);
		expect(dailyVisitorId('36.71.4.11', chrome, monday)).not.toBe(id);
		expect(dailyVisitorId('36.71.4.10', 'Mozilla/5.0 (iPhone) Safari/604.1', monday)).not.toBe(id);
	});

	it('depends on the server secret, so the id cannot be rebuilt from an address', () => {
		const id = dailyVisitorId('36.71.4.10', chrome, monday);
		env.ANALYTICS_VISITOR_SECRET = 'another-secret';
		expect(dailyVisitorId('36.71.4.10', chrome, monday)).not.toBe(id);
	});

	it('keeps one secret for the life of the server when none is set', () => {
		env.ANALYTICS_VISITOR_SECRET = undefined;
		expect(dailyVisitorId('36.71.4.10', chrome, monday)).toBe(dailyVisitorId('36.71.4.10', chrome, monday));
	});
});
