import { describe, expect, it } from 'vitest';
import { daysUntil, launchDateLabel } from './launch';

describe('the launch date', () => {
	it('reads the way each language writes it', () => {
		expect(launchDateLabel('2027-02-07', 'id')).toBe('7 Feb 2027');
		expect(launchDateLabel('2027-02-07', 'en')).toBe('7 Feb 2027');
		expect(launchDateLabel('2026-08-17', 'id')).toBe('17 Agu 2026');
	});

	it('counts whole days in Jakarta, never below zero', () => {
		expect(daysUntil('2027-02-07', new Date('2026-12-11T05:00:00Z'))).toBe(58);
		expect(daysUntil('2027-02-07', new Date('2027-02-06T17:30:00Z'))).toBe(0);
		expect(daysUntil('2027-02-07', new Date('2027-02-06T16:30:00Z'))).toBe(1);
		expect(daysUntil('2027-02-07', new Date('2027-03-01T00:00:00Z'))).toBe(0);
	});
});
