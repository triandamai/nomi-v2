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

export type AlternateLink = { hreflang: string; href: string };

export type PageSeo = {
	title: string;
	description?: string;
	robots: 'index' | 'noindex';
	canonicalPath?: string;
	alternates?: AlternateLink[];
	structured?: Record<string, unknown>;
};

export type PageMetaInput = Omit<ShareInput, 'title' | 'description'> & {
	seo: PageSeo;
	fallback?: { title: string; description: string };
};

export type PageMeta = { title: string; canonical: string | null; alternates: AlternateLink[]; tags: MetaTag[]; structured: string | null };

export function pageMeta({ seo, fallback, ...share }: PageMetaInput): PageMeta {
	const description = seo.description ?? fallback?.description ?? '';
	const pathname = seo.canonicalPath ?? share.pathname;
	const indexed = seo.robots === 'index';
	return {
		title: seo.title,
		canonical: indexed ? absoluteUrl(share.origin, pathname) : null,
		alternates: indexed ? (seo.alternates ?? []) : [],
		tags: [
			{ name: 'robots', content: indexed ? 'index, follow' : 'noindex, follow' },
			...(indexed ? [{ name: 'googlebot', content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1' }] : []),
			...shareMeta({ ...share, pathname, title: seo.title, description }),
		],
		structured: seo.structured ? jsonLd(seo.structured) : null,
	};
}

export const jsonLd = (data: Record<string, unknown>) => JSON.stringify(data).replace(/</g, '\\u003c');

export function isoDuration(label?: string): string | undefined {
	if (!label) return undefined;
	const parts = label.trim().split(':').map((part) => Number(part));
	if (parts.some((n) => !Number.isInteger(n) || n < 0)) return undefined;
	if (parts.length === 2) {
		const [minutes, seconds] = parts;
		return `PT${minutes > 0 ? `${minutes}M` : ''}${seconds}S`;
	}
	if (parts.length === 3) {
		const [hours, minutes, seconds] = parts;
		return `PT${hours > 0 ? `${hours}H` : ''}${minutes > 0 ? `${minutes}M` : ''}${seconds}S`;
	}
	return undefined;
}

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

export type FaqSchemaItem = { question: string; answer: string };

export type VideoSchemaInput = {
	name: string;
	description: string;
	thumbnailUrl: string;
	contentUrl?: string;
	embedUrl?: string;
	duration?: string;
	uploadDate?: string;
};

export function organizationAndApp({
	origin,
	description,
	locale,
	faq,
	video,
}: {
	origin: string;
	description: string;
	locale: string;
	faq?: FaqSchemaItem[];
	video?: VideoSchemaInput;
}): Record<string, unknown> {
	const home = absoluteUrl(origin, '/');
	const orgId = `${home}#organization`;
	const graph: Record<string, unknown>[] = [
		{
			'@type': 'Organization',
			'@id': orgId,
			name: 'Nomi',
			url: home,
			logo: {
				'@type': 'ImageObject',
				url: absoluteUrl(origin, '/icon-512.png'),
				width: 512,
				height: 512,
			},
			knowsLanguage: ['id', 'en'],
			areaServed: 'ID',
		},
		{
			'@type': 'WebSite',
			'@id': `${home}#website`,
			name: 'Nomi',
			url: home,
			inLanguage: ['id', 'en'],
			publisher: { '@id': orgId },
		},
		{
			'@type': 'SoftwareApplication',
			'@id': `${home}#app`,
			name: 'Nomi',
			applicationCategory: 'BusinessApplication',
			operatingSystem: 'Web',
			url: home,
			description,
			inLanguage: locale,
			image: absoluteUrl(origin, SHARE_IMAGE.path),
			screenshot: absoluteUrl(origin, `/waitlist/home-desktop-light-${locale === 'en' ? 'en' : 'id'}.webp`),
			offers: { '@type': 'Offer', price: '0', priceCurrency: 'IDR' },
			publisher: { '@id': orgId },
		},
	];

	if (faq && faq.length > 0) {
		graph.push({
			'@type': 'FAQPage',
			'@id': `${home}#faq`,
			inLanguage: locale,
			mainEntity: faq.map((item) => ({
				'@type': 'Question',
				name: item.question,
				acceptedAnswer: {
					'@type': 'Answer',
					text: item.answer,
				},
			})),
		});
	}

	if (video && (video.contentUrl || video.embedUrl)) {
		const thumbnail = video.thumbnailUrl.startsWith('http') ? video.thumbnailUrl : absoluteUrl(origin, video.thumbnailUrl);
		const duration = isoDuration(video.duration);
		graph.push({
			'@type': 'VideoObject',
			'@id': `${home}#launch-video`,
			name: video.name,
			description: video.description,
			thumbnailUrl: [thumbnail],
			uploadDate: video.uploadDate ?? '2026-12-18T00:00:00+07:00',
			inLanguage: locale,
			publisher: { '@id': orgId },
			...(duration ? { duration } : {}),
			...(video.contentUrl ? { contentUrl: video.contentUrl.startsWith('http') ? video.contentUrl : absoluteUrl(origin, video.contentUrl) } : {}),
			...(video.embedUrl ? { embedUrl: video.embedUrl } : {}),
		});
	}

	return {
		'@context': 'https://schema.org',
		'@graph': graph,
	};
}

export function articleWithBreadcrumb({
	origin,
	pathname,
	headline,
	description,
	locale,
	homeLabel,
	pageLabel,
}: {
	origin: string;
	pathname: string;
	headline: string;
	description: string;
	locale: string;
	homeLabel: string;
	pageLabel: string;
}): Record<string, unknown> {
	const home = absoluteUrl(origin, '/');
	const pageUrl = absoluteUrl(origin, pathname);
	const org = {
		'@type': 'Organization',
		name: 'Nomi',
		url: home,
		logo: { '@type': 'ImageObject', url: absoluteUrl(origin, '/icon-512.png'), width: 512, height: 512 },
	};
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'Article',
				headline,
				description,
				inLanguage: locale,
				image: absoluteUrl(origin, SHARE_IMAGE.path),
				author: org,
				publisher: org,
				mainEntityOfPage: pageUrl,
			},
			{
				'@type': 'BreadcrumbList',
				itemListElement: [
					{ '@type': 'ListItem', position: 1, name: homeLabel, item: home },
					{ '@type': 'ListItem', position: 2, name: pageLabel, item: pageUrl },
				],
			},
		],
	};
}

export function legalPageSchema({
	origin,
	pathname,
	title,
	description,
	locale,
	hubPath,
	hubLabel,
}: {
	origin: string;
	pathname: string;
	title: string;
	description: string;
	locale: string;
	hubPath: string;
	hubLabel: string;
}): Record<string, unknown> {
	const home = absoluteUrl(origin, '/');
	const hub = absoluteUrl(origin, hubPath);
	const pageUrl = absoluteUrl(origin, pathname);
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'WebPage',
				name: title,
				description,
				url: pageUrl,
				inLanguage: locale,
				isPartOf: { '@type': 'WebSite', name: 'Nomi', url: home },
			},
			{
				'@type': 'BreadcrumbList',
				itemListElement: [
					{ '@type': 'ListItem', position: 1, name: 'Nomi', item: home },
					{ '@type': 'ListItem', position: 2, name: hubLabel, item: hub },
					{ '@type': 'ListItem', position: 3, name: title, item: pageUrl },
				],
			},
		],
	};
}
