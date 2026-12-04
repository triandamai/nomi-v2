import { describe, expect, it } from 'vitest';
import { fmtDateTime } from './dates';

describe('fmtDateTime', () => {
	it('formats in Jakarta time, Indonesian style', () => expect(fmtDateTime('2026-12-04T07:05:00Z')).toBe('4 Des 2026 14.05'));
	it('is empty for nothing', () => expect(fmtDateTime(null)).toBe(''));
});
