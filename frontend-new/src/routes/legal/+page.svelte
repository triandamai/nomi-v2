<script lang="ts">
	import { page } from '$app/state';
	import { absoluteUrl } from '$lib/seo/seo';
	import LegalHubView from '$lib/legal/LegalHubView.svelte';

	let { data } = $props();
</script>

<svelte:head>
	<link rel="alternate" hreflang="id" href={absoluteUrl(page.url.origin, '/legal')} />
	<link rel="alternate" hreflang="en" href={absoluteUrl(page.url.origin, '/legal?lang=en')} />
	<link rel="alternate" hreflang="x-default" href={absoluteUrl(page.url.origin, '/legal')} />
</svelte:head>

<LegalHubView lang={data.lang} hrefs={{ id: '/legal', en: '/legal?lang=en' }} documents={data.documents} />
