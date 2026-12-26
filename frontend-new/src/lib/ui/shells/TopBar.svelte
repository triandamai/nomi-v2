<script lang="ts">
	import type { Snippet } from 'svelte';
	import { ChevronLeft } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		title?: string;
		subtitle?: string;
		surface?: 'frosted' | 'transparent';
		showBack?: boolean;
		onBack?: () => void;
		leading?: Snippet;
		trailing?: Snippet;
	};

	let {
		title,
		subtitle,
		surface = 'frosted',
		showBack = false,
		onBack,
		leading,
		trailing,
	}: Props = $props();
</script>

<header class="tb-bar" data-surface={surface}>
	<div class="tb-left">
		{#if showBack}
			<button type="button" class="tb-back" aria-label="Back" onclick={() => onBack?.()}>
				<Icon icon={ChevronLeft} size={18} />
			</button>
		{/if}
		{#if leading}
			{@render leading()}
		{/if}
		{#if title}
			<div class="tb-copy">
				<span class="tb-title">{title}</span>
				{#if subtitle}
					<span class="tb-sub">{subtitle}</span>
				{/if}
			</div>
		{/if}
	</div>
	{#if trailing}
		<div class="tb-right">
			{@render trailing()}
		</div>
	{/if}
</header>

<style>
	.tb-bar {
		display: flex;
		height: var(--nv-topbar-h);
		width: 100%;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding-inline: 16px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 90%, transparent);
		backdrop-filter: blur(12px);
	}

	.tb-bar[data-surface='transparent'] {
		border-bottom-color: transparent;
		background: transparent;
		backdrop-filter: none;
	}

	.tb-left,
	.tb-right {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.tb-right {
		flex-shrink: 0;
	}

	.tb-back {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		margin-inline-start: -6px;
		border-radius: 9px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		flex-shrink: 0;
	}

	.tb-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.tb-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14px;
		font-weight: var(--nv-weight-medium, 500);
	}

	.tb-sub {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}
</style>
