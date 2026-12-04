<script lang="ts">
	import LegalDocumentView from '$lib/legal/LegalDocumentView.svelte';

	let { data } = $props();
</script>

<svelte:head>
	<title>{data.title} {data.version} · Nomi</title>
	<meta name="description" content={data.summary} />
	<meta name="robots" content="noindex" />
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
