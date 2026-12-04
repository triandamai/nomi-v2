import { legalHref, legalLang, legalPdf } from '$lib/legal/links';
import { loadLegalDocuments } from '$lib/server/legal';
import type { PageServerLoad } from './$types';

/**
 * The legal hub (Legal / Hub x9WKt, Q6wBL; phone MWttO, wI0CQ): every published document (from the
 * backend, edited in Admin) with its version and PDF; null when the backend can't say.
 */
export const load: PageServerLoad = async (event) => {
	const lang = legalLang(event.url.searchParams.get('lang'));
	const documents = await loadLegalDocuments(event);
	return {
		lang,
		documents:
			documents?.map((doc) => ({ slug: doc.slug, version: doc.version, title: doc.titles[lang], about: doc.summaries[lang], href: legalHref(doc.slug, lang), pdf: legalPdf(doc.slug, lang) })) ?? null,
	};
};
