<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		as?: 'p' | 'span' | 'div';
		size?: 'body' | 'ui';
		tone?: 'default' | 'secondary' | 'tertiary' | 'accent' | 'danger';
		weight?: 'regular' | 'medium' | 'semibold';
		prose?: boolean;
		tabular?: boolean;
		class?: string;
		children: Snippet;
	};
	let { as = 'p', size = 'ui', tone = 'default', weight = 'regular', prose = false, tabular = false, class: className, children }: Props = $props();
</script>

<svelte:element
	this={as}
	class={[
		'm-0 font-sans text-pretty',
		size === 'body' && 'text-body',
		size === 'ui' && 'text-ui',
		tone === 'default' && 'text-text',
		tone === 'secondary' && 'text-text-2',
		tone === 'tertiary' && 'text-text-3',
		tone === 'accent' && 'text-accent',
		tone === 'danger' && 'text-danger',
		weight === 'regular' && 'font-normal',
		weight === 'medium' && 'font-medium',
		weight === 'semibold' && 'font-semibold',
		prose && 'max-w-prose',
		tabular && 'tabular-nums',
		className,
	]}>{@render children()}</svelte:element
>
