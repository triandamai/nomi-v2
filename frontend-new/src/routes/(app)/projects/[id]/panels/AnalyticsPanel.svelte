<script lang="ts">
	import { Lock, RefreshCw } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { AnalyticsRangeKey, ProjectAnalyticsOverview } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type AnalyticsMetricKey = 'visitors' | 'pageviews' | 'bounce_rate' | 'avg_duration_secs';

	export type AnalyticsPanelProps = {
		analytics: ProjectAnalyticsOverview | null;
		range?: AnalyticsRangeKey;
		loading?: boolean;
		failed?: boolean;
		onRetry?: () => void;
		onRangeChange?: (range: AnalyticsRangeKey) => void;
		class?: string;
	};

	let {
		analytics,
		range = '7d',
		loading = false,
		failed = false,
		onRetry,
		onRangeChange,
		class: className = '',
	}: AnalyticsPanelProps = $props();

	let activeMetric = $state<AnalyticsMetricKey>('visitors');
	let viewMode = $state<'chart' | 'table'>('chart');

	const ranges: { key: AnalyticsRangeKey; label: string; pro: boolean }[] = [
		{ key: '24h', label: m.analytics_range_24h(), pro: false },
		{ key: '7d', label: m.analytics_range_7d(), pro: false },
		{ key: '30d', label: m.analytics_range_30d(), pro: true },
		{ key: '90d', label: m.analytics_range_90d(), pro: true },
	];

	const formatDuration = (secs: number): string => {
		if (secs < 60) return `${Math.round(secs)}s`;
		const mins = Math.floor(secs / 60);
		const rem = Math.round(secs % 60);
		return rem > 0 ? `${mins}m ${rem}s` : `${mins}m`;
	};

	const kpiCards = $derived.by(() => {
		const a = analytics;
		return [
			{
				key: 'visitors' as const,
				label: m.analytics_metric_visitors(),
				display: String(a?.visitors ?? 0),
			},
			{
				key: 'pageviews' as const,
				label: m.analytics_metric_pageviews(),
				display: String(a?.pageviews ?? 0),
			},
			{
				key: 'bounce_rate' as const,
				label: m.analytics_metric_bounce_rate(),
				display: `${(a?.bounce_rate ?? 0).toFixed(1)}%`,
			},
			{
				key: 'avg_duration_secs' as const,
				label: m.analytics_metric_avg_duration(),
				display: formatDuration(a?.avg_duration_secs ?? 0),
			},
		];
	});

	const chartGeometry = $derived.by(() => {
		const pts = analytics?.series ?? [];
		const values = pts.map((p) => p[activeMetric]);
		const rawMax = Math.max(0, ...values);
		const maxVal = rawMax > 0 ? rawMax : 1;
		const w = 640;
		const h = 220;
		const padL = 44;
		const padR = 16;
		const padT = 16;
		const padB = 28;
		const plotW = w - padL - padR;
		const plotH = h - padT - padB;
		const coords = pts.map((pt, idx) => {
			const x = pts.length <= 1 ? padL + plotW / 2 : padL + (idx / (pts.length - 1)) * plotW;
			const y = padT + plotH - (pt[activeMetric] / maxVal) * plotH;
			return { x, y, label: pt.label, value: pt[activeMetric] };
		});
		const linePath = coords.map((c, i) => `${i === 0 ? 'M' : 'L'} ${c.x.toFixed(1)} ${c.y.toFixed(1)}`).join(' ');
		const areaPath =
			coords.length > 0
				? `${linePath} L ${coords[coords.length - 1].x.toFixed(1)} ${(padT + plotH).toFixed(1)} L ${coords[0].x.toFixed(1)} ${(padT + plotH).toFixed(1)} Z`
				: '';
		const ticks = [0, 0.25, 0.5, 0.75, 1].map((t) => ({
			y: padT + plotH - t * plotH,
			label:
				activeMetric === 'bounce_rate'
					? `${Math.round(maxVal * t)}%`
					: activeMetric === 'avg_duration_secs'
						? formatDuration(maxVal * t)
						: String(Math.round(maxVal * t * 10) / 10),
		}));
		return { w, h, padL, padR, padT, padB, plotW, plotH, coords, linePath, areaPath, ticks };
	});

	const formatPointValue = (val: number): string => {
		if (activeMetric === 'bounce_rate') return `${val.toFixed(1)}%`;
		if (activeMetric === 'avg_duration_secs') return formatDuration(val);
		return String(val);
	};
</script>

<div class="an-root {className}">
	<div class="an-topbar">
		<div class="an-view-switch" role="group" aria-label="Display mode">
			<button
				type="button"
				class="an-pill"
				class:active={viewMode === 'chart'}
				aria-pressed={viewMode === 'chart'}
				onclick={() => (viewMode = 'chart')}
			>
				{m.analytics_view_chart()}
			</button>
			<button
				type="button"
				class="an-pill"
				class:active={viewMode === 'table'}
				aria-pressed={viewMode === 'table'}
				onclick={() => (viewMode = 'table')}
			>
				{m.analytics_view_table()}
			</button>
		</div>

		<div class="an-controls">
			<Button variant="ghost" size="sm" iconOnly ariaLabel={m.email_refresh()} onclick={onRetry}>
				<Icon icon={RefreshCw} size={14} />
			</Button>
			<div class="an-range-bar" role="group" aria-label="Time range">
				{#each ranges as item (item.key)}
					{@const locked = item.pro && !(analytics?.can_use_extended_ranges ?? false)}
					<button
						type="button"
						class="an-range-btn"
						class:active={range === item.key}
						class:locked
						aria-pressed={range === item.key}
						onclick={() => onRangeChange?.(item.key)}
					>
						<span>{item.label}</span>
						{#if locked}
							<Icon icon={Lock} size={12} />
						{/if}
					</button>
				{/each}
			</div>
		</div>
	</div>

	{#if loading && !analytics}
		<div class="an-skeleton">
			<div class="an-kpi-grid">
				<Skeleton shape="card" height="80px" />
				<Skeleton shape="card" height="80px" />
				<Skeleton shape="card" height="80px" />
				<Skeleton shape="card" height="80px" />
			</div>
			<Skeleton shape="card" height="240px" />
		</div>
	{:else if failed && !analytics}
		<StateBanner
			kind="error"
			title={m.analytics_load_failed()}
			detail={m.branding_load_failed_body()}
			actionLabel={m.action_retry()}
			onAction={onRetry}
		/>
	{:else}
		<div class="an-kpi-grid" role="group" aria-label="Metrics">
			{#each kpiCards as card (card.key)}
				<button
					type="button"
					class="an-kpi-card"
					class:active={activeMetric === card.key}
					aria-pressed={activeMetric === card.key}
					onclick={() => (activeMetric = card.key)}
				>
					<div class="an-kpi-head">
						<span class="an-kpi-label">{card.label}</span>
						<span class="an-kpi-dot" class:active={activeMetric === card.key} aria-hidden="true"></span>
					</div>
					<span class="an-kpi-value an-num">{card.display}</span>
				</button>
			{/each}
		</div>

		<section class="an-chart-card">
			{#if viewMode === 'chart'}
				<svg
					class="an-svg"
					viewBox={`0 0 ${chartGeometry.w} ${chartGeometry.h}`}
					role="img"
					aria-label="Analytics time series"
				>
					{#each chartGeometry.ticks as tick (tick.y)}
						<line
							class="an-grid-line"
							x1={chartGeometry.padL}
							x2={chartGeometry.w - chartGeometry.padR}
							y1={tick.y}
							y2={tick.y}
						/>
						<text class="an-axis-text" x={chartGeometry.padL - 8} y={tick.y + 4} text-anchor="end">
							{tick.label}
						</text>
					{/each}
					{#if chartGeometry.areaPath}
						<path class="an-area" d={chartGeometry.areaPath} />
					{/if}
					{#if chartGeometry.linePath}
						<path class="an-line" d={chartGeometry.linePath} />
					{/if}
					{#each chartGeometry.coords as pt, idx (pt.label + idx)}
						<circle class="an-point" cx={pt.x} cy={pt.y} r="3" />
						<text
							class="an-axis-text"
							x={pt.x}
							y={chartGeometry.h - 8}
							text-anchor={idx === 0 ? 'start' : idx === chartGeometry.coords.length - 1 ? 'end' : 'middle'}
						>
							{pt.label}
						</text>
					{/each}
				</svg>
			{:else}
				<div class="an-table-wrap" data-nv-scroll>
					<table class="an-table">
						<thead>
							<tr>
								<th>Period</th>
								<th>{kpiCards.find((c) => c.key === activeMetric)?.label}</th>
							</tr>
						</thead>
						<tbody>
							{#each analytics?.series ?? [] as pt (pt.timestamp)}
								<tr>
									<td>{pt.label}</td>
									<td class="an-num">{formatPointValue(pt[activeMetric])}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</section>

		<div class="an-breakdown-grid">
			<section class="an-list-card">
				<h3 class="an-card-title">{m.analytics_pages_heading()}</h3>
				{#if !analytics?.pages.length}
					<p class="an-empty">{m.analytics_no_data()}</p>
				{:else}
					<div class="an-rows">
						{#each analytics.pages as pageRow (pageRow.path)}
							<div class="an-row">
								<span class="an-row-key">{pageRow.path}</span>
								<span class="an-row-val an-num">{pageRow.views}</span>
							</div>
						{/each}
					</div>
				{/if}
			</section>

			<section class="an-list-card">
				<h3 class="an-card-title">{m.analytics_referrers_heading()}</h3>
				{#if !analytics?.referrers.length}
					<p class="an-empty">{m.analytics_no_data()}</p>
				{:else}
					<div class="an-rows">
						{#each analytics.referrers as refRow (refRow.name)}
							<div class="an-row">
								<span class="an-row-key">{refRow.name}</span>
								<span class="an-row-val an-num">{refRow.visitors}</span>
							</div>
						{/each}
					</div>
				{/if}
			</section>
		</div>
	{/if}
</div>

<style>
	.an-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 16px;
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
	}

	.an-topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
	}

	.an-view-switch,
	.an-range-bar {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 4px;
		background: var(--nv-surface-2);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
	}

	.an-controls {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.an-pill,
	.an-range-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 4px 10px;
		border: none;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-sm);
		font-weight: 400;
		cursor: pointer;
		white-space: nowrap;
	}

	.an-pill.active,
	.an-range-btn.active {
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 500;
	}

	.an-range-btn.locked {
		color: var(--nv-text-3);
	}

	.an-skeleton {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.an-kpi-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}

	.an-kpi-card {
		text-align: left;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 16px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		cursor: pointer;
		transition: border-color 140ms var(--nv-ease-out), background 140ms var(--nv-ease-out);
	}

	.an-kpi-card:hover {
		background: var(--nv-surface-2);
	}

	.an-kpi-card.active {
		border-color: var(--nv-text);
		background: var(--nv-surface-2);
	}

	.an-kpi-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.an-kpi-label {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.an-kpi-dot {
		width: 8px;
		height: 8px;
		border-radius: 999px;
		border: 1px solid var(--nv-border-strong);
		background: transparent;
	}

	.an-kpi-dot.active {
		border-color: var(--nv-text);
		background: var(--nv-text);
	}

	.an-kpi-value {
		font-size: var(--nv-text-lg);
		font-weight: 500;
		color: var(--nv-text);
	}

	.an-num {
		font-variant-numeric: tabular-nums;
	}

	.an-chart-card {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		padding: 16px;
	}

	.an-svg {
		width: 100%;
		height: auto;
		display: block;
	}

	.an-grid-line {
		stroke: var(--nv-border);
		stroke-width: 1;
	}

	.an-axis-text {
		fill: var(--nv-text-2);
		font-size: 11px;
		font-family: var(--nv-font-sans);
		font-variant-numeric: tabular-nums;
	}

	.an-area {
		fill: color-mix(in oklab, var(--nv-accent) 14%, transparent);
	}

	.an-line {
		fill: none;
		stroke: var(--nv-accent);
		stroke-width: 2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.an-point {
		fill: var(--nv-accent);
	}

	.an-table-wrap {
		overflow-x: auto;
	}

	.an-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-md);
	}

	.an-table th,
	.an-table td {
		padding: 8px 12px;
		text-align: left;
		border-bottom: 1px solid var(--nv-border);
	}

	.an-table th {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.an-breakdown-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	.an-list-card {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
		min-height: 156px;
	}

	.an-card-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.an-empty {
		margin: auto 0;
		text-align: center;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.an-rows {
		display: flex;
		flex-direction: column;
	}

	.an-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 8px 0;
		font-size: var(--nv-text-md);
	}

	.an-row + .an-row {
		border-top: 1px solid var(--nv-border);
	}

	.an-row-key {
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.an-row-val {
		color: var(--nv-text-2);
	}

	@container (max-width: 640px) {
		.an-kpi-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.an-breakdown-grid {
			grid-template-columns: 1fr;
		}
	}
</style>
