import { m } from '$lib/paraglide/messages';
import { legalHref, legalLang, legalPdf } from '$lib/legal/links';
import { loadLegalDocuments } from '$lib/server/legal';
import type { PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const lang = legalLang(event.url.searchParams.get('lang'));
	const documents = await loadLegalDocuments(event);
	const seo: PageSeo = {
		title: `${m.legal_hub_title({}, { locale: lang })} · Nomi`,
		description: m.legal_hub_intro({}, { locale: lang }),
		robots: 'index',
	};
	return {
		lang,
		documents:
			documents?.map((doc) => ({ slug: doc.slug, version: doc.version, title: doc.titles[lang], about: doc.summaries[lang], href: legalHref(doc.slug, lang), pdf: legalPdf(doc.slug, lang) })) ?? null,
		seo,
	};
};
