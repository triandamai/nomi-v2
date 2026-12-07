<script lang="ts">
	import type { Snippet } from 'svelte';
	let { title, sub, actions }: { title: string; sub?: string; actions?: Snippet } = $props();
</script>

<svelte:head><title>{title} · Nomi Portal</title></svelte:head>

<header class="mb-8 flex flex-wrap items-end justify-between gap-4">
	<div class="flex min-w-0 flex-col gap-1.5">
		<h1 class="text-display font-semibold tracking-display text-text">{title}</h1>
		{#if sub}<p class="text-ui leading-normal text-text-2">{sub}</p>{/if}
	</div>
	{#if actions}<div class="flex flex-wrap items-center gap-2">{@render actions()}</div>{/if}
</header>
