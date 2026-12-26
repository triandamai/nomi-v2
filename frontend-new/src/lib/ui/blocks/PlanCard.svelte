<script lang="ts">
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
		</span>
	</div>
	<div class="pc-track" aria-hidden="true">
		<span class="pc-fill" style:transform="scaleX({Math.max(0, Math.min(100, percent)) / 100})"></span>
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
		gap: 8px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		box-shadow: var(--nv-specular);
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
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
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
	}

	.pc-manage {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.pc-track {
		height: 4px;
		width: 100%;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.pc-fill {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transform-origin: left center;
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.pc-meta {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: var(--nv-text-sm);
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
