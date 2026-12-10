<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = { id: string; title: string; description?: string; children: Snippet };
	let { id, title, description, children }: Props = $props();
</script>

<section {id} aria-labelledby="{id}-title" class="flex scroll-mt-14 flex-col gap-3">
	<header class="flex flex-col gap-1">
		<h2 id="{id}-title" class="m-0 text-title font-semibold text-balance text-text">{title}</h2>
		{#if description}<p class="m-0 text-caption text-pretty text-text-3">{description}</p>{/if}
	</header>
	<div class="flex flex-col overflow-hidden rounded-lg bg-surface shadow-card">{@render children()}</div>
</section>
