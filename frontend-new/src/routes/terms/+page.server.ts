import { redirect } from '@sveltejs/kit';
import { legalHref, legalLang } from '$lib/legal/links';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = ({ url }) => {
	redirect(308, legalHref('ketentuan', legalLang(url.searchParams.get('lang'))));
};
