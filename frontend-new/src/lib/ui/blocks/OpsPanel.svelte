<script lang="ts">
	import { RotateCcw } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';

	type PanelKind = 'deployments' | 'monitor' | 'database';

	type Props = {
		kind?: PanelKind;
		onRollback?: (version: string) => void;
	};

	let { kind = 'deployments', onRollback }: Props = $props();
</script>

<div class="op-wrap">
	{#if kind === 'deployments'}
		<div class="op-list">
			{#each [
				{ ver: 'v3', title: 'QRIS dynamic receipt & void order', time: '14:04 · 2.4s', live: true },
				{ ver: 'v2', title: 'Add Matcha Oat Latte & inventory count', time: '11:20 · 2.1s', live: false },
				{ ver: 'v1', title: 'Initial Warung Kopi POS scaffold', time: 'Yesterday · 3.0s', live: false },
			] as item (item.ver)}
				<div class="op-row">
					<span class="op-ver">{item.ver}</span>
					<div class="op-copy">
						<span class="op-title">{item.title}</span>
						<span class="op-sub">{item.time}</span>
					</div>
					{#if item.live}
						<Badge tone="accent" dot>Live</Badge>
					{:else}
						<button type="button" class="op-btn" onclick={() => onRollback?.(item.ver)}>
							<Icon icon={RotateCcw} size={12} />
							<span>Rollback</span>
						</button>
					{/if}
				</div>
			{/each}
		</div>
	{:else if kind === 'monitor'}
		<div class="op-stats">
			<div class="op-stat">
				<span>Requests (24h)</span>
				<strong>1,482</strong>
			</div>
			<div class="op-stat">
				<span>Median latency</span>
				<strong>42 ms</strong>
			</div>
			<div class="op-stat">
				<span>Error rate</span>
				<strong>0.00%</strong>
			</div>
		</div>
	{:else}
		<div class="op-table-wrap" tabindex="0" role="region" aria-label="Orders table">
			<table class="op-table">
				<thead>
					<tr>
						<th>Order</th>
						<th>Customer</th>
						<th>Method</th>
						<th>Total</th>
					</tr>
				</thead>
				<tbody>
					<tr>
						<td>#0048</td>
						<td>Dina R.</td>
						<td>QRIS</td>
						<td>Rp 76.000</td>
					</tr>
					<tr>
						<td>#0047</td>
						<td>Raka P.</td>
						<td>Cash</td>
						<td>Rp 48.000</td>
					</tr>
				</tbody>
			</table>
		</div>
	{/if}
</div>

<style>
	.op-wrap {
		width: 100%;
		container-type: inline-size;
	}

	.op-list {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.op-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.op-row:last-child {
		border-bottom: 0;
	}

	.op-ver {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 26px;
		border-radius: 7px;
		background: var(--nv-surface-2);
		font-size: 12px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.op-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.op-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: 600;
	}

	.op-sub {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.op-btn {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		padding: 0 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.op-stats {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	.op-stat {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.op-stat span {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.op-stat strong {
		font-size: 20px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.op-table-wrap {
		overflow-x: auto;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.op-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}

	.op-table th,
	.op-table td {
		padding: 10px 12px;
		text-align: start;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.op-table th {
		font-size: 11.5px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.op-table tbody tr:last-child td {
		border-bottom: 0;
	}

	@container (max-width: 480px) {
		.op-stats {
			grid-template-columns: 1fr;
		}
	}
</style>
