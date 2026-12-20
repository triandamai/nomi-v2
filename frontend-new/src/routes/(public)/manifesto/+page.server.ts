import { m } from '$lib/paraglide/messages';
import { getLocale } from '$lib/paraglide/runtime';
import { getPlatformStatus } from '$lib/server/platform';
import { articleWithBreadcrumb, type PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch, url }) => {
	const title = m.manifesto_title();
	const description = m.manifesto_description();
	const seo: PageSeo = {
		title,
		description,
		robots: 'index',
		structured: articleWithBreadcrumb({
			origin: url.origin,
			pathname: '/manifesto',
			headline: title,
			description,
			locale: getLocale(),
			homeLabel: 'Nomi',
			pageLabel: m.public_nav_manifesto(),
		}),
	};
	return { status: await getPlatformStatus(fetch), now: Date.now(), seo };
};
