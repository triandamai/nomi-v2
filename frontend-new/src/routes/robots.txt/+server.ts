import { env } from '$env/dynamic/public';
import { domainsFrom } from '$lib/domains';
import { robotsTxt } from '$lib/seo/crawl';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ url }) =>
	new Response(robotsTxt(url, domainsFrom(env)), { headers: { 'content-type': 'text/plain; charset=utf-8', 'cache-control': 'public, max-age=3600' } });
