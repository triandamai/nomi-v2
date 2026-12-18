<script lang="ts">
	import { AlertTriangle, ChevronLeft, ChevronRight, Wrench } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { shiftMonth } from '$lib/admin/format';
	import type { MetricsRange, ProjectUsage } from '$lib/adapters/api';
	import type { Monitoring } from '$lib/server/workspace';
	import {
		analyticsSummary,
		clientErrorRows,
		monitorStats,
		resourceRows,
		siteStats,
		sourceRows,
		topPageRows,
		trafficBars,
	} from '$lib/projects/monitor';
	import { usageView } from '$lib/projects/usage';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import ChartCard from '$lib/ui/blocks/ChartCard.svelte';
	import DataViewCard from '$lib/ui/blocks/DataViewCard.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type MonitorClientErrorItem = {
		message: string;
		path: string | null;
		count: string;
		lastSeen: string;
	};

	export type MonitorUsagePanelProps = {
		mode: 'monitor' | 'usage';
		liveUrl?: string | null;
		site?: boolean;
		range?: MetricsRange;
		monitoring?: Monitoring | null;
		monitorLoading?: boolean;
		monitorFailed?: boolean;
		timeZone?: string;
		now?: Date;
		onRangeChange?: (range: MetricsRange) => void;
		onRetryMonitor?: () => void;
		onPublish?: () => void;
		onAskKodaFixError?: (entry: MonitorClientErrorItem) => void;
		usage?: ProjectUsage | null;
		usageLoading?: boolean;
		usageFailed?: boolean;
		locale?: string;
		onUsageMonthChange?: (month: string) => void;
		onRetryUsage?: () => void;
		class?: string;
	};

	let {
		mode,
		liveUrl = null,
		site = false,
		range = '24h',
		monitoring = null,
		monitorLoading = false,
		monitorFailed = false,
		timeZone,
		now = new Date(),
		onRangeChange,
		onRetryMonitor,
		onPublish,
		onAskKodaFixError,
		usage = null,
		usageLoading = false,
		usageFailed = false,
		locale,
		onUsageMonthChange,
		onRetryUsage,
		class: className = '',
	}: MonitorUsagePanelProps = $props();

	const RANGE_NOTE: Record<MetricsRange, () => string> = {
		'1h': m.monitor_last_hour,
		'24h': m.monitor_today,
		'7d': m.monitor_week,
	};

	const activeLocale = $derived(locale ?? getLocale());
	const stats = $derived(monitoring?.metrics ? monitorStats(monitoring.metrics) : null);
	const analytics = $derived(monitoring?.metrics ? analyticsSummary(monitoring.metrics) : null);
	const siteNumbers = $derived(monitoring?.metrics ? siteStats(monitoring.metrics, now) : null);
	const traffic = $derived(
		monitoring?.metrics ? trafficBars(monitoring.metrics.buckets, timeZone, site ? 'visitors' : 'requests') : null,
	);
	const resources = $derived(monitoring?.usage ? resourceRows(monitoring.usage) : null);
	const sources = $derived(sourceRows(monitoring?.metrics?.sources));
	const topPages = $derived(topPageRows(monitoring?.metrics?.top_pages));
	const clientErrors = $derived(clientErrorRows(monitoring?.metrics?.client_errors));
	const trafficTitle = $derived(
		site
			? m.monitor_visits_traffic({ range: RANGE_NOTE[range]() })
			: m.monitor_traffic({ range: RANGE_NOTE[range]() }),
	);
	const usageShown = $derived(usage ? usageView(usage, activeLocale) : null);

	const monitorKpis = $derived.by(() => {
		const note = RANGE_NOTE[range]();
		if (site) {
			return [
				{ label: m.monitor_visits(), value: analytics?.uniqueVisitors ?? stats?.visitors ?? null, note },
				{ label: m.monitor_pageviews(), value: analytics?.pageviews ?? null, note },
				{ label: 'P95', value: stats?.p95 ?? analytics?.p95Load ?? null, note: m.monitor_page_load() },
				{
					label: m.monitor_uptime(),
					value: siteNumbers?.uptime ?? null,
					note: siteNumbers?.uptimeFor ? m.monitor_uptime_for({ time: siteNumbers.uptimeFor }) : undefined,
				},
				{
					label: m.monitor_form_sends(),
					value: siteNumbers?.formSends ?? null,
					note: siteNumbers?.formShare ? m.monitor_form_share({ share: siteNumbers.formShare }) : undefined,
				},
				{ label: m.monitor_client_error_count(), value: analytics?.clientErrorCount ?? null, note },
			];
		}
		return [
			{ label: m.monitor_requests(), value: stats?.requests ?? null, note },
			{
				label: m.monitor_errors(),
				value: stats?.errors ?? null,
				note: stats?.errorShare ? m.monitor_error_share({ share: stats.errorShare }) : undefined,
			},
			{ label: 'P95', value: stats?.p95 ?? analytics?.p95Load ?? null, note: m.monitor_p95_note() },
			{ label: m.monitor_visitors(), value: analytics?.uniqueVisitors ?? stats?.visitors ?? null, note },
			{ label: m.monitor_pageviews(), value: analytics?.pageviews ?? null, note },
			{
				label: m.monitor_form_sends(),
				value: siteNumbers?.formSends ?? null,
				note: siteNumbers?.formShare ? m.monitor_form_share({ share: siteNumbers.formShare }) : undefined,
			},
			{
				label: m.monitor_uptime(),
				value: siteNumbers?.uptime ?? null,
				note: siteNumbers?.uptimeFor ? m.monitor_uptime_for({ time: siteNumbers.uptimeFor }) : undefined,
			},
			{ label: m.monitor_client_error_count(), value: analytics?.clientErrorCount ?? null, note },
		];
	});

	const trafficLabels = $derived(traffic ? traffic.bars.map((bar) => bar.at) : []);
	const trafficValues = $derived(traffic ? traffic.bars.map((bar) => bar.count ?? 0) : []);

	function keyboardScroll(node: HTMLElement) {
		node.tabIndex = 0;
	}
</script>

<section
	class={`mu-root ${className}`.trim()}
	aria-label={mode === 'monitor' ? m.workspace_monitor() : m.workspace_usage()}
>
	{#if mode === 'monitor'}
		{#if !liveUrl}
			<StateBanner
				kind="empty"
				title={m.monitor_unpublished_title()}
				detail={m.monitor_unpublished_body()}
				actionLabel={onPublish ? m.deploy_publish_as({ number: 1 }) : undefined}
				onAction={onPublish}
			/>
		{:else if monitorFailed}
			<StateBanner
				kind="error"
				title={m.monitor_failed_title()}
				detail={m.monitor_failed_body()}
				actionLabel={onRetryMonitor ? m.action_retry() : undefined}
				onAction={onRetryMonitor}
			/>
		{:else if monitorLoading || !monitoring}
			<div class="mu-loading" role="status" aria-label={m.pb_monitor_reading()}>
				<div class="mu-kpi-grid">
					<Skeleton shape="card" height="84px" />
					<Skeleton shape="card" height="84px" />
					<Skeleton shape="card" height="84px" />
					<Skeleton shape="card" height="84px" />
				</div>
				<Skeleton shape="card" height="190px" />
			</div>
		{:else}
			<div class="mu-range-bar">
				<Segmented
					ariaLabel={m.monitor_range()}
					size="sm"
					options={[
						{ value: '1h', label: '1h' },
						{ value: '24h', label: m.monitor_range_today() },
						{ value: '7d', label: '7d' },
					]}
					value={range}
					onchange={(val) => onRangeChange?.(val as MetricsRange)}
				/>
			</div>

			<div class="mu-kpi-grid">
				{#each monitorKpis as tile (tile.label)}
					<div class="mu-kpi-card">
						<span class="mu-kpi-label">{tile.label}</span>
						<strong class="mu-kpi-val" data-unmeasured={tile.value === null ? 'true' : undefined}>
							{tile.value ?? m.monitor_not_measured()}
						</strong>
						{#if tile.note && tile.value !== null}
							<span class="mu-kpi-note">{tile.note}</span>
						{/if}
					</div>
				{/each}
			</div>

			{#if traffic && traffic.bars.length > 0}
				<ChartCard
					title={trafficTitle}
					chart="bar"
					labels={trafficLabels}
					series={[{ name: site ? m.monitor_visits() : m.monitor_requests(), values: trafficValues }]}
					locale={activeLocale}
				/>
			{/if}

			{#if topPages?.length}
				<DataViewCard
					kind="list"
					title={m.monitor_top_pages()}
					items={topPages.map((row) => ({ title: row.path, meta: row.value }))}
				/>
			{:else}
				<div class="mu-empty-row">
					<h3 class="mu-sec-title">{m.monitor_top_pages()}</h3>
					<p class="mu-subtle">{m.monitor_top_pages_none()}</p>
				</div>
			{/if}

			{#if sources?.length}
				<DataViewCard
					kind="list"
					title={m.monitor_sources()}
					items={sources.map((row) => ({ title: row.name, meta: row.value }))}
				/>
			{:else}
				<div class="mu-empty-row">
					<h3 class="mu-sec-title">{m.monitor_sources()}</h3>
					<p class="mu-subtle">{m.monitor_sources_none()}</p>
				</div>
			{/if}

			<div class="mu-sec">
				<div class="mu-sec-head">
					<h3 class="mu-sec-title">{m.monitor_client_errors()}</h3>
					{#if clientErrors?.length}
						<Badge tone="danger">{clientErrors.length}</Badge>
					{/if}
				</div>
				{#if clientErrors?.length}
					<div class="mu-err-list">
						{#each clientErrors as entry (`${entry.message}:${entry.path ?? ''}`)}
							<div class="mu-err-card">
								<div class="mu-err-copy">
									<div class="mu-err-top">
										<span class="mu-err-icon" aria-hidden="true">
											<Icon icon={AlertTriangle} size={14} />
										</span>
										<span class="mu-err-msg">{entry.message}</span>
										<Badge tone="danger">{entry.count}</Badge>
									</div>
									{#if entry.path}
										<span class="mu-err-path">{entry.path}</span>
									{/if}
								</div>
								{#if onAskKodaFixError}
									<div class="mu-err-foot">
										<Button variant="secondary" size="sm" onclick={() => onAskKodaFixError(entry)}>
											<Icon icon={Wrench} size={13} />
											<span>Ask Koda to fix</span>
										</Button>
									</div>
								{/if}
							</div>
						{/each}
					</div>
				{:else}
					<p class="mu-subtle">{m.monitor_client_errors_none()}</p>
				{/if}
			</div>

			{#if !site && resources?.memory}
				<DataViewCard
					kind="card"
					title={m.monitor_resources()}
					fields={[
						{ label: m.monitor_memory(), value: resources.memory },
						...(resources.cpu ? [{ label: m.monitor_cpu(), value: resources.cpu }] : []),
						...(resources.bandwidth ? [{ label: m.monitor_bandwidth(), value: resources.bandwidth }] : []),
					]}
				/>
			{/if}

			<div class="mu-sec">
				<h3 class="mu-sec-title">{m.monitor_log()}</h3>
				{#if monitoring.logs?.length}
					<div
						class="mu-log-box"
						data-nv-scroll=""
						role="log"
						aria-label={m.monitor_log()}
						use:keyboardScroll
					>
						{#each monitoring.logs.slice(-40) as line, idx (idx)}
							<div class="mu-log-line">{line}</div>
						{/each}
					</div>
				{:else}
					<p class="mu-subtle">{monitoring.note ?? m.monitor_log_empty()}</p>
				{/if}
			</div>
		{/if}
	{:else}
		<p class="mu-scope">{m.usage_sheet_scope()}</p>
		{#if usageFailed}
			<StateBanner
				kind="error"
				title={m.usage_sheet_failed_title()}
				detail={m.usage_sheet_failed_body()}
				actionLabel={onRetryUsage ? m.usage_sheet_retry() : undefined}
				onAction={onRetryUsage}
			/>
		{:else if !usage || !usageShown}
			<div class="mu-loading" role="status" aria-label={m.usage_sheet_loading()}>
				<div class="mu-usage-kpis">
					<Skeleton shape="card" height="84px" />
					<Skeleton shape="card" height="84px" />
					<Skeleton shape="card" height="84px" />
				</div>
				<Skeleton shape="card" height="140px" />
			</div>
		{:else}
			<div class="mu-month-bar">
				<Button
					variant="secondary"
					size="sm"
					iconOnly
					ariaLabel={m.usage_sheet_prev()}
					onclick={() => onUsageMonthChange?.(shiftMonth(usage.month, -1))}
				>
					<Icon icon={ChevronLeft} size={15} />
				</Button>
				<span class="mu-month-label" aria-live="polite">{usageShown.month}</span>
				<Button
					variant="secondary"
					size="sm"
					iconOnly
					ariaLabel={m.usage_sheet_next()}
					disabled={usageShown.current}
					onclick={() => onUsageMonthChange?.(shiftMonth(usage.month, 1))}
				>
					<Icon icon={ChevronRight} size={15} />
				</Button>
			</div>

			<div class="mu-usage-body" data-loading={usageLoading ? 'true' : undefined} aria-busy={usageLoading}>
				<div class="mu-usage-kpis">
					<div class="mu-kpi-card">
						<span class="mu-kpi-label">{m.usage_sheet_spend()}</span>
						<strong class="mu-kpi-val">{usageShown.spend}</strong>
						<span class="mu-kpi-note">{usageShown.spendUsd}</span>
					</div>
					<div class="mu-kpi-card">
						<span class="mu-kpi-label">{m.usage_sheet_tokens()}</span>
						<strong class="mu-kpi-val">{usageShown.tokens}</strong>
					</div>
					<div class="mu-kpi-card">
						<span class="mu-kpi-label">{m.usage_sheet_calls()}</span>
						<strong class="mu-kpi-val">{usageShown.calls}</strong>
					</div>
				</div>

				{#if usageShown.ownKey}
					<p class="mu-subtle">{m.usage_sheet_own_key({ tokens: usageShown.ownKey })}</p>
				{/if}

				{#if usageShown.empty}
					<StateBanner
						kind="empty"
						title={m.usage_sheet_empty_title({ month: usageShown.month })}
						detail={m.usage_sheet_empty_body()}
					/>
				{:else}
					<DataViewCard
						kind="table"
						title={m.usage_sheet_by_model()}
						columns={['Model', m.usage_sheet_tokens(), m.usage_sheet_spend()]}
						rows={usageShown.models.map((row) => [
							row.ownKey ? `${row.label} (${m.usage_sheet_own_key_tag()})` : row.label,
							row.tokens,
							row.spend,
						])}
					/>

					{#if usageShown.people?.length}
						<DataViewCard
							kind="table"
							title={m.usage_sheet_by_person()}
							columns={['Member', m.usage_sheet_tokens(), m.usage_sheet_spend()]}
							rows={usageShown.people.map((row) => [
								row.name ?? m.usage_sheet_unknown_person(),
								row.tokens,
								row.spend,
							])}
						/>
					{/if}
				{/if}

				<p class="mu-foot-note">
					{usageShown.since
						? m.usage_sheet_counted_since({ date: usageShown.since })
						: m.usage_sheet_counting_starts()}
				</p>
			</div>
		{/if}
	{/if}
</section>

<style>
	.mu-root {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 14px;
		color: var(--nv-text);
	}

	.mu-scope {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.mu-loading {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.mu-range-bar {
		display: flex;
		justify-content: flex-start;
	}

	.mu-range-bar :global(.nv-seg) {
		background: var(--nv-rail);
	}

	.mu-range-bar :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-elevated);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	:global([data-nv-root]:not([data-theme='light'])) .mu-range-bar :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	.mu-root :global(.ch-bar-fill) {
		width: 100%;
		max-width: 48px;
		border-radius: 6px 6px 0 0;
	}

	.mu-root :global(.ch-bars) {
		grid-auto-columns: minmax(32px, 1fr);
		gap: 10px;
	}

	.mu-root :global(.dv-item-meta) {
		margin-inline-start: auto;
		text-align: end;
		font-variant-numeric: tabular-nums;
	}

	.mu-root :global(.dv-field dd) {
		text-align: end;
		font-variant-numeric: tabular-nums;
	}

	.mu-root :global(.dv-table th:not(:first-child)),
	.mu-root :global(.dv-table td:not(:first-child)),
	.mu-root :global(.ch-table th:not(:first-child)),
	.mu-root :global(.ch-table td) {
		text-align: end;
		font-variant-numeric: tabular-nums;
	}

	.mu-kpi-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 10px;
	}

	.mu-usage-kpis {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 10px;
	}

	.mu-kpi-card {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.mu-kpi-label {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.mu-kpi-val {
		font-size: var(--nv-text-kpi);
		font-weight: 600;
		line-height: 1.15;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
		overflow-wrap: anywhere;
	}

	.mu-kpi-val[data-unmeasured='true'] {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text-3);
	}

	.mu-kpi-note {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.mu-sec {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}

	.mu-sec-head {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.mu-sec-title {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--nv-text-3);
	}

	.mu-empty-row {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mu-subtle {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.mu-err-list {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.mu-err-card {
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.mu-err-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
	}

	.mu-err-top {
		display: flex;
		align-items: flex-start;
		gap: 8px;
		min-width: 0;
	}

	.mu-err-icon {
		display: inline-flex;
		margin-top: 3px;
		flex-shrink: 0;
		color: var(--nv-danger);
	}

	.mu-err-msg {
		min-width: 0;
		flex: 1;
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.mu-err-path {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		overflow-wrap: anywhere;
	}

	.mu-err-foot {
		display: flex;
		justify-content: flex-end;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.mu-log-box {
		max-height: 220px;
		overflow: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.mu-log-line {
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.mu-month-bar {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.mu-month-label {
		min-width: 132px;
		text-align: center;
		font-size: var(--nv-text-body);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.mu-usage-body {
		display: flex;
		flex-direction: column;
		gap: 14px;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.mu-usage-body[data-loading='true'] {
		opacity: 0.6;
	}

	.mu-foot-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	@container (max-width: 580px) {
		.mu-kpi-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}

		.mu-usage-kpis {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}

		.mu-usage-kpis > :first-child {
			grid-column: 1 / -1;
		}

		.mu-kpi-card {
			padding: 10px 12px;
		}
	}

	@container (max-width: 440px) {
		.mu-range-bar {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.mu-range-bar :global(.nv-seg-opt) {
			min-height: 44px;
			height: auto;
			font-size: var(--nv-text-control);
		}

		.mu-root :global(.ch-bar-fill) {
			max-width: 34px;
		}

		.mu-root :global(.ch-bars) {
			grid-auto-columns: minmax(28px, 1fr);
			gap: 6px;
		}

		.mu-month-bar {
			justify-content: space-between;
		}

		.mu-month-label {
			min-width: 0;
			flex: 1;
		}

		.mu-month-bar :global(.nv-btn) {
			min-height: 44px;
			min-width: 44px;
			border-radius: var(--nv-r-md);
		}

		.mu-err-foot {
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.mu-err-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			height: auto;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}

	@container (max-width: 380px) {
		.mu-usage-body :global(.dv-table th),
		.mu-usage-body :global(.dv-table td) {
			padding: 9px 8px;
			font-size: var(--nv-text-meta);
		}

		.mu-usage-body :global(.dv-table th:first-child),
		.mu-usage-body :global(.dv-table td:first-child) {
			white-space: normal;
			overflow-wrap: anywhere;
		}

		.mu-usage-body :global(.dv-table th:not(:first-child)),
		.mu-usage-body :global(.dv-table td:not(:first-child)) {
			white-space: nowrap;
			text-align: end;
		}
	}

	@container (max-width: 340px) {
		.mu-kpi-grid,
		.mu-usage-kpis {
			grid-template-columns: minmax(0, 1fr);
		}

		.mu-usage-kpis > :first-child {
			grid-column: auto;
		}
	}
</style>
