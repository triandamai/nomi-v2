<script lang="ts">
	import { page } from '$app/state';
	import { absoluteUrl } from '$lib/seo/seo';
	import LegalDocumentView from '$lib/legal/LegalDocumentView.svelte';

	let { data } = $props();
</script>

<svelte:head>
	<link rel="alternate" hreflang="id" href={absoluteUrl(page.url.origin, data.hrefs.id)} />
	<link rel="alternate" hreflang="en" href={absoluteUrl(page.url.origin, data.hrefs.en)} />
	<link rel="alternate" hreflang="x-default" href={absoluteUrl(page.url.origin, data.hrefs.id)} />
</svelte:head>

<LegalDocumentView
	lang={data.lang}
	title={data.title}
	summary={data.summary}
	version={data.version}
	effective={data.effective}
	updated={data.updated}
	html={data.html}
	toc={data.toc}
	pdf={data.pdf}
	hrefs={data.hrefs}
	documents={data.documents}
	history={data.history}
	older={data.older}
/>
