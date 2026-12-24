<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import Prose from '$lib/ui/primitives/Prose.svelte';

	let { data } = $props();

	const updated = $derived(new Intl.DateTimeFormat(data.lang === 'id' ? 'id-ID' : 'en-GB', { day: 'numeric', month: 'short', year: 'numeric' }).format(new Date(data.article.updated)));
</script>

<article lang={data.article.language}>
	<h1>{data.article.title}</h1>
	<p>{m.legal_updated({ date: updated }, { locale: data.lang })}</p>
	<Prose html={data.html} size="article" />
</article>

<style>
	article {
		max-width: 640px;
	}

	h1 {
		margin: 0 0 8px;
		font-size: 28px;
		font-weight: 600;
		letter-spacing: -0.02em;
		line-height: 1.2;
		text-wrap: balance;
	}

	p {
		margin: 0 0 28px;
		color: var(--nv-text-3);
		font-size: 13px;
	}
</style>
