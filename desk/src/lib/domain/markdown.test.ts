import { describe, expect, it } from 'vitest';
import { isSafeHref, parseInlines, parseMarkdown } from './markdown';

describe('markdown parser and XSS guard', () => {
	it('accepts safe links and rejects javascript/data/protocol-relative URIs', () => {
		expect(isSafeHref('https://portal.nomi.build/wiki')).toBe(true);
		expect(isSafeHref('http://localhost:5180/brain')).toBe(true);
		expect(isSafeHref('/calendar')).toBe(true);
		expect(isSafeHref('#section-one')).toBe(true);
		expect(isSafeHref('mailto:legal@nomi.build')).toBe(true);

		expect(isSafeHref('javascript:alert(1)')).toBe(false);
		expect(isSafeHref('data:text/html,<script>alert(1)</script>')).toBe(false);
		expect(isSafeHref('//evil.example.com')).toBe(false);
		expect(isSafeHref('')).toBe(false);

		const inlines = parseInlines('Click [bad](javascript:alert(1)) and [good](/wiki)');
		expect(inlines).toEqual([
			{ type: 'text', text: 'Click bad and ' },
			{ type: 'link', href: '/wiki', children: [{ type: 'text', text: 'good' }] },
		]);
	});

	it('extracts deduplicated H2 and H3 headings into TOC', () => {
		const doc = parseMarkdown('# Title\n\n## Overview\n\n### Details\n\n## Overview\n\n#### Deep');
		expect(doc.toc).toEqual([
			{ level: 2, id: 'overview', text: 'Overview' },
			{ level: 3, id: 'details', text: 'Details' },
			{ level: 2, id: 'overview-1', text: 'Overview' },
		]);
		expect(doc.readingMinutes).toBe(1);
	});

	it('parses callouts, fenced code blocks, tables, and task lists', () => {
		const doc = parseMarkdown([
			'> [!WARNING]',
			'> Never name Shipyard outside the portal.',
			'',
			'```bash',
			'./scripts/dev.sh',
			'```',
			'',
			'| Surface | Host |',
			'|---|---|',
			'| Portal | `portal.nomi.build` |',
			'',
			'- [x] Done step',
			'- [ ] Open step',
		].join('\n'));

		expect(doc.blocks[0]).toMatchObject({ type: 'callout', kind: 'warning', title: 'Warning' });
		expect(doc.blocks[1]).toEqual({ type: 'code', lang: 'bash', code: './scripts/dev.sh' });
		expect(doc.blocks[2]).toMatchObject({ type: 'table' });
		expect(doc.blocks[3]).toMatchObject({
			type: 'list',
			ordered: false,
			items: [
				{ checked: true, inlines: [{ type: 'text', text: 'Done step' }] },
				{ checked: false, inlines: [{ type: 'text', text: 'Open step' }] },
			],
		});
	});
});
