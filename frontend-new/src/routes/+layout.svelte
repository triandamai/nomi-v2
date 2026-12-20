<script lang="ts">
	import { onMount } from 'svelte';
	import { initViewport } from '$lib/viewport';
	import '../app.css';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { pageMeta, shareMeta, type PageSeo } from '$lib/seo/seo';

	let { children } = $props();

	const share = $derived({ origin: page.url.origin, pathname: page.url.pathname, siteName: m.app_name(), imageAlt: m.meta_image_alt(), locale: getLocale() });
	const landing = $derived({ title: m.landing_title(), description: m.landing_description() });
	const seo = $derived<PageSeo | undefined>(page.data.seo);
	const meta = $derived(seo ? pageMeta({ ...share, seo, fallback: landing }) : null);
	const tags = $derived(meta?.tags ?? shareMeta({ ...share, ...landing }));

	onMount(() => {
		return initViewport();
	});
</script>

<svelte:head>
	{#if meta}
		<title>{meta.title}</title>
		{#if meta.canonical}<link rel="canonical" href={meta.canonical} />{/if}
		{#each meta.alternates as alt (`${alt.hreflang}:${alt.href}`)}
			<link rel="alternate" hreflang={alt.hreflang} href={alt.href} />
		{/each}
		{#if meta.structured}{@html `<script type="application/ld+json">${meta.structured}</script>`}{/if}
	{/if}
	{#each tags as tag (tag.name ?? tag.property)}
		<meta name={tag.name} property={tag.property} content={tag.content} />
	{/each}
</svelte:head>

{@render children()}
