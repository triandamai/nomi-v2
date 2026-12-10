<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		title: string;
		meta?: string;
		actions?: Snippet;
		after?: Snippet;
	};
	let { title, meta, actions, after }: Props = $props();
</script>

<div class="flex min-w-0 items-center justify-between gap-3">
	<div class="flex min-w-0 items-center gap-2.5">
		<span class="shrink-0 text-title font-medium text-text">{title}</span>
		{#if meta}
			<span class="truncate text-caption text-text-3 tabular-nums">{meta}</span>
		{/if}
		{#if after}{@render after()}{/if}
	</div>
	{#if actions}<div class="flex shrink-0 items-center gap-2">{@render actions()}</div>{/if}
</div>
