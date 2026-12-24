import { type Domains, LANDING_ROUTE } from '$lib/domains';
import { absoluteUrl } from './seo';

const APP_PAGES = ['/register', '/sign-in', '/play', '/docs'];
const APP_WAITLIST_PAGES = ['/play'];
const LEGAL_SLUGS = ['privasi', 'ketentuan', 'penggunaan', 'pembayaran', 'cookie', 'ai', 'sub-pemroses', 'laporan', 'penyelenggara'];
const WAITLIST_LEGAL_SLUGS = ['ketentuan', 'privasi'];
const LEGAL_PAGES = new Set(['/legal', ...LEGAL_SLUGS.map((slug) => `/legal/${slug}`)]);
const LANDING_PAGES = ['/', '/waitlist', '/manifesto', '/legal', ...LEGAL_SLUGS.map((slug) => `/legal/${slug}`)];
const LANDING_WAITLIST_PAGES = ['/', '/manifesto', ...WAITLIST_LEGAL_SLUGS.map((slug) => `/legal/${slug}`)];

type Host = 'landing' | 'app' | 'both';
export type CrawlOptions = { waitlistActive?: boolean };

export function isNonIndexableHost(hostname: string): boolean {
	const host = hostname.toLowerCase();
	return host.endsWith('.workers.dev') || host.startsWith('staging.') || host.startsWith('app-staging.');
}

function hostOf(url: URL, domains: Domains): Host {
	if (!domains.landing || !domains.app) return 'both';
	return url.hostname === domains.landing ? 'landing' : 'app';
}

function pagesFor(host: Host, waitlistActive: boolean): string[] {
	const landing = waitlistActive ? LANDING_WAITLIST_PAGES : LANDING_PAGES;
	const app = waitlistActive ? APP_WAITLIST_PAGES : APP_PAGES;
	if (host === 'landing') return landing;
	if (host === 'app') return app;
	return [LANDING_ROUTE, ...landing.filter((path) => path !== '/'), ...app];
}

export function robotsTxt(url: URL, domains: Domains, options: CrawlOptions = {}): string {
	if (isNonIndexableHost(url.hostname)) {
		return ['User-agent: *', 'Disallow: /', ''].join('\n');
	}
	const host = hostOf(url, domains);
	const waitlistActive = options.waitlistActive ?? false;
	const rules =
		host === 'landing'
			? ['Allow: /', 'Disallow: /waitlist/joined', 'Disallow: /waitlist/verify', 'Disallow: /beta-closed']
			: [...pagesFor(host, waitlistActive).map((path) => `Allow: ${path}`), 'Allow: /_app/', 'Allow: /og-image.png', 'Disallow: /'];
	return ['User-agent: *', ...rules, '', `Sitemap: ${absoluteUrl(url.origin, '/sitemap.xml')}`, ''].join('\n');
}

function sitemapEntry(origin: string, path: string): string {
	const loc = absoluteUrl(origin, path);
	if (LEGAL_PAGES.has(path)) {
		const enLoc = absoluteUrl(origin, `${path}?lang=en`);
		return [
			'\t<url>',
			`\t\t<loc>${loc}</loc>`,
			`\t\t<xhtml:link rel="alternate" hreflang="id" href="${loc}" />`,
			`\t\t<xhtml:link rel="alternate" hreflang="en" href="${enLoc}" />`,
			`\t\t<xhtml:link rel="alternate" hreflang="x-default" href="${loc}" />`,
			'\t</url>',
		].join('\n');
	}
	return `\t<url><loc>${loc}</loc></url>`;
}

export function sitemapXml(url: URL, domains: Domains, options: CrawlOptions = {}): string {
	if (isNonIndexableHost(url.hostname)) {
		return ['<?xml version="1.0" encoding="UTF-8"?>', '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">', '</urlset>', ''].join('\n');
	}
	const waitlistActive = options.waitlistActive ?? false;
	const entries = pagesFor(hostOf(url, domains), waitlistActive).map((path) => sitemapEntry(url.origin, path));
	return [
		'<?xml version="1.0" encoding="UTF-8"?>',
		'<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">',
		...entries,
		'</urlset>',
		'',
	].join('\n');
}
