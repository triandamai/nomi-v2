import { describe, expect, it, vi } from 'vitest';
import { headingId, renderMarkdown } from './markdown';
import * as shiki from './shiki';

// Ported from the old app's markdown tests (frontend/src/lib/server/markdown.test.ts).
describe('renderMarkdown', () => {
	it('renders basic markdown formatting', async () => {
		const html = await renderMarkdown('**bold** and *italic* and a [link](https://example.com)');
		expect(html).toContain('<strong>bold</strong>');
		expect(html).toContain('<em>italic</em>');
		expect(html).toContain('<a href="https://example.com" target="_blank" rel="noopener noreferrer">link</a>');
	});

	it('renders lists, tables and quotes', async () => {
		const html = await renderMarkdown('- one\n- two\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n> said');
		expect(html).toContain('<ul>');
		expect(html).toContain('<table>');
		expect(html).toContain('<blockquote>');
	});

	it('syntax-highlights a fenced code block with a known language', async () => {
		const html = await renderMarkdown('```javascript\nconst x = 1;\n```');
		expect(html).toContain('class="shiki');
		expect(html).toContain('const');
		expect(html).toContain('shiki-dark');
	});

	it('falls back to a plain escaped code block for an unknown language', async () => {
		const html = await renderMarkdown('```not-a-real-language\nhello\n```');
		expect(html).toContain('shiki-fallback');
		expect(html).toContain('hello');
		expect(html).not.toMatch(/class="shiki"/);
	});

	it('strips a script tag embedded directly in the message', async () => {
		const html = await renderMarkdown('hi <script>alert(1)</script> there');
		expect(html).not.toContain('<script');
		expect(html).not.toContain('alert(1)');
	});

	it('strips an inline event-handler attribute from a raw img tag', async () => {
		const html = await renderMarkdown('<img src="x" onerror="alert(1)">');
		expect(html).not.toContain('onerror');
	});

	it('strips a javascript: URL from a markdown link', async () => {
		const html = await renderMarkdown('[click me](javascript:alert(1))');
		expect(html).not.toContain('javascript:');
	});

	it('preserves shiki-generated inline styles on highlighted code while still sanitizing', async () => {
		const html = await renderMarkdown('```javascript\nconst x = 1;\n```');
		expect(html).toMatch(/<span style="/);
	});

	it('tags a code block with its language, or "text" without one', async () => {
		expect(await renderMarkdown('```rust\nfn main() {}\n```')).toContain('data-lang="rust"');
		expect(await renderMarkdown('```not-a-real-language\nhello\n```')).toContain('data-lang="not-a-real-language"');
		expect(await renderMarkdown('```\nhello\n```')).toContain('data-lang="text"');
	});

	it('escapes an attempted attribute breakout in an unrecognized language tag', async () => {
		const html = await renderMarkdown('```"><img src=x onerror=alert(1)\nhello\n```');
		expect(html).not.toContain('onerror');
		expect(html).not.toContain('<img');
	});

	it('keeps line breaks the crew wrote', async () => {
		expect(await renderMarkdown('one\ntwo')).toContain('one<br />two');
	});

	describe('for a page whose browser colours the code', () => {
		it('leaves a block as escaped text with its language, and never starts the highlighter', async () => {
			const load = vi.spyOn(shiki, 'loadShikiLanguage');
			const html = await renderMarkdown('```svelte\n<h1>{name}</h1>\n```', { code: 'plain' });
			expect(html).toContain('<pre data-lang="svelte" class="shiki-fallback"><code>&lt;h1&gt;{name}&lt;/h1&gt;</code></pre>');
			expect(load).not.toHaveBeenCalled();
			load.mockRestore();
		});
	});

	describe('for a page of its own (the legal documents)', () => {
		const page = { links: 'external-new-tab', headingIds: true } as const;

		it('still opens every link in a new tab by default, a chat message’s in-page ones included', async () => {
			expect(await renderMarkdown('[a](#one) and [b](/legal/privasi)')).toContain('<a href="#one" target="_blank" rel="noopener noreferrer">a</a>');
		});

		it('opens only other sites in a new tab, leaving in-page and same-site links where they are', async () => {
			const html = await renderMarkdown('[a](#one), [b](/legal/privasi?lang=en), [c](https://example.com) and [d](mailto:legal@nomi.build)', page);
			expect(html).toContain('<a href="#one">a</a>');
			expect(html).toContain('<a href="/legal/privasi?lang=en">b</a>');
			expect(html).toContain('<a href="https://example.com" target="_blank" rel="noopener noreferrer">c</a>');
			expect(html).toContain('<a href="mailto:legal@nomi.build">d</a>');
		});

		it('gives each heading an id from its words, for a table of contents', async () => {
			const html = await renderMarkdown('## 1. Siapa kami\n\ntext\n\n### Hak Anda (UU PDP)', page);
			expect(html).toContain('<h2 id="1-siapa-kami">1. Siapa kami</h2>');
			expect(html).toContain('<h3 id="hak-anda-uu-pdp">Hak Anda (UU PDP)</h3>');
			expect(headingId('  Data apa yang kami proses? ')).toBe('data-apa-yang-kami-proses');
		});

		it('keeps a message’s headings without ids, and strips ids a message writes itself', async () => {
			expect(await renderMarkdown('## Title')).toContain('<h2>Title</h2>');
			expect(await renderMarkdown('<h2 id="x">Title</h2>', page)).not.toContain('id="x"');
		});
	});
});
