import { describe, expect, it } from 'vitest';
import { findCategories } from './find-categories';

const labels = (words: string) => findCategories(words).map(({ group, label }) => `${group}: ${label}`);

describe('findCategories', () => {
	it('finds categories in every group by the start of a word', () => {
		expect(labels('cof')).toEqual(['topics: Coffee']);
		expect(labels('dash')).toContain('kind: Dashboard');
		expect(labels('dash')).toContain('topics: Tables and dashboards');
	});

	it('needs every word, in any order and any case', () => {
		expect(labels('LEADS colour')).toEqual(['styles: One colour leads']);
	});

	it('finds nothing without words, or for words that are no category', () => {
		expect(labels('  ')).toEqual([]);
		expect(labels('mojorogo')).toEqual([]);
	});

	it('gives every match, however many', () => {
		expect(findCategories('a').length).toBeGreaterThan(8);
	});
});
