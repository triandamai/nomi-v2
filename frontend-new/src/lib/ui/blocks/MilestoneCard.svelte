<script lang="ts">
	type Props = {
		version?: string;
		title?: string;
		time?: string;
		duration?: string;
		current?: boolean;
		onHistory?: () => void;
	};

	let {
		version = 'v3',
		title = 'QRIS dynamic receipt & void order action',
		time = '14:04',
		duration = '2.4s',
		current = true,
		onHistory,
	}: Props = $props();
</script>

<div class="mc-card">
	<div class="mc-top">
		<span class="mc-ver">{version}</span>
		<span class="mc-title">{title}</span>
		{#if current}
			<span class="mc-current">Current</span>
		{/if}
	</div>
	<div class="mc-foot">
		<span class="mc-meta">{time} · {duration}</span>
		<button type="button" class="mc-link" onclick={() => onHistory?.()}>History</button>
	</div>
</div>

<style>
	.mc-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 8px;
		padding: 11px 12px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.mc-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.mc-ver {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		font-size: 11px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.mc-title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12.5px;
		font-weight: 500;
	}

	.mc-current {
		padding: 1px 7px;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 10.5px;
		font-weight: 600;
	}

	.mc-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.mc-meta {
		font-variant-numeric: tabular-nums;
	}

	.mc-link {
		border: 0;
		padding: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 11.5px;
		font-weight: 500;
		cursor: pointer;
	}
</style>
