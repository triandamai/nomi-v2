// What a link to Nomi shows when it's shared (WhatsApp, Telegram, Slack, X, iMessage…): the
// description, Open Graph and a large Twitter card, as the old app had them. Crawlers need absolute
// addresses, so they're built from the deployment's own origin (adapter-node's ORIGIN, or the
// request's host), never a fixed one: staging links show staging's image.

/** The link-preview image in static/, drawn by scripts/brand/render.mjs. */
export const SHARE_IMAGE = { path: '/og-image.png', width: 1200, height: 630, type: 'image/png' } as const;

/**
 * The browser bar's colour: the page token (--nm-bg) in light and dark. A meta tag can't read a
 * CSS variable, so the values are copied here; seo.test.ts holds them to tokens.css.
 */
export const THEME_COLOR = { light: '#F6F6F4', dark: '#0A0A0B' } as const;

/** Open Graph's locale for each of the app's languages. */
const OG_LOCALE: Record<string, string> = { en: 'en_US', id: 'id_ID' };

export type MetaTag = { name?: string; property?: string; content: string };

export type ShareInput = {
	/** The page's origin, e.g. https://nomi.build. */
	origin: string;
	pathname: string;
	title: string;
	description: string;
	siteName: string;
	imageAlt: string;
	locale: string;
};

/** A path on this deployment as an absolute address. */
export const absoluteUrl = (origin: string, path: string) => `${origin.replace(/\/+$/, '')}${path}`;

/** Every meta tag a shared link reads, in the order they go in the head. */
export function shareMeta({ origin, pathname, title, description, siteName, imageAlt, locale }: ShareInput): MetaTag[] {
	const image = absoluteUrl(origin, SHARE_IMAGE.path);
	return [
		{ name: 'description', content: description },
		{ property: 'og:type', content: 'website' },
		{ property: 'og:site_name', content: siteName },
		{ property: 'og:title', content: title },
		{ property: 'og:description', content: description },
		{ property: 'og:url', content: absoluteUrl(origin, pathname) },
		{ property: 'og:locale', content: OG_LOCALE[locale] ?? OG_LOCALE.en },
		{ property: 'og:locale:alternate', content: locale === 'id' ? OG_LOCALE.en : OG_LOCALE.id },
		{ property: 'og:image', content: image },
		{ property: 'og:image:type', content: SHARE_IMAGE.type },
		{ property: 'og:image:width', content: String(SHARE_IMAGE.width) },
		{ property: 'og:image:height', content: String(SHARE_IMAGE.height) },
		{ property: 'og:image:alt', content: imageAlt },
		{ name: 'twitter:card', content: 'summary_large_image' },
		{ name: 'twitter:title', content: title },
		{ name: 'twitter:description', content: description },
		{ name: 'twitter:image', content: image },
		{ name: 'twitter:image:alt', content: imageAlt },
	];
}

export type PageSeo = {
	title: string;
	description?: string;
	robots: 'index' | 'noindex';
	structured?: Record<string, unknown>;
};

export type PageMetaInput = Omit<ShareInput, 'title' | 'description'> & {
	seo: PageSeo;
	fallback?: { title: string; description: string };
};

export type PageMeta = { title: string; canonical: string | null; tags: MetaTag[]; structured: string | null };

export function pageMeta({ seo, fallback, ...share }: PageMetaInput): PageMeta {
	const description = seo.description ?? fallback?.description ?? '';
	return {
		title: seo.title,
		canonical: seo.robots === 'index' ? absoluteUrl(share.origin, share.pathname) : null,
		tags: [{ name: 'robots', content: seo.robots === 'index' ? 'index, follow' : 'noindex, follow' }, ...shareMeta({ ...share, title: seo.title, description })],
		structured: seo.structured ? jsonLd(seo.structured) : null,
	};
}

export const jsonLd = (data: Record<string, unknown>) => JSON.stringify(data).replace(/</g, '\\u003c');

export function softwareApplication({ origin, description, locale }: { origin: string; description: string; locale: string }): Record<string, unknown> {
	return {
		'@context': 'https://schema.org',
		'@type': 'SoftwareApplication',
		name: 'Nomi',
		applicationCategory: 'BusinessApplication',
		operatingSystem: 'Web',
		url: absoluteUrl(origin, '/'),
		description,
		inLanguage: locale,
		offers: { '@type': 'Offer', price: '0', priceCurrency: 'IDR' },
	};
}

export function organizationAndApp({ origin, description, locale }: { origin: string; description: string; locale: string }): Record<string, unknown> {
	const home = absoluteUrl(origin, '/');
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'Organization',
				name: 'Nomi',
				url: home,
				logo: absoluteUrl(origin, '/icon-512.png'),
			},
			{
				'@type': 'SoftwareApplication',
				name: 'Nomi',
				applicationCategory: 'BusinessApplication',
				operatingSystem: 'Web',
				url: home,
				description,
				inLanguage: locale,
				offers: { '@type': 'Offer', price: '0', priceCurrency: 'IDR' },
			},
		],
	};
}
