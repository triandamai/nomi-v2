import { m } from '$lib/paraglide/messages';
import type { FooterColumn } from '$lib/landing/LandingFooter.svelte';
import { legalHref, type LegalLang } from './links';

// The landing footer's columns (Marketing / Landing v2 q5wr0 → Footer): Product and Help link the
// landing's sections, and Legal (its six links, as the pen lists them) the legal pages, in `lang`.

export function legalColumn(lang: LegalLang): FooterColumn {
	const locale = { locale: lang };
	return {
		title: m.landing_footer_legal_title({}, locale),
		links: [
			{ href: legalHref('privasi', lang), label: m.landing_footer_privacy({}, locale) },
			{ href: legalHref('ketentuan', lang), label: m.landing_footer_terms({}, locale) },
			{ href: legalHref('penggunaan', lang), label: m.landing_footer_acceptable({}, locale) },
			{ href: legalHref('pembayaran', lang), label: m.landing_footer_payments({}, locale) },
			{ href: legalHref('cookie', lang), label: m.landing_footer_cookies({}, locale) },
			{ href: lang === 'en' ? '/legal?lang=en' : '/legal', label: m.landing_footer_all_legal({}, locale) },
		],
	};
}

/** The footer on the legal pages: the landing's sections live on its home. */
export function legalFooterColumns(home: string, lang: LegalLang): FooterColumn[] {
	const locale = { locale: lang };
	return [
		{
			title: m.landing_footer_product({}, locale),
			links: [
				{ href: `${home}#cara-kerja`, label: m.landing_nav_how({}, locale) },
				{ href: `${home}#kru`, label: m.landing_footer_crew({}, locale) },
			],
		},
		{ title: m.landing_footer_help({}, locale), links: [{ href: `${home}#tanya`, label: m.landing_nav_faq({}, locale) }] },
		legalColumn(lang),
	];
}
