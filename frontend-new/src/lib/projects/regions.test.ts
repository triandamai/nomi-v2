import { describe, expect, it } from 'vitest';
import { regionPlace } from './regions';

describe('a region', () => {
	it('is said by its city, and by its code where Nomi doesn’t know the city', () => {
		expect(regionPlace('asia-southeast2')).toBe('Jakarta');
		expect(regionPlace('asia-southeast1')).toBe('Singapore');
		expect(regionPlace('mars-north1')).toBeNull();
	});
});
