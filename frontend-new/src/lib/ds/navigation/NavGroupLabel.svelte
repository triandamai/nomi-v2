<script lang="ts">
	import type { Snippet } from 'svelte';

	let { label, children }: { label: string; children?: Snippet } = $props();
</script>

{#if children}
	<div class="flex items-center gap-1.5 px-2.5 pt-4 pb-1.5">
		<p class="m-0 min-w-0 flex-1 text-micro font-medium text-text-3">{label}</p>
		{@render children()}
	</div>
{:else}
	<p class="m-0 px-2.5 pt-4 pb-1.5 text-micro font-medium text-text-3">{label}</p>
{/if}
