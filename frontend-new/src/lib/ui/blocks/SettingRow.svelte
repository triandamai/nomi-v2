<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronRight } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		title: string;
		hint?: string;
		href?: string;
		onclick?: () => void;
		media?: Snippet;
		control?: Snippet;
	};

	let { title, hint, href, onclick, media, control }: Props = $props();
	const opens = $derived(!!href || !!onclick);
</script>

<svelte:element this={href ? 'a' : onclick ? 'button' : 'div'} class="sr-row" class:sr-opens={opens} {href} type={onclick && !href ? 'button' : undefined} role={undefined} {onclick}>
	{@render media?.()}
	<div class="sr-copy">
		<span class="sr-title">{title}</span>
		{#if hint}
			<span class="sr-hint">{hint}</span>
		{/if}
	</div>
	{#if control || opens}
		<div class="sr-ctrl">
			{@render control?.()}
			{#if opens}<span class="sr-go"><Icon icon={ChevronRight} size={16} /></span>{/if}
		</div>
	{/if}
</svelte:element>

<style>
	.sr-row {
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 14px 16px;
		border: 0;
		border-bottom: 1px solid var(--nv-border);
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: start;
		text-decoration: none;
	}

	.sr-row:last-child {
		border-bottom: 0;
	}

	.sr-opens {
		cursor: pointer;
	}

	.sr-opens:focus-visible {
		border-radius: var(--nv-r-sm);
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.sr-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.sr-title {
		overflow-wrap: anywhere;
		font-size: 13.5px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.sr-hint {
		overflow-wrap: anywhere;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.sr-ctrl {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.sr-go {
		display: inline-flex;
		color: var(--nv-text-3);
	}

	@media (hover: hover) and (pointer: fine) {
		.sr-opens:hover .sr-go {
			color: var(--nv-text);
		}
	}
</style>
