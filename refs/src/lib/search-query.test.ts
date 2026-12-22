import { describe, expect, it } from 'vitest';
import { GROUP_KEYS, GROUPS } from './categories';
import { chosenCategories, readSearch, toggleCategory, UnknownCategoryError, withoutCategory } from './search-query';

const read = (query: string) => readSearch(new URLSearchParams(query));

describe('categories', () => {
	it.each(GROUP_KEYS)('%s has no repeated key and only plain keys', (group) => {
		const keys = GROUPS[group].options.map((option) => option.key);
		expect(new Set(keys).size).toBe(keys.length);
		for (const key of keys) expect(key).toMatch(/^[a-z0-9-]+$/);
	});
});

describe('readSearch', () => {
	it('reads several values in a group, the words, the page and the shuffle', () => {
		expect(read('kind=poster,layout&styles=stamp&q=%20batik%20solo%20&page=3&mix=a1b2')).toEqual({
			kind: ['poster', 'layout'],
			styles: ['stamp'],
			text: 'batik solo',
			page: 3,
			mix: 'a1b2',
			textCards: false,
		});
	});

	it('starts on page one when the page makes no sense', () => {
		for (const page of ['0', '-2', 'abc', '1.5', '99999999999']) expect(read(`page=${page}`).page).toBe(1);
	});

	it('names the allowed categories when one is unknown', () => {
		expect(() => read('kind=poster,billboard')).toThrow(UnknownCategoryError);
		expect(() => read('kind=billboard')).toThrow(/"billboard" is not a type.*website, app, dashboard, poster/i);
	});

	it('ignores empty and repeated values', () => {
		expect(read('kind=&styles=stamp,,stamp').kind).toBeUndefined();
		expect(read('kind=&styles=stamp,,stamp').styles).toEqual(['stamp']);
	});

	it('cuts very long words', () => {
		expect(read(`q=${'a'.repeat(500)}`).text).toHaveLength(100);
	});
});

describe('category links', () => {
	const params = new URLSearchParams('kind=poster&styles=stamp&q=solo&page=4&mix=a1');

	it('adds a category and goes back to page one', () => {
		expect(toggleCategory(params, 'styles', 'gradient')).toBe('?kind=poster&styles=stamp%2Cgradient&q=solo&mix=a1');
	});

	it('takes a category away when it was already chosen', () => {
		expect(toggleCategory(params, 'styles', 'stamp')).toBe('?kind=poster&q=solo&mix=a1');
	});

	it('clears a whole group', () => {
		expect(withoutCategory(params, 'kind')).toBe('?styles=stamp&q=solo&mix=a1');
	});

	it('lists what is chosen with its label', () => {
		expect(chosenCategories(read('kind=poster&moves=stepped-blocks'))).toEqual([
			{ group: 'kind', key: 'poster', label: 'Poster' },
			{ group: 'moves', key: 'stepped-blocks', label: 'Stepped blocks' },
		]);
	});
});
