<script lang="ts">
	import type { Component } from 'svelte';
	import { LoaderCircle, type LucideProps } from '@lucide/svelte';
	import Icon from '../foundations/Icon.svelte';

	type Props = {
		label: string;
		variant?: 'primary' | 'inverse' | 'secondary' | 'ghost' | 'ghost-danger' | 'danger';
		size?: 'sm' | 'md';
		iconStart?: Component<LucideProps>;
		iconEnd?: Component<LucideProps>;
		loading?: boolean;
		disabled?: boolean;
		href?: string;
		external?: boolean;
		type?: 'button' | 'submit' | 'reset';
		onclick?: (event: MouseEvent) => void;
		class?: string;
		[attribute: `data-${string}`]: unknown;
		[attribute: `aria-${string}`]: unknown;
	};
	let {
		label,
		variant = 'primary',
		size = 'md',
		iconStart,
		iconEnd,
		loading = false,
		disabled = false,
		href,
		external = false,
		type = 'button',
		onclick,
		class: className,
		...rest
	}: Props = $props();

	const leading = $derived(loading ? LoaderCircle : iconStart);
	const hasEnd = $derived(Boolean(iconEnd && !loading));
</script>

{#snippet content()}
	{#if leading}
		<span class={['inline-flex shrink-0', variant === 'secondary' && 'text-text-2', variant === 'ghost' && 'text-text-3', loading && 'animate-spin motion-reduce:animate-none']}>
			<Icon icon={leading} size={14} />
		</span>
	{/if}
	<span>{label}</span>
	{#if iconEnd && !loading}
		<span class={['inline-flex shrink-0', variant === 'secondary' && 'text-text-2', variant === 'ghost' && 'text-text-3']}>
			<Icon icon={iconEnd} size={14} />
		</span>
	{/if}
{/snippet}

{#if href}
	<a
		{href}
		target={external ? '_blank' : undefined}
		rel={external ? 'noopener noreferrer' : undefined}
		{...rest}
		class={[
			'inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 rounded-sm font-medium whitespace-nowrap outline-offset-2 transition-press select-none active:scale-97 focus-visible:outline-2 focus-visible:outline-accent pointer-coarse:min-h-11 data-focus:outline-2 data-focus:outline-accent',
			size === 'sm' ? 'h-8 text-caption' : 'h-9 text-ui',
			leading && !hasEnd ? 'ps-3 pe-3.5' : hasEnd && !leading ? 'ps-3.5 pe-3' : 'px-3.5',
			variant === 'primary' && 'bg-accent text-accent-ink shadow-card hover:opacity-92 data-hover:opacity-92',
			variant === 'inverse' && 'bg-text text-bg shadow-card hover:opacity-90 data-hover:opacity-90',
			variant === 'secondary' && 'bg-surface text-text shadow-card hover:bg-surface-subtle hover:shadow-card-hover active:bg-surface-2 data-active:bg-surface-2 data-hover:bg-surface-subtle',
			variant === 'ghost' && 'text-text-2 hover:bg-surface-2 hover:text-text data-hover:bg-surface-2 data-hover:text-text',
			variant === 'ghost-danger' && 'text-danger hover:bg-danger-bg data-hover:bg-danger-bg',
			variant === 'danger' && 'border border-danger-border bg-danger-bg text-danger hover:border-danger data-hover:border-danger',
			className,
		]}>{@render content()}</a
	>
{:else}
	<button
		{type}
		{onclick}
		disabled={disabled || loading}
		aria-busy={loading || undefined}
		{...rest}
		class={[
			'inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 rounded-sm font-medium whitespace-nowrap outline-offset-2 transition-press select-none enabled:active:scale-97 focus-visible:outline-2 focus-visible:outline-accent disabled:cursor-default pointer-coarse:min-h-11 data-focus:outline-2 data-focus:outline-accent',
			size === 'sm' ? 'h-8 text-caption' : 'h-9 text-ui',
			leading && !hasEnd ? 'ps-3 pe-3.5' : hasEnd && !leading ? 'ps-3.5 pe-3' : 'px-3.5',
			variant === 'primary' && 'bg-accent text-accent-ink shadow-card hover:enabled:opacity-92 data-hover:opacity-92',
			variant === 'inverse' && 'bg-text text-bg shadow-card hover:enabled:opacity-90 data-hover:opacity-90',
			variant === 'secondary' && 'bg-surface text-text shadow-card hover:enabled:bg-surface-subtle hover:enabled:shadow-card-hover active:enabled:bg-surface-2 data-active:bg-surface-2 data-hover:bg-surface-subtle',
			variant === 'ghost' && 'text-text-2 hover:enabled:bg-surface-2 hover:enabled:text-text data-hover:bg-surface-2 data-hover:text-text',
			variant === 'ghost-danger' && 'text-danger hover:enabled:bg-danger-bg data-hover:bg-danger-bg',
			variant === 'danger' && 'border border-danger-border bg-danger-bg text-danger hover:enabled:border-danger data-hover:border-danger',
			disabled && !loading && 'opacity-45',
			className,
		]}>{@render content()}</button
	>
{/if}
