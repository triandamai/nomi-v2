<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import type { LegalLang } from './links';

	// Legal / Document → Controls › Language (McbM6): Bahasa Indonesia and English as two links in a
	// bordered pair (2 inside, radius 6), the one shown filled with surface-2 in the text colour at 500,
	// the other in text-3. Links, not a switch: each language is its own address (`?lang=en`).
	type Props = { lang: LegalLang; hrefs: Record<LegalLang, string> };
	let { lang, hrefs }: Props = $props();
	const locale = $derived({ locale: lang });
</script>

<nav aria-label={m.legal_language({}, locale)} class="inline-flex w-fit rounded-sm p-0.5 outline -outline-offset-1 outline-border">
	{#each [{ value: 'id', label: m.legal_lang_id({}, locale) }, { value: 'en', label: m.legal_lang_en({}, locale) }] as option (option.value)}
		{@const current = option.value === lang}
		<a
			href={hrefs[option.value as LegalLang]}
			hreflang={option.value}
			aria-current={current ? 'page' : undefined}
			data-sveltekit-noscroll
			class={['rounded-sm px-2.5 py-1 text-ui outline-offset-1 focus-visible:outline-2 focus-visible:outline-focus', current ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
		>
			{option.label}
		</a>
	{/each}
</nav>
