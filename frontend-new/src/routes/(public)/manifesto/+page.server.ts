import { m } from '$lib/paraglide/messages';
import { getPlatformStatus } from '$lib/server/platform';
import type { PageSeo } from '$lib/seo/seo';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch }) => {
	const seo: PageSeo = { title: m.manifesto_title(), description: m.manifesto_description(), robots: 'index' };
	return { status: await getPlatformStatus(fetch), now: Date.now(), seo };
};
