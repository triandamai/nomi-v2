<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		level?: 1 | 2 | 3 | 4;
		size?: 'hero' | 'display' | 'heading' | 'title';
		tone?: 'default' | 'secondary';
		class?: string;
		children: Snippet;
	};
	let { level = 2, size = 'heading', tone = 'default', class: className, children }: Props = $props();
</script>

<svelte:element
	this={`h${level}`}
	class={[
		'm-0 font-sans font-semibold text-balance',
		size === 'hero' && 'text-hero',
		size === 'display' && 'text-display',
		size === 'heading' && 'text-heading',
		size === 'title' && 'text-title',
		tone === 'default' && 'text-text',
		tone === 'secondary' && 'text-text-2',
		className,
	]}>{@render children()}</svelte:element
>
