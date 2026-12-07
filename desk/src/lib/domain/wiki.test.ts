import { describe, expect, it } from 'vitest';
import type { WikiPage } from './types';
import {
	WIKI_SPACES,
	filterWikiPages,
	prevNextPages,
	renderWikiExportMarkdown,
	searchWikiPages,
	slugifyWikiTitle,
	sortWikiPages,
} from './wiki';
import { WIKI_SEED_CHAPTERS } from './wiki-seed';

function toPages(): WikiPage[] {
	return WIKI_SEED_CHAPTERS.map((c, idx) => ({
		id: idx + 1,
		slug: c.slug,
		space: c.space,
		audience: c.audience,
		title: c.title,
		summary: c.summary,
		body: c.body,
		brainTab: c.brainTab,
		position: c.position,
		updatedBy: 1,
		updatedByName: 'Mario',
		createdAt: '2026-12-07T00:00:00.000Z',
		updatedAt: '2026-12-07T00:00:00.000Z',
	}));
}

describe('wiki seed chapters and helpers', () => {
	it('ships 11 verified chapters across 4 spaces with zero placeholders', () => {
		expect(WIKI_SPACES).toHaveLength(4);
		expect(WIKI_SEED_CHAPTERS).toHaveLength(11);

		const slugs = new Set<string>();
		const forbidden = [/lorem ipsum/i, /\bTBD\b/, /\bTODO\b(?!\.md)/, /\[LOKASI/i, /\[KEPUTUSAN/i, /coming soon/i, /insert here/i];
		for (const chapter of WIKI_SEED_CHAPTERS) {
			expect(slugs.has(chapter.slug)).toBe(false);
			slugs.add(chapter.slug);
			expect(chapter.body.length).toBeGreaterThan(200);
			for (const pattern of forbidden) {
				expect(chapter.title).not.toMatch(pattern);
				expect(chapter.summary).not.toMatch(pattern);
				expect(chapter.body).not.toMatch(pattern);
			}
		}
	});

	it('filters non-technical vs technical tracks and searches full text', () => {
		const pages = sortWikiPages(toPages());
		const nonTech = filterWikiPages(pages, 'non-technical');
		const tech = filterWikiPages(pages, 'technical');

		expect(nonTech.every((p) => p.audience !== 'technical')).toBe(true);
		expect(tech.every((p) => p.audience !== 'non-technical')).toBe(true);
		expect(nonTech.some((p) => p.slug === 'meet-the-crew')).toBe(true);
		expect(nonTech.some((p) => p.slug === 'system-architecture')).toBe(false);
		expect(tech.some((p) => p.slug === 'system-architecture')).toBe(true);

		expect(searchWikiPages(pages, 'nomi-render').map((p) => p.slug)).toEqual(['system-architecture']);
		expect(searchWikiPages(pages, 'Xendit', 'non-technical').map((p) => p.slug)).toContain('legal-privacy-and-compliance');
	});

	it('computes prev/next neighbors and exports full Markdown', () => {
		const pages = sortWikiPages(toPages());
		const first = prevNextPages(pages, pages[0].slug);
		expect(first.prev).toBeNull();
		expect(first.next?.slug).toBe(pages[1].slug);

		const last = prevNextPages(pages, pages[pages.length - 1].slug);
		expect(last.prev?.slug).toBe(pages[pages.length - 2].slug);
		expect(last.next).toBeNull();

		const md = renderWikiExportMarkdown(pages, 'https://portal.nomi.build/');
		expect(md).toContain('# Nomi Team Wiki — Complete Handbook');
		expect(md).toContain('URL: https://portal.nomi.build/wiki/welcome-to-nomi');
		expect(md).toContain('URL: https://portal.nomi.build/wiki/working-with-ai-agents');
		expect(slugifyWikiTitle('Brand Voice, Copy & Stealth Rules!')).toBe('brand-voice-copy-stealth-rules');
	});
});
