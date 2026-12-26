import { describe, expect, it } from 'vitest';
import { bySection, docHref, docsLang, type DocListed } from './docs';

const article = (slug: string, section: string): DocListed => ({ slug, section, title: slug, language: 'en', excerpt: '' });

describe('documentation', () => {
	it('groups articles by section in the order they come', () => {
		expect(bySection([article('a', 'Build'), article('b', 'Plan'), article('c', 'Build')]).map((one) => [one.name, one.articles.map((each) => each.slug)])).toEqual([
			['Build', ['a', 'c']],
			['Plan', ['b']],
		]);
	});

	it('keeps the language and the search in its links', () => {
		expect(docHref(null, 'id')).toBe('/docs?lang=id');
		expect(docHref('publish', 'en', 'how to')).toBe('/docs/publish?lang=en&q=how+to');
	});

	it('reads the language asked for, or the reader’s own', () => {
		expect(docsLang('id', 'en')).toBe('id');
		expect(docsLang('fr', 'en')).toBe('en');
	});
});
