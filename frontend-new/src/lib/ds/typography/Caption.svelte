<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		as?: 'p' | 'span';
		size?: 'caption' | 'micro';
		tone?: 'secondary' | 'tertiary' | 'danger' | 'accent';
		tabular?: boolean;
		class?: string;
		children: Snippet;
	};
	let { as = 'p', size = 'caption', tone = 'tertiary', tabular = false, class: className, children }: Props = $props();
</script>

<svelte:element
	this={as}
	class={[
		'm-0 font-sans text-pretty',
		size === 'caption' && 'text-caption',
		size === 'micro' && 'text-micro',
		tone === 'secondary' && 'text-text-2',
		tone === 'tertiary' && 'text-text-3',
		tone === 'danger' && 'text-danger',
		tone === 'accent' && 'text-accent',
		tabular && 'tabular-nums',
		className,
	]}>{@render children()}</svelte:element
>
