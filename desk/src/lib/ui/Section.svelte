<script lang="ts">
	import type { Snippet } from 'svelte';
	let { title, sub, action, children }: { title: string; sub?: string; action?: Snippet; children: Snippet } = $props();
</script>

<section class="flex min-w-0 flex-col gap-2.5">
	<div class="flex items-baseline justify-between gap-3">
		<div class="flex min-w-0 items-baseline gap-2">
			<h2 class="text-body font-medium text-text">{title}</h2>
			{#if sub}<span class="truncate text-caption text-text-3">{sub}</span>{/if}
		</div>
		{@render action?.()}
	</div>
	{@render children()}
</section>
