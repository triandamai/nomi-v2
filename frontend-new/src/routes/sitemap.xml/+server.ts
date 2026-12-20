import { env } from '$env/dynamic/public';
import { domainsFrom } from '$lib/domains';
import { getPlatformStatus } from '$lib/server/platform';
import { sitemapXml } from '$lib/seo/crawl';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ url, fetch }) => {
	const status = await getPlatformStatus(fetch);
	return new Response(sitemapXml(url, domainsFrom(env), { waitlistActive: status.beta === 'closed' }), {
		headers: { 'content-type': 'application/xml; charset=utf-8', 'cache-control': 'public, max-age=3600' },
	});
};
