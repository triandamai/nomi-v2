import { describe, expect, it } from 'vitest';
import { madeFacts } from './made';

describe('a presentation’s facts in the detail panel', () => {
	it('says its slides, its versions and which is approved, and that it has no files yet', () => {
		expect(madeFacts({ slides: 12, version: 4, versions: 4, approved: 4 })).toEqual({ size: '12 · 16:9 · speaker notes', versions: '4 · version 4 approved', files: 'none yet' });
		expect(madeFacts({ slides: 12, version: 4, versions: 4, approved: 3 }).versions).toBe('4 · version 4');
		expect(madeFacts({ slides: null, version: null, versions: 0, approved: null })).toEqual({ files: 'none yet' });
	});
});
