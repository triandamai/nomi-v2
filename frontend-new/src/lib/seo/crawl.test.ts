import { describe, expect, it } from 'vitest';
import { robotsTxt, sitemapXml } from './crawl';

const split = { landing: 'nomi.build', app: 'app.nomi.build' };

describe('robots.txt', () => {
	it('lets search engines into the app host’s sign-up and sign-in only', () => {
		const text = robotsTxt(new URL('https://app.nomi.build/robots.txt'), split);
		expect(text).toContain('Allow: /register\n');
		expect(text).toContain('Allow: /sign-in\n');
		expect(text).toContain('Allow: /_app/\n');
		expect(text).toContain('Disallow: /\n');
		expect(text).toContain('Sitemap: https://app.nomi.build/sitemap.xml');
	});

	it('opens the landing host’s public pages', () => {
		const text = robotsTxt(new URL('https://nomi.build/robots.txt'), split);
		expect(text).toContain('Allow: /\n');
		expect(text).not.toContain('Disallow: /\n');
		expect(text).toContain('Sitemap: https://nomi.build/sitemap.xml');
	});

	it('covers both on a single host', () => {
		const text = robotsTxt(new URL('http://localhost:4173/robots.txt'), {});
		expect(text).toContain('Allow: /welcome\n');
		expect(text).toContain('Allow: /register\n');
		expect(text).toContain('Disallow: /\n');
	});
	it('blocks crawling on staging and workers.dev hosts', () => {
		expect(robotsTxt(new URL('https://staging.nomi.build/robots.txt'), split)).toBe('User-agent: *\nDisallow: /\n');
		expect(robotsTxt(new URL('https://app-staging.nomi.build/robots.txt'), split)).toBe('User-agent: *\nDisallow: /\n');
		expect(robotsTxt(new URL('https://nomi-web.example.workers.dev/robots.txt'), split)).toBe('User-agent: *\nDisallow: /\n');
	});
});

describe('sitemap.xml', () => {
	it('lists each host’s own indexable pages as absolute addresses', () => {
		const app = sitemapXml(new URL('https://app.nomi.build/sitemap.xml'), split);
		expect(app).toContain('<loc>https://app.nomi.build/register</loc>');
		expect(app).toContain('<loc>https://app.nomi.build/sign-in</loc>');
		expect(app).toContain('<loc>https://app.nomi.build/play</loc>');
		expect(app).toContain('<loc>https://app.nomi.build/docs</loc>');
		expect(app).not.toContain('manifesto');
		const landing = sitemapXml(new URL('https://nomi.build/sitemap.xml'), split);
		expect(landing).toContain('<loc>https://nomi.build/</loc>');
		expect(landing).toContain('<loc>https://nomi.build/waitlist</loc>');
		expect(landing).toContain('<loc>https://nomi.build/manifesto</loc>');
		expect(landing).toContain('<loc>https://nomi.build/legal/privasi</loc>');
		expect(landing).not.toContain('sign-in');
		expect(landing).toContain('hreflang="en" href="https://nomi.build/legal/privasi?lang=en"');
		expect(landing.startsWith('<?xml version="1.0" encoding="UTF-8"?>')).toBe(true);
	});

	it('deduplicates /waitlist on landing and hides /sign-in & /register on app when waitlist mode is active', () => {
		const landing = sitemapXml(new URL('https://nomi.build/sitemap.xml'), split, { waitlistActive: true });
		expect(landing).toContain('<loc>https://nomi.build/</loc>');
		expect(landing).not.toContain('<loc>https://nomi.build/waitlist</loc>');
		expect(landing).toContain('<loc>https://nomi.build/manifesto</loc>');
		expect(landing).toContain('<loc>https://nomi.build/legal/ketentuan</loc>');
		expect(landing).toContain('<loc>https://nomi.build/legal/privasi</loc>');
		expect(landing).not.toContain('<loc>https://nomi.build/legal</loc>');
		expect(landing).not.toContain('/legal/cookie');
		expect(landing).not.toContain('/legal/penggunaan');

		const app = sitemapXml(new URL('https://app.nomi.build/sitemap.xml'), split, { waitlistActive: true });
		expect(app).not.toContain('/sign-in');
		expect(app).not.toContain('/register');
		expect(app).toContain('<loc>https://app.nomi.build/play</loc>');
	});
});
