import { env } from '$env/dynamic/public';
import { domainsFrom } from '$lib/domains';
import { sitemapXml } from '$lib/seo/crawl';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) =>
	new Response(sitemapXml(url, domainsFrom(env)), { headers: { 'content-type': 'application/xml; charset=utf-8', 'cache-control': 'public, max-age=3600' } });
