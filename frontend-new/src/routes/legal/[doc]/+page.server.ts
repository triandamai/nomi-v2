import { m } from '$lib/paraglide/messages';
import { legalLang } from '$lib/legal/links';
import { loadLegalPage } from '$lib/server/legalPage';
import { getPlatformStatus } from '$lib/server/platform';
import { legalPageSchema, type PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const lang = legalLang(event.url.searchParams.get('lang'));
	const status = await getPlatformStatus(event.fetch);
	const pageData = await loadLegalPage(event, event.params.doc, lang, undefined, { waitlistOnly: status.beta === 'closed' });
	const hubPath = lang === 'en' ? '/legal?lang=en' : '/legal';
	const seo: PageSeo = {
		title: `${pageData.title} · Nomi`,
		description: pageData.summary,
		robots: 'index',
		canonicalPath: pageData.hrefs[lang],
		structured: legalPageSchema({
			origin: event.url.origin,
			pathname: pageData.hrefs[lang],
			title: pageData.title,
			description: pageData.summary,
			locale: lang,
			hubPath,
			hubLabel: m.legal_hub_title({}, { locale: lang }),
		}),
	};
	return { ...pageData, seo };
};
