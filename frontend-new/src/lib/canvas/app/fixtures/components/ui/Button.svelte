<script lang="ts">
	import type { Snippet } from 'svelte';

	let { class: className = '', children }: { class?: string; children: Snippet } = $props();
</script>

<button type="button" class={`px-4 ${className}`}>{@render children()}</button>
