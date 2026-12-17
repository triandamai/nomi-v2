<script lang="ts">
	import { ArrowUpRight } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		plan?: string;
		percent?: number;
		usageText?: string;
		usageLabel?: string;
		resetDate?: string;
		manageLabel?: string;
		onclick?: () => void;
	};

	let {
		plan = 'Starter plan',
		percent = 62,
		usageText,
		usageLabel,
		resetDate = 'Resets 1 Oct',
		manageLabel = 'Manage',
		onclick,
	}: Props = $props();
</script>

<button type="button" class="pc-card" {onclick}>
	<div class="pc-top">
		<span class="pc-title">{plan}</span>
		<span class="pc-manage">
			<span>{manageLabel}</span>
			<Icon icon={ArrowUpRight} size={12} />
		</span>
	</div>
	<div class="pc-track" aria-hidden="true">
		<span class="pc-fill" style:width="{Math.max(0, Math.min(100, percent))}%"></span>
	</div>
	<div class="pc-meta">
		<span class="pc-usage">{usageText ?? usageLabel ?? `${percent}% credits used`}</span>
		{#if resetDate}
			<span class="pc-reset">{resetDate}</span>
		{/if}
	</div>
</button>

<style>
	.pc-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 9px;
		padding: 12px 13px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		box-shadow: var(--nv-specular);
		transition: border-color 120ms ease, background 120ms ease;
	}

	@media (hover: hover) {
		.pc-card:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-hover);
		}
	}

	.pc-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.pc-title {
		font-size: 12.5px;
		font-weight: 600;
	}

	.pc-manage {
		display: inline-flex;
		align-items: center;
		gap: 3px;
		font-size: 11.5px;
		color: var(--nv-text-2);
	}

	.pc-track {
		height: 5px;
		width: 100%;
		overflow: hidden;
		border-radius: 999px;
		background: var(--nv-surface-2);
	}

	.pc-fill {
		display: block;
		height: 100%;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.pc-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 11.5px;
		font-variant-numeric: tabular-nums;
	}

	.pc-usage {
		color: var(--nv-accent-text);
		font-weight: 500;
	}

	.pc-reset {
		color: var(--nv-text-3);
	}
</style>
