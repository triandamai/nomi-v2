import { error } from '@sveltejs/kit';
import { m } from '$lib/paraglide/messages';
import { legalDate } from '$lib/legal/dates';
import { isLegalSlug, isWaitlistLegalSlug, legalHref, legalPdf, legalVersionHref, type LegalLang } from '$lib/legal/links';
import type { ApiEvent } from './api';
import { loadLegalDocument, loadLegalDocuments, renderLegal, type LegalDoc } from './legal';
import { legalPdfName, renderLegalPdf } from './legalPdf';

// What a legal document's page and its PDF need, from the backend: the version asked for (or the
// one in effect), its text as HTML with its sections, its dates as the language writes them, every
// published version, and every published document for the column beside it.

/** The document, or SvelteKit's 404 (nothing of it published) or 503 (the backend can't answer). */
async function documentOrError(
	event: ApiEvent,
	slug: string,
	lang: LegalLang,
	version?: string,
	options: { waitlistOnly?: boolean } = {},
): Promise<LegalDoc> {
	if (!isLegalSlug(slug) || (options.waitlistOnly && !isWaitlistLegalSlug(slug))) {
		error(404, { message: m.legal_not_published({}, { locale: lang }) });
	}
	const doc = await loadLegalDocument(event, slug, lang, version);
	if (doc === 'missing') error(404, { message: m.legal_not_published({}, { locale: lang }) });
	if (!doc) error(503, { message: m.legal_unavailable({}, { locale: lang }) });
	return doc;
}

export async function loadLegalPage(event: ApiEvent, slug: string, lang: LegalLang, version?: string, options: { waitlistOnly?: boolean } = {}) {
	const [doc, documents] = await Promise.all([documentOrError(event, slug, lang, version, options), loadLegalDocuments(event)]);
	const { html, toc } = await renderLegal(doc.body, doc.lang);
	const current = doc.history.find((item) => !version || item.version !== version)?.version;
	const older = Boolean(version) && doc.history[0]?.version !== doc.version;
	const listedDocuments = options.waitlistOnly ? (documents ?? []).filter((item) => isWaitlistLegalSlug(item.slug)) : (documents ?? []);
	return {
		slug: doc.slug,
		lang: doc.lang,
		title: doc.title,
		summary: doc.summary,
		version: doc.version,
		effective: legalDate(doc.effectiveAt, doc.lang),
		updated: legalDate(doc.publishedAt, doc.lang),
		html,
		toc,
		pdf: legalPdf(doc.slug, doc.lang, version),
		hrefs: version
			? { id: legalVersionHref(doc.slug, doc.version, 'id'), en: legalVersionHref(doc.slug, doc.version, 'en') }
			: { id: legalHref(doc.slug, 'id'), en: legalHref(doc.slug, 'en') },
		/** An older version: the page says so and links the one in effect. */
		older: older ? { currentHref: legalHref(doc.slug, doc.lang), current: current ?? '' } : null,
		history: doc.history.map((item, index) => ({
			version: item.version,
			effective: legalDate(item.effectiveAt, doc.lang),
			material: item.material,
			current: index === 0,
			shown: item.version === doc.version,
			href: index === 0 ? legalHref(doc.slug, doc.lang) : legalVersionHref(doc.slug, item.version, doc.lang),
			pdf: legalPdf(doc.slug, doc.lang, index === 0 ? undefined : item.version),
		})),
		documents: listedDocuments.map((item) => ({ slug: item.slug, label: item.titles[doc.lang], href: legalHref(item.slug, doc.lang), current: item.slug === doc.slug })),
	};
}

/** The document's PDF as a download named for it. */
export async function legalPdfResponse(
	event: ApiEvent & { url: URL },
	slug: string,
	lang: LegalLang,
	version?: string,
	options: { waitlistOnly?: boolean } = {},
): Promise<Response> {
	const doc = await documentOrError(event, slug, lang, version, options);
	const pdf = await renderLegalPdf(doc, event.url.origin);
	return new Response(new Blob([pdf as Uint8Array<ArrayBuffer>]), {
		headers: {
			'content-type': 'application/pdf',
			'content-disposition': `attachment; filename="${legalPdfName(doc)}"`,
			'cache-control': 'no-cache',
		},
	});
}
