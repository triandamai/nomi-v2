<script lang="ts">
	import LegalDocumentView from '$lib/legal/LegalDocumentView.svelte';

	let { data } = $props();
</script>

<svelte:head>
	<title>{data.title} · Nomi</title>
	<meta name="description" content={data.summary} />
	<link rel="alternate" hreflang="id" href={data.hrefs.id} />
	<link rel="alternate" hreflang="en" href={data.hrefs.en} />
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
