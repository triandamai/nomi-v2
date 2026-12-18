import { m } from '$lib/paraglide/messages';
import { isWaitlistLegalSlug, legalHref, legalLang, legalPdf } from '$lib/legal/links';
import { loadLegalDocuments } from '$lib/server/legal';
import { getPlatformStatus } from '$lib/server/platform';
import type { PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const lang = legalLang(event.url.searchParams.get('lang'));
	const [documents, status] = await Promise.all([loadLegalDocuments(event), getPlatformStatus(event.fetch)]);
	const visible = status.beta === 'closed' ? documents?.filter((doc) => isWaitlistLegalSlug(doc.slug)) : documents;
	const seo: PageSeo = {
		title: `${m.legal_hub_title({}, { locale: lang })} · Nomi`,
		description: m.legal_hub_intro({}, { locale: lang }),
		robots: 'index',
	};
	return {
		lang,
		documents:
			visible?.map((doc) => ({ slug: doc.slug, version: doc.version, title: doc.titles[lang], about: doc.summaries[lang], href: legalHref(doc.slug, lang), pdf: legalPdf(doc.slug, lang) })) ?? null,
		seo,
	};
};
