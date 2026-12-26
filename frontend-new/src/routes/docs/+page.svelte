<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { bySection, docHref, type DocListed } from '$lib/documentation/docs';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';

	let { data } = $props();

	const locale = $derived({ locale: data.lang });
	const sections = $derived(bySection(data.all ?? []));
	const failed = $derived(data.query ? data.found === null : data.all === null);
</script>

{#snippet list(articles: DocListed[])}
	{#each articles as article (article.slug)}
		<SettingRow title={article.title} hint={article.excerpt} href={docHref(article.slug, data.lang)} />
	{/each}
{/snippet}

<div class="dl-list">
	<h1>{data.query ? m.docs_results({ query: data.query }, locale) : m.account_docs({}, locale)}</h1>
	{#if failed}
		<p role="alert">{m.docs_failed({}, locale)}</p>
	{:else if data.query}
		{#if data.found?.length}<SettingsGroup title={m.docs_articles({}, locale)}>{@render list(data.found)}</SettingsGroup>{:else}<p>{m.docs_none({}, locale)}</p>{/if}
	{:else if sections.length}
		{#each sections as section (section.name)}
			<SettingsGroup title={section.name || m.docs_articles({}, locale)}>{@render list(section.articles)}</SettingsGroup>
		{/each}
	{:else}
		<p>{m.docs_empty({}, locale)}</p>
	{/if}
</div>

<style>
	.dl-list {
		display: flex;
		flex-direction: column;
		gap: 28px;
	}

	h1 {
		margin: 0;
		font-size: 24px;
		font-weight: 600;
		letter-spacing: -0.01em;
		overflow-wrap: anywhere;
	}

	p {
		margin: 0;
		color: var(--nv-text-2);
	}
</style>
