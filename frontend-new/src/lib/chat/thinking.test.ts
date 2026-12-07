import { describe, expect, it } from 'vitest';
import { wordCount, workingFor } from './thinking';

describe('wordCount', () => {
	it('counts the words an agent has thought, across lines and paragraphs', () => {
		expect(wordCount('')).toBe(0);
		expect(wordCount('   ')).toBe(0);
		expect(wordCount('Looking at October.\n\nFood is up — Rp 2,1 jt.')).toBe(9);
	});
});

describe('workingFor', () => {
	it('says seconds under a minute, then minutes and seconds', () => {
		expect(workingFor(0)).toBe('0s');
		expect(workingFor(20_400)).toBe('20s');
		expect(workingFor(65_000)).toBe('1m 5s');
		expect(workingFor(-500)).toBe('0s');
	});
});
