<script lang="ts">
	import { RotateCcw } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '../primitives/Badge.svelte';
	import Segmented from '../primitives/Segmented.svelte';
	import StateBanner from './StateBanner.svelte';

	export type OpsPanelKind = 'deployments' | 'monitor' | 'database';
	export type OpsPanelState = 'populated' | 'empty' | 'loading' | 'error';
	export type OpsRange = '1h' | '24h' | '7d';

	export type OpsDeployment = {
		id: string;
		version: string;
		title: string;
		meta: string;
		status: 'live' | 'previous' | 'failed';
	};

	export type OpsMetric = {
		label: string;
		value: string;
		delta?: string;
		tone?: 'neutral' | 'accent' | 'warn' | 'danger';
	};

	export type OpsDatabaseTable = {
		caption?: string;
		columns: string[];
		rows: (string | number)[][];
	};

	const DEFAULT_DEPLOYMENTS: OpsDeployment[] = [
		{ id: 'v3', version: 'v3', title: 'QRIS dynamic receipt & void order', meta: '14:04 · 2.4s', status: 'live' },
		{ id: 'v2', version: 'v2', title: 'Add Matcha Oat Latte & inventory count', meta: '11:20 · 2.1s', status: 'previous' },
		{ id: 'v1', version: 'v1', title: 'Initial Warung Kopi POS scaffold', meta: 'Yesterday · 3.0s', status: 'previous' },
	];

	const DEFAULT_MONITOR: OpsMetric[] = [
		{ label: 'Requests (24h)', value: '1,482' },
		{ label: 'Median latency', value: '42 ms' },
		{ label: 'Error rate', value: '0.00%' },
	];

	const DEFAULT_DATABASE: OpsDatabaseTable = {
		caption: 'Orders table',
		columns: ['Order', 'Customer', 'Method', 'Total'],
		rows: [
			['#0048', 'Dina R.', 'QRIS', 'Rp 76.000'],
			['#0047', 'Raka P.', 'Cash', 'Rp 48.000'],
		],
	};

	const RANGE_OPTIONS = [
		{ value: '1h', label: '1h' },
		{ value: '24h', label: '24h' },
		{ value: '7d', label: '7d' },
	];

	type Props = {
		kind?: OpsPanelKind;
		state?: OpsPanelState;
		deployments?: OpsDeployment[];
		monitor?: OpsMetric[];
		database?: OpsDatabaseTable;
		range?: OpsRange;
		emptyTitle?: string;
		emptyDetail?: string;
		emptyActionLabel?: string;
		errorTitle?: string;
		errorDetail?: string;
		retryLabel?: string;
		rollbackLabel?: string;
		onRetry?: () => void;
		onEmptyAction?: () => void;
		onRollback?: (version: string) => void;
		onRangeChange?: (range: OpsRange) => void;
		class?: string;
	};

	let {
		kind = 'deployments',
		state: panelState = 'populated',
		deployments,
		monitor,
		database,
		range = $bindable<OpsRange>('24h'),
		emptyTitle,
		emptyDetail,
		emptyActionLabel,
		errorTitle,
		errorDetail,
		retryLabel = 'Try again',
		rollbackLabel = 'Rollback',
		onRetry,
		onEmptyAction,
		onRollback,
		onRangeChange,
		class: className = '',
	}: Props = $props();

	const resolvedDeployments = $derived(deployments === undefined ? DEFAULT_DEPLOYMENTS : deployments);
	const resolvedMonitor = $derived(monitor === undefined ? DEFAULT_MONITOR : monitor);
	const resolvedDatabase = $derived(database === undefined ? DEFAULT_DATABASE : database);

	const isEmptyData = $derived(
		kind === 'deployments'
			? resolvedDeployments.length === 0
			: kind === 'monitor'
				? resolvedMonitor.length === 0
				: resolvedDatabase.rows.length === 0,
	);

	const effectiveState = $derived<OpsPanelState>(
		panelState === 'loading' || panelState === 'error'
			? panelState
			: panelState === 'empty' || isEmptyData
				? 'empty'
				: 'populated',
	);

	const defaultEmptyTitle = $derived(
		kind === 'deployments'
			? 'No deployments yet'
			: kind === 'monitor'
				? 'No activity recorded yet'
				: 'No rows in this table yet',
	);

	const defaultEmptyDetail = $derived(
		kind === 'deployments'
			? 'Publish your app to track live releases and roll back anytime.'
			: kind === 'monitor'
				? 'Usage and response speed appear once visitors open your app.'
				: 'New records will show up here as your app saves data.',
	);

	function handleRange(next: string) {
		const typed = next as OpsRange;
		range = typed;
		onRangeChange?.(typed);
	}

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<div class={`op-wrap ${className}`.trim()}>
	{#if kind === 'monitor' && onRangeChange}
		<div class="op-range-bar">
			<Segmented
				options={RANGE_OPTIONS}
				value={range}
				ariaLabel="Monitor time range"
				size="sm"
				onchange={handleRange}
			/>
		</div>
	{/if}

	{#if effectiveState === 'loading'}
		<StateBanner kind="loading" />
	{:else if effectiveState === 'error'}
		<StateBanner
			kind="error"
			title={errorTitle ?? 'Could not load this view'}
			detail={errorDetail ?? 'Try again in a moment.'}
			actionLabel={onRetry ? retryLabel : undefined}
			onAction={onRetry}
		/>
	{:else if effectiveState === 'empty'}
		<StateBanner
			kind="empty"
			title={emptyTitle ?? defaultEmptyTitle}
			detail={emptyDetail ?? defaultEmptyDetail}
			actionLabel={emptyActionLabel}
			onAction={onEmptyAction}
		/>
	{:else if kind === 'deployments'}
		<div class="op-list">
			{#each resolvedDeployments as item (item.id)}
				<div class="op-row" data-has-action={item.status === 'previous' ? 'true' : undefined}>
					<span class="op-ver">{item.version}</span>
					<div class="op-copy">
						<span class="op-title">{item.title}</span>
						<span class="op-sub">{item.meta}</span>
					</div>
					<div class="op-trail">
						{#if item.status === 'live'}
							<Badge tone="accent" dot>Live</Badge>
						{:else if item.status === 'failed'}
							<Badge tone="danger">Needs attention</Badge>
						{:else}
							<button type="button" class="op-btn" onclick={() => onRollback?.(item.version)}>
								<Icon icon={RotateCcw} size={13} />
								<span>{rollbackLabel}</span>
							</button>
						{/if}
					</div>
				</div>
			{/each}
		</div>
	{:else if kind === 'monitor'}
		<div class="op-stats">
			{#each resolvedMonitor as metric (metric.label)}
				<div class="op-stat">
					<span class="op-stat-label">{metric.label}</span>
					<strong class="op-stat-val">{metric.value}</strong>
					{#if metric.delta}
						<span class="op-stat-delta" data-tone={metric.tone ?? 'neutral'}>{metric.delta}</span>
					{/if}
				</div>
			{/each}
		</div>
	{:else}
		<div
			class="op-table-wrap"
			data-nv-scroll=""
			role="region"
			aria-label={resolvedDatabase.caption ?? 'Data table'}
			use:keyboardScroll
		>
			<table class="op-table">
				<thead>
					<tr>
						{#each resolvedDatabase.columns as col (col)}
							<th>{col}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each resolvedDatabase.rows as row, rIdx (rIdx)}
						<tr>
							{#each row as cell, cIdx (cIdx)}
								<td>{cell}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</div>

<style>
	.op-wrap {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 100%;
		min-width: 0;
		container-type: inline-size;
	}

	.op-range-bar {
		display: flex;
		justify-content: flex-end;
	}

	.op-list {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.op-row {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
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
		min-width: 34px;
		height: 26px;
		padding-inline: 6px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.op-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
	}

	.op-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.op-sub {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.op-trail {
		display: inline-flex;
		align-items: center;
		justify-content: flex-end;
	}

	.op-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		height: 30px;
		padding: 0 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.op-btn:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.op-btn:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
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
		min-width: 0;
		padding: 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.op-stat-label {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.op-stat-val {
		font-size: var(--nv-text-kpi);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.15;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
	}

	.op-stat-delta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.op-stat-delta[data-tone='accent'] {
		color: var(--nv-accent-text);
	}

	.op-stat-delta[data-tone='warn'] {
		color: var(--nv-warn);
	}

	.op-stat-delta[data-tone='danger'] {
		color: var(--nv-danger);
	}

	.op-table-wrap {
		width: 100%;
		max-width: 100%;
		overflow-x: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.op-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-body);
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
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
		background: var(--nv-rail);
	}

	.op-table tbody tr:last-child td {
		border-bottom: 0;
	}

	@container (max-width: 480px) {
		.op-stats {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@container (max-width: 440px) {
		.op-range-bar {
			justify-content: stretch;
		}

		.op-row {
			grid-template-columns: auto minmax(0, 1fr);
			gap: 8px 10px;
			padding: 12px;
		}

		.op-ver {
			grid-column: 1;
			grid-row: 1;
		}

		.op-row:not([data-has-action='true']) .op-trail {
			grid-column: 2;
			grid-row: 1;
			justify-content: flex-end;
		}

		.op-copy {
			grid-column: 1 / -1;
			grid-row: 2;
		}

		.op-title {
			white-space: normal;
			overflow-wrap: anywhere;
		}

		.op-row[data-has-action='true'] .op-trail {
			grid-column: 1 / -1;
			grid-row: 3;
			justify-content: stretch;
		}

		.op-btn {
			width: 100%;
			height: auto;
			min-height: 44px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}
</style>
