import { Marked } from 'marked';
import sanitizeHtml from 'sanitize-html';
import { SHIKI_THEMES, SHIKI_TOKENIZE_TIME_LIMIT, loadShikiLanguage, resolveLanguage, type SupportedLanguage } from './shiki';

// A chat message's markdown as sanitised HTML, rendered on the server (a page load, or one
// message fetched when it lands). A chat's code is coloured in the browser (`code: 'plain'`).
// Ported from the old app's markdown (frontend/src/lib/server/markdown.ts). Links open in a new
// tab; a page of its own (a legal document) opens only other sites in one and gives its headings
// ids, for its table of contents (`MarkdownOptions`). Code is highlighted in both themes at once (shiki's --shiki-light / --shiki-dark custom
// properties), which the Prose component picks between by the page's theme.

function escapeHtml(text: string): string {
	return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/** Shiki's output starts with `<pre class="shiki`: the language goes on it, for the block's label. */
function withLangAttribute(html: string, lang: string): string {
	return html.replace('<pre ', `<pre data-lang="${escapeHtml(lang)}" `);
}

// Everything marked's GFM output and shiki's token markup can produce. `style` only on span and
// pre: shiki is its only source, and sanitize-html strips it from anything a message itself says.
const SANITIZE_OPTIONS: sanitizeHtml.IOptions = {
	allowedTags: ['p', 'br', 'hr', 'strong', 'em', 'del', 'code', 'pre', 'span', 'ul', 'ol', 'li', 'blockquote', 'a', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'table', 'thead', 'tbody', 'tr', 'th', 'td'],
	allowedAttributes: {
		a: ['href', 'title', 'target', 'rel'],
		span: ['style', 'class'],
		pre: ['style', 'class', 'data-lang'],
		code: ['class'],
		th: ['align'],
		td: ['align'],
	},
	allowedSchemes: ['http', 'https', 'mailto'],
	transformTags: { a: sanitizeHtml.simpleTransform('a', { target: '_blank', rel: 'noopener noreferrer' }) },
};

export type MarkdownOptions = {
	/** `new-tab` (a chat message): every link opens a new tab. `external-new-tab`: only other sites do. */
	links?: 'new-tab' | 'external-new-tab';
	/** Each heading gets an id from its words (`headingId`), for a table of contents. */
	headingIds?: boolean;
	/**
	 * `plain`: code blocks stay as text for the browser to colour ($lib/code/colour). Colouring takes
	 * seconds of CPU on a cold Cloudflare Worker, which stops a request that uses too much.
	 */
	code?: 'coloured' | 'plain';
};

const EXTERNAL = /^https?:\/\//i;

/** Opens another site in a new tab; an in-page, same-site or mail link stays as it is. */
const externalInNewTab: sanitizeHtml.Transformer = (tagName, attribs) => ({
	tagName,
	attribs: EXTERNAL.test(attribs.href ?? '') ? { ...attribs, target: '_blank', rel: 'noopener noreferrer' } : { href: attribs.href ?? '', ...(attribs.title && { title: attribs.title }) },
});

/** A heading's anchor: its words in lower case, without accents, joined by dashes. */
export function headingId(text: string): string {
	return text
		.normalize('NFKD')
		.replace(/[\u0300-\u036f]/g, '')
		.toLowerCase()
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '');
}

const ENTITIES: Record<string, string> = { '&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#39;': "'" };
const plainText = (html: string) => html.replace(/<[^>]*>/g, '').replace(/&(amp|lt|gt|quot|#39);/g, (entity) => ENTITIES[entity] ?? entity);

/** Ids on the sanitised headings (a message's own ids never get past sanitising), unique on the page. */
function withHeadingIds(html: string): string {
	const used = new Map<string, number>();
	return html.replace(/<h([1-6])>([\s\S]*?)<\/h\1>/g, (_, level: string, inner: string) => {
		const base = headingId(plainText(inner)) || 'section';
		const count = (used.get(base) ?? 0) + 1;
		used.set(base, count);
		return `<h${level} id="${count === 1 ? base : `${base}-${count}`}">${inner}</h${level}>`;
	});
}

/** Never throws: a markdown or highlighter failure degrades to the escaped text. */
export async function renderMarkdown(source: string, options: MarkdownOptions = {}): Promise<string> {
	try {
		const fencedLangs = new Set<SupportedLanguage>();
		for (const match of options.code === 'plain' ? [] : source.matchAll(/```([^\s`]+)/g)) {
			const resolved = resolveLanguage(match[1]);
			if (resolved) fencedLangs.add(resolved);
		}
		const loaded = new Map<SupportedLanguage, Awaited<ReturnType<typeof loadShikiLanguage>>>();
		if (fencedLangs.size > 0) {
			await Promise.all(
				[...fencedLangs].map(async (lang) => {
					const ready = await loadShikiLanguage(lang).catch(() => null);
					if (ready) loaded.set(lang, ready);
				}),
			);
		}
		const marked = new Marked({ gfm: true, breaks: true });
		marked.use({
			renderer: {
				code({ text, lang }) {
					const language = lang?.trim().split(/\s+/)[0];
					const resolved = resolveLanguage(language);
					const ready = resolved ? loaded.get(resolved) : null;
					if (language && ready) {
						try {
							// No default colour: each token carries both, and the page's theme picks one.
							return withLangAttribute(ready.highlighter.codeToHtml(text, { lang: ready.lang, themes: SHIKI_THEMES, defaultColor: false, tokenizeTimeLimit: SHIKI_TOKENIZE_TIME_LIMIT }), language);
						} catch {
							// A grammar edge case falls through to the plain block below.
						}
					}
					return withLangAttribute(`<pre class="shiki-fallback"><code>${escapeHtml(text)}</code></pre>`, language || 'text');
				},
			},
		});
		const sanitize = options.links === 'external-new-tab' ? { ...SANITIZE_OPTIONS, transformTags: { a: externalInNewTab } } : SANITIZE_OPTIONS;
		const html = sanitizeHtml(marked.parse(source, { async: false }), sanitize);
		return options.headingIds ? withHeadingIds(html) : html;
	} catch {
		return `<p>${escapeHtml(source)}</p>`;
	}
}
