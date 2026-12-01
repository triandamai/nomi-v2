<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, subtitle, children }: { title: string; subtitle?: string; children: Snippet } = $props();
</script>

<main class="flex min-h-full items-center justify-center bg-bg px-4 py-10">
	<div class="flex w-full max-w-90 flex-col gap-6">
		<div class="flex items-center gap-2">
			<img src="/favicon.svg" alt="" class="size-6" />
			<span class="text-body font-semibold tracking-wordmark text-text">nomi</span>
			<span class="text-body text-text-3">desk</span>
		</div>
		<div class="flex flex-col gap-1.5">
			<h1 class="text-heading font-semibold text-text">{title}</h1>
			{#if subtitle}<p class="text-ui leading-normal text-text-2">{subtitle}</p>{/if}
		</div>
		{@render children()}
	</div>
</main>
