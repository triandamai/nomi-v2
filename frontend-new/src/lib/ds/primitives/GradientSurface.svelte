<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		variant?: 'aura' | 'aura-subtle' | 'active-ring';
		radius?: 'sm' | 'md' | 'lg' | 'xl' | 'full';
		padding?: 'none' | 'sm' | 'md' | 'lg';
		active?: boolean;
		class?: string;
		children: Snippet;
	};
	let { variant = 'aura-subtle', radius = 'lg', padding = 'md', active = false, class: className, children }: Props = $props();
</script>

{#if variant === 'active-ring'}
	<div
		class={[
			'relative overflow-hidden p-px transition-surface',
			radius === 'sm' && 'rounded-sm',
			radius === 'md' && 'rounded-md',
			radius === 'lg' && 'rounded-lg',
			radius === 'xl' && 'rounded-xl',
			radius === 'full' && 'rounded-full',
			active ? 'shadow-composer' : 'bg-border shadow-card',
			className,
		]}
	>
		{#if active}
			<span aria-hidden="true" class="aura-ring-spin pointer-events-none absolute -inset-full will-change-transform"></span>
		{/if}
		<div
			class={[
				'relative bg-surface',
				radius === 'sm' && 'rounded-xs',
				radius === 'md' && 'rounded-sm',
				radius === 'lg' && 'rounded-md',
				radius === 'xl' && 'rounded-lg',
				radius === 'full' && 'rounded-full',
				padding === 'sm' && 'p-3',
				padding === 'md' && 'p-5',
				padding === 'lg' && 'p-6',
			]}
		>
			{@render children()}
		</div>
	</div>
{:else}
	<div
		class={[
			'relative overflow-hidden',
			radius === 'sm' && 'rounded-sm',
			radius === 'md' && 'rounded-md',
			radius === 'lg' && 'rounded-lg',
			radius === 'xl' && 'rounded-xl',
			radius === 'full' && 'rounded-full',
			padding === 'sm' && 'p-3',
			padding === 'md' && 'p-5',
			padding === 'lg' && 'p-6',
			variant === 'aura' ? 'bg-aura' : 'bg-aura-subtle',
			className,
		]}
	>
		{@render children()}
	</div>
{/if}
