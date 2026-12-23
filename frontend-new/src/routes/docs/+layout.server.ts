import { docsLang } from '$lib/documentation/docs';
import { getLocale } from '$lib/paraglide/runtime';
import { listDocs } from '$lib/server/docs';
import { THEME_COOKIE } from '$lib/theme';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async ({ url, fetch, cookies, locals }) => {
	const lang = docsLang(url.searchParams.get('lang'), getLocale());
	return {
		lang,
		all: await listDocs(fetch, lang),
		theme: cookies.get(THEME_COOKIE) === 'dark' ? ('dark' as const) : ('light' as const),
		signedIn: Boolean(locals.accessToken),
	};
};
