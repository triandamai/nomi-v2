<script lang="ts">
	import type { Component } from 'svelte';
	import type { LucideProps } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';

	type Props = {
		icon: Component<LucideProps>;
		label: string;
		iconSize?: 16 | 14;
		variant?: 'outline' | 'ghost' | 'send';
		disabled?: boolean;
		type?: 'button' | 'submit';
		onclick?: (event: MouseEvent) => void;
		class?: string;
		[attribute: `data-${string}`]: unknown;
		[attribute: `aria-${string}`]: unknown;
	};
	let { icon, label, iconSize = 16, variant = 'outline', disabled = false, type = 'button', onclick, class: className, ...rest }: Props = $props();
</script>

<button
	{type}
	{onclick}
	{disabled}
	aria-label={label}
	{...rest}
	class={[
		'inline-flex size-8.5 shrink-0 cursor-pointer items-center justify-center rounded-sm outline-offset-2 transition-press select-none enabled:active:scale-95 focus-visible:outline-2 focus-visible:outline-accent disabled:cursor-default pointer-coarse:size-11 data-focus:outline-2 data-focus:outline-accent',
		variant === 'outline' && 'bg-surface text-text-2 shadow-card hover:enabled:bg-surface-subtle hover:enabled:text-text data-hover:bg-surface-subtle',
		variant === 'ghost' && 'text-text-3 hover:enabled:bg-surface-2 hover:enabled:text-text data-hover:bg-surface-2',
		variant === 'send' && 'rounded-full bg-accent text-accent-ink shadow-card hover:enabled:opacity-92 disabled:bg-surface-2 disabled:text-text-3 disabled:shadow-none',
		className,
	]}
>
	<Icon {icon} size={iconSize} />
</button>
