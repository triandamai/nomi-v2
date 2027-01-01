import { describe, expect, it } from 'vitest';
import { findLearnPages, learnHref, learnIdFromParam, learnTitle, learnTrail, learnTree, type LearnPageMeta } from './learn';

const page = (id: number, parentId: number | null, title: string, position = id): LearnPageMeta => ({ id, parentId, title, icon: 'page', position });
const pages = [page(3, 1, 'Cold Email', 2), page(1, null, 'Prompts'), page(2, 1, 'Landing Page Copy', 1), page(4, null, 'Guides', 0)];

describe('learn pages', () => {
	it('keeps links working after a rename because the id ends the address', () => {
		expect(learnHref({ id: 12, title: 'How to Get Your First $1k!' })).toBe('/learn/how-to-get-your-first-1k-12');
		expect(learnHref({ id: 12, title: '' })).toBe('/learn/12');
		expect(learnIdFromParam('an-older-title-12')).toBe(12);
		expect(learnIdFromParam('12')).toBe(12);
		expect(learnIdFromParam('no-number')).toBeNull();
		expect(learnIdFromParam('abc12')).toBeNull();
	});

	it('nests pages under their parent in position order', () => {
		const tree = learnTree(pages);
		expect(tree.map((n) => n.page.title)).toEqual(['Guides', 'Prompts']);
		expect(tree[1].children.map((n) => n.page.title)).toEqual(['Landing Page Copy', 'Cold Email']);
	});

	it('gives the path down to a page', () => {
		expect(learnTrail(pages, 2).map((p) => p.title)).toEqual(['Prompts', 'Landing Page Copy']);
		expect(learnTrail(pages, 99)).toEqual([]);
	});

	it('finds pages by every word, in any order', () => {
		expect(findLearnPages(pages, 'copy landing').map((p) => p.id)).toEqual([2]);
		expect(findLearnPages(pages, 'landing email')).toEqual([]);
	});

	it('names a page without a title', () => {
		expect(learnTitle({ title: '  ' })).toBe('Untitled');
	});
});
