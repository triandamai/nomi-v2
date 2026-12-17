import { legalLang } from '$lib/legal/links';
import { loadLegalPage } from '$lib/server/legalPage';
import type { PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const pageData = await loadLegalPage(event, event.params.doc, legalLang(event.url.searchParams.get('lang')));
	const seo: PageSeo = { title: `${pageData.title} · Nomi`, description: pageData.summary, robots: 'index' };
	return { ...pageData, seo };
};
