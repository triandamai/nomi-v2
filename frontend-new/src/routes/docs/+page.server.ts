import { m } from '$lib/paraglide/messages';
import { docHref } from '$lib/documentation/docs';
import { listDocs } from '$lib/server/docs';
import type { PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

const MOST_QUERY = 200;

export const load: PageServerLoad = async ({ url, fetch, parent }) => {
	const { lang } = await parent();
	const query = (url.searchParams.get('q') ?? '').trim().slice(0, MOST_QUERY);
	const seo: PageSeo = {
		title: `${m.account_docs({}, { locale: lang })} · Nomi`,
		description: m.docs_intro({}, { locale: lang }),
		robots: query ? 'noindex' : 'index',
		canonicalPath: docHref(null, lang),
	};
	return { query, found: query ? await listDocs(fetch, lang, query) : null, seo };
};
