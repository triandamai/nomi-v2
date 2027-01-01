<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { learnHref, learnTitle, learnTree } from '$lib/domain/learn';
	import { createLearnPage } from '$lib/ui/learn/create';
	import LearnRows from '$lib/ui/learn/LearnRows.svelte';

	let { data } = $props();
	const tree = $derived(learnTree(data.learnPages));
	const sections = $derived(tree.filter((node) => node.children.length));
	const single = $derived(tree.filter((node) => !node.children.length).map((node) => node.page));
</script>

<svelte:head><title>Learn · Nomi Portal</title></svelte:head>

<div class="mx-auto w-full max-w-180 px-6 pt-12 pb-32 md:pt-20">
	{#if data.learnPages.length}
		<div class="flex items-center justify-between gap-4">
			<h1 class="text-phone-large font-medium tracking-display md:text-hero">Learn</h1>
			{#if data.canEditLearn}<Button variant="secondary" label="New page" iconStart={Plus} onclick={() => createLearnPage(null)} />{/if}
		</div>
		<p class="mt-2 text-phone leading-normal text-text-2">Lessons, prompts, playbooks and guides for the team.</p>
		{#each sections as section (section.page.id)}
			<section class="mt-10">
				<h2 class="mb-2 border-b border-border pb-2 text-phone-action font-medium">
					<a href={learnHref(section.page)} class="hover:underline hover:decoration-border-strong hover:underline-offset-4">{learnTitle(section.page)}</a>
				</h2>
				<LearnRows pages={section.children.map((node) => node.page)} />
			</section>
		{/each}
		{#if single.length}<div class="mt-10"><LearnRows pages={single} /></div>{/if}
	{:else}
		<div class="flex flex-col items-center gap-4 pt-24 text-center">
			<h1 class="text-heading font-medium">Nothing to learn here yet</h1>
			{#if data.canEditLearn}
				<Button label="Write the first page" onclick={() => createLearnPage(null)} />
			{:else}
				<p class="text-ui text-text-2">Pages show up here once someone with edit access adds them.</p>
			{/if}
		</div>
	{/if}
</div>
