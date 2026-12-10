<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		variant?: 'elevated' | 'subtle' | 'ghost';
		padding?: 'none' | 'sm' | 'md' | 'lg';
		radius?: 'md' | 'lg' | 'xl';
		href?: string;
		onclick?: (event: MouseEvent) => void;
		class?: string;
		children: Snippet;
	};
	let { variant = 'elevated', padding = 'md', radius = 'lg', href, onclick, class: className, children }: Props = $props();
</script>

{#if href}
	<a
		{href}
		class={[
			'block cursor-pointer text-start transition-surface select-none focus-visible:outline-2 focus-visible:outline-accent active:scale-99',
			radius === 'md' && 'rounded-md',
			radius === 'lg' && 'rounded-lg',
			radius === 'xl' && 'rounded-xl',
			padding === 'sm' && 'p-3',
			padding === 'md' && 'p-5',
			padding === 'lg' && 'p-6',
			variant === 'elevated' && 'bg-surface shadow-card hover:shadow-card-hover',
			variant === 'subtle' && 'bg-surface-subtle hover:bg-surface-hover',
			variant === 'ghost' && 'bg-transparent hover:bg-surface-hover',
			className,
		]}>{@render children()}</a
	>
{:else if onclick}
	<button
		type="button"
		{onclick}
		class={[
			'block w-full cursor-pointer text-start transition-surface select-none focus-visible:outline-2 focus-visible:outline-accent active:scale-99',
			radius === 'md' && 'rounded-md',
			radius === 'lg' && 'rounded-lg',
			radius === 'xl' && 'rounded-xl',
			padding === 'sm' && 'p-3',
			padding === 'md' && 'p-5',
			padding === 'lg' && 'p-6',
			variant === 'elevated' && 'bg-surface shadow-card hover:shadow-card-hover',
			variant === 'subtle' && 'bg-surface-subtle hover:bg-surface-hover',
			variant === 'ghost' && 'bg-transparent hover:bg-surface-hover',
			className,
		]}>{@render children()}</button
	>
{:else}
	<div
		class={[
			'block text-start transition-surface',
			radius === 'md' && 'rounded-md',
			radius === 'lg' && 'rounded-lg',
			radius === 'xl' && 'rounded-xl',
			padding === 'sm' && 'p-3',
			padding === 'md' && 'p-5',
			padding === 'lg' && 'p-6',
			variant === 'elevated' && 'bg-surface shadow-card',
			variant === 'subtle' && 'bg-surface-subtle',
			variant === 'ghost' && 'bg-transparent',
			className,
		]}
	>
		{@render children()}
	</div>
{/if}
