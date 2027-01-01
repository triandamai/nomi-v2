<script lang="ts">
	import { learnHref, learnTitle, type LearnPageMeta } from '$lib/domain/learn';
	import { LEARN_ICON } from './icons';

	let { pages }: { pages: LearnPageMeta[] } = $props();
</script>

<ul class="-mx-2 flex flex-col">
	{#each pages as page (page.id)}
		{@const Icon = LEARN_ICON[page.icon].icon}
		<li>
			<a href={learnHref(page)} class="flex min-h-9 items-center gap-2.5 rounded-sm px-2 py-1.5 text-phone leading-normal text-text hover:bg-surface-2/60 pointer-coarse:min-h-11">
				<Icon size={17} strokeWidth={1.75} class="shrink-0 text-text-3" />
				<span class="underline decoration-border underline-offset-4">{learnTitle(page)}</span>
			</a>
		</li>
	{/each}
</ul>
