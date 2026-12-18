<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import LandingNav from '$lib/landing/LandingNav.svelte';
	import LandingFooter from '$lib/landing/LandingFooter.svelte';
	import { legalLang } from '$lib/legal/links';
	import { legalFooterColumns } from '$lib/legal/footer';

	// The legal pages wear the landing page's own nav and footer (docs/ux/work/legal: "follow the
	// current style landing page"), in the document's language, and follow the person's theme: the
	// landing's colours (`--lp-*`) are pointed at the app's tokens here, so both themes work.
	// The footer's languages switch the document's language (`?lang=`), the binding one being Indonesian.
	let { data, children } = $props();
	const lang = $derived(legalLang(page.url.searchParams.get('lang')));
	const locale = $derived({ locale: lang });
	const languages = $derived([
		{ locale: 'id', label: m.legal_lang_id({}, locale), current: lang === 'id' },
		{ locale: 'en', label: m.legal_lang_en({}, locale), current: lang === 'en' },
	]);

	function switchLanguage(next: string) {
		const url = new URL(page.url);
		if (next === 'en') url.searchParams.set('lang', 'en');
		else url.searchParams.delete('lang');
		void goto(url.pathname + url.search, { noScroll: true });
	}
</script>

<div class="legal-site flex min-h-screen flex-col bg-bg text-text">
	<div class="chrome">
		<LandingNav
			home={m.landing_home({}, locale)}
			homeHref={data.home}
			label={m.landing_nav_label({}, locale)}
			links={[
				{ href: `${data.home}#cara-kerja`, label: m.landing_nav_how({}, locale) },
				{ href: `${data.home}#kru`, label: m.landing_nav_crew({}, locale) },
				{ href: `${data.home}#tanya`, label: m.landing_nav_faq({}, locale) },
			]}
			signIn={{ href: data.signIn, label: m.landing_sign_in({}, locale) }}
			tryFree={data.waitlistActive ? { href: data.waitlist, label: m.waitlist_form_submit({}, locale) } : { href: data.register, label: m.landing_try_free({}, locale) }}
		/>
	</div>
	<main class="flex-1">{@render children()}</main>
	<div class="chrome border-t border-border md:border-t-0">
		<LandingFooter
			home={m.landing_home({}, locale)}
			homeHref={data.home}
			navLabel={m.landing_footer_nav({}, locale)}
			tagline={m.landing_footer_tagline({}, locale)}
			columns={legalFooterColumns(data.home, lang)}
			legal={m.landing_footer_legal({ year: String(new Date().getFullYear()) }, locale)}
			languageLabel={m.landing_footer_language({}, locale)}
			{languages}
			onlanguage={switchLanguage}
		/>
	</div>
</div>

<style>
	/* The landing's colours (landing.css, Figma's variables) as the app's tokens, so its nav and
	   footer follow the theme like the rest of these pages. */
	.legal-site {
		--lp-text: var(--nm-text);
		--lp-text-2: var(--nm-text-2);
		--lp-text-3: var(--nm-text-3);
		--lp-bg-muted: var(--nm-surface-2);
		--lp-border-subtle: var(--nm-border);
		--lp-primary: var(--nm-text);
		--lp-primary-fg: var(--nm-bg);
		--lp-focus: var(--nm-focus);
		--lp-radius-sm: var(--nm-radius-sm);
	}

	@media print {
		.chrome {
			display: none;
		}
	}
</style>
