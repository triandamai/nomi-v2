import { describe, expect, it } from 'vitest';
import { legalDate } from './dates';

describe('a legal date', () => {
	it('is written in the document’s language, on Jakarta’s calendar', () => {
		expect(legalDate('2027-01-01T00:00:00Z', 'id')).toBe('1 Januari 2027');
		expect(legalDate('2027-01-01T00:00:00Z', 'en')).toBe('1 January 2027');
		expect(legalDate('2026-12-31T20:00:00Z', 'id')).toBe('1 Januari 2027');
	});

	it('is nothing when there’s no date', () => {
		expect(legalDate(null, 'id')).toBeNull();
		expect(legalDate('not a date', 'en')).toBeNull();
	});
});
