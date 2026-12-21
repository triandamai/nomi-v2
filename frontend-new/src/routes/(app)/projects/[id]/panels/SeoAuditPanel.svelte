<script lang="ts">
	import {
		AlertTriangle,
		CheckCircle2,
		ChevronDown,
		ChevronRight,
		Info,
		Play,
		Sparkles,
		XCircle,
	} from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { ProjectSeoAuditOverview, SeoAuditCheck, SeoAuditRun, SeoAutopilotSettings } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	export type SeoAuditTab = 'latest' | 'history' | 'autopilot';

	export type SeoAuditPanelProps = {
		overview: ProjectSeoAuditOverview | null;
		loading?: boolean;
		failed?: boolean;
		running?: boolean;
		savingAutopilot?: boolean;
		canEdit?: boolean;
		onRetry?: () => void;
		onRunAudit?: (auditType?: 'quick' | 'standard' | 'comprehensive') => void;
		onSaveAutopilot?: (patch: Partial<SeoAutopilotSettings>) => void;
		onAskKoda?: (check: SeoAuditCheck) => void;
		class?: string;
	};

	let {
		overview,
		loading = false,
		failed = false,
		running = false,
		savingAutopilot = false,
		canEdit = true,
		onRetry,
		onRunAudit,
		onSaveAutopilot,
		onAskKoda,
		class: className = '',
	}: SeoAuditPanelProps = $props();

	let activeTab = $state<SeoAuditTab>('latest');
	let selectedRunId = $state<string | null>(null);
	let searchQuery = $state('');
	let statusFilter = $state<'all' | 'issues' | 'passed'>('all');
	let displayMode = $state<'grouped' | 'flat'>('grouped');
	let expandedIds = $state<Record<string, boolean>>({});
	let collapsedGroups = $state<Record<string, boolean>>({});

	const activeRun = $derived.by<SeoAuditRun | null>(() => {
		if (!overview) return null;
		if (selectedRunId) {
			const match = overview.history.find((run) => run.id === selectedRunId);
			if (match) return match;
		}
		return overview.latest;
	});

	const scoreCards = $derived.by(() => {
		const run = activeRun;
		return [
			{ key: 'performance', label: m.seo_audit_score_performance(), score: run?.performance_score ?? null },
			{ key: 'accessibility', label: m.seo_audit_score_accessibility(), score: run?.accessibility_score ?? null },
			{ key: 'best_practices', label: m.seo_audit_score_best_practices(), score: run?.best_practices_score ?? null },
			{ key: 'seo', label: m.seo_audit_score_seo(), score: run?.seo_score ?? null },
		];
	});

	const filteredChecks = $derived.by(() => {
		const list = activeRun?.checks ?? [];
		const q = searchQuery.trim().toLowerCase();
		return list.filter((item) => {
			if (statusFilter === 'issues' && item.status === 'pass') return false;
			if (statusFilter === 'passed' && item.status !== 'pass') return false;
			if (q && !item.title.toLowerCase().includes(q) && !item.summary.toLowerCase().includes(q)) return false;
			return true;
		});
	});

	const groupLabels: Record<string, string> = {
		seo: 'SEO',
		accessibility: 'Accessibility',
		performance: 'Performance',
		best_practices: 'Best practices',
	};

	const groupedChecks = $derived.by(() => {
		const order = ['seo', 'accessibility', 'performance', 'best_practices'];
		return order
			.map((key) => ({
				key,
				label: groupLabels[key] ?? key,
				items: filteredChecks.filter((c) => c.group === key),
			}))
			.filter((g) => g.items.length > 0);
	});

	const scoreTone = (score: number | null): 'accent' | 'warn' | 'danger' | 'neutral' => {
		if (score === null) return 'neutral';
		if (score >= 90) return 'accent';
		if (score >= 70) return 'warn';
		return 'danger';
	};

	const ringDash = (score: number | null): string => {
		const circumference = 2 * Math.PI * 24;
		if (score === null) return `0 ${circumference}`;
		const filled = (Math.max(0, Math.min(100, score)) / 100) * circumference;
		return `${filled} ${circumference}`;
	};

	const formatWhen = (iso: string): string => {
		const ts = Date.parse(iso);
		if (Number.isNaN(ts)) return iso;
		const diffMins = Math.max(0, Math.round((Date.now() - ts) / 60000));
		if (diffMins < 1) return 'Just now';
		if (diffMins < 60) return `${diffMins}m ago`;
		const diffHours = Math.round(diffMins / 60);
		if (diffHours < 24) return `${diffHours}h ago`;
		return new Date(ts).toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
	};

	const auditLabel = (kind: string): string => {
		if (kind === 'standard') return 'Standard';
		if (kind === 'comprehensive') return 'Comprehensive';
		return 'Quick';
	};

	const toggleCheck = (id: string) => {
		expandedIds = { ...expandedIds, [id]: !expandedIds[id] };
	};

	const toggleGroup = (key: string) => {
		collapsedGroups = { ...collapsedGroups, [key]: !collapsedGroups[key] };
	};

	const openHistoryRun = (run: SeoAuditRun) => {
		selectedRunId = run.id;
		activeTab = 'latest';
	};
</script>

<div class="sa-root {className}">
	<div class="sa-header">
		<div class="sa-tabs" role="tablist" aria-label={m.seo_audit_title()}>
			<button
				type="button"
				role="tab"
				class="sa-tab"
				class:active={activeTab === 'latest'}
				aria-selected={activeTab === 'latest'}
				onclick={() => (activeTab = 'latest')}
			>
				{m.seo_audit_tab_latest()}
			</button>
			<button
				type="button"
				role="tab"
				class="sa-tab"
				class:active={activeTab === 'history'}
				aria-selected={activeTab === 'history'}
				onclick={() => (activeTab = 'history')}
			>
				{m.seo_audit_tab_history()}
			</button>
			<button
				type="button"
				role="tab"
				class="sa-tab"
				class:active={activeTab === 'autopilot'}
				aria-selected={activeTab === 'autopilot'}
				onclick={() => (activeTab = 'autopilot')}
			>
				{m.seo_audit_tab_autopilot()}
			</button>
		</div>
		{#if canEdit}
			<Button
				variant="primary"
				size="sm"
				loading={running}
				onclick={() => onRunAudit?.('quick')}
			>
				<Icon icon={Play} size={14} />
				{running ? m.seo_audit_running() : m.seo_audit_run()}
			</Button>
		{/if}
	</div>

	{#if loading && !overview}
		<div class="sa-skeleton">
			<div class="sa-ring-grid">
				<Skeleton shape="card" height="104px" />
				<Skeleton shape="card" height="104px" />
				<Skeleton shape="card" height="104px" />
				<Skeleton shape="card" height="104px" />
			</div>
			<Skeleton shape="line" width="100%" height="56px" />
			<Skeleton shape="card" height="200px" />
		</div>
	{:else if failed && !overview}
		<StateBanner
			kind="error"
			title={m.seo_audit_load_failed()}
			detail={m.branding_load_failed_body()}
			actionLabel={m.action_retry()}
			onAction={onRetry}
		/>
	{:else if activeTab === 'latest'}
		{#if !activeRun}
			<StateBanner
				kind="empty"
				title={m.seo_audit_empty_title()}
				detail={m.seo_audit_empty_body()}
				actionLabel={canEdit ? m.seo_audit_run() : undefined}
				onAction={canEdit ? () => onRunAudit?.('quick') : undefined}
			/>
		{:else}
			<section class="sa-ring-grid" aria-label="Audit scores">
				{#each scoreCards as card (card.key)}
					<div class="sa-ring-card">
						<div class="sa-ring-wrap" data-tone={scoreTone(card.score)}>
							<svg class="sa-ring-svg" viewBox="0 0 60 60" aria-hidden="true">
								<circle class="sa-ring-track" cx="30" cy="30" r="24" />
								<circle
									class="sa-ring-arc"
									cx="30"
									cy="30"
									r="24"
									stroke-dasharray={ringDash(card.score)}
								/>
							</svg>
							<span class="sa-ring-num">{card.score === null ? '—' : card.score}</span>
						</div>
						<span class="sa-ring-label">{card.label}</span>
					</div>
				{/each}
			</section>

			<section class="sa-meta-grid" aria-label="Audit details">
				<div class="sa-meta-cell">
					<span class="sa-meta-label">{m.seo_audit_meta_audited()}</span>
					<span class="sa-meta-value">{formatWhen(activeRun.created_at)}</span>
				</div>
				<div class="sa-meta-cell">
					<span class="sa-meta-label">{m.seo_audit_meta_code_version()}</span>
					<span class="sa-meta-value sa-num">v{activeRun.code_version}</span>
				</div>
				<div class="sa-meta-cell">
					<span class="sa-meta-label">{m.seo_audit_meta_published_version()}</span>
					<span class="sa-meta-value sa-num">
						{activeRun.published_version ? `v${activeRun.published_version}` : m.seo_audit_not_published()}
					</span>
				</div>
				<div class="sa-meta-cell">
					<span class="sa-meta-label">{m.seo_audit_meta_type()}</span>
					<span class="sa-meta-value">{auditLabel(activeRun.audit_type)}</span>
				</div>
				<div class="sa-meta-cell">
					<span class="sa-meta-label">{m.seo_audit_meta_checks()}</span>
					<span class="sa-meta-value sa-num">{activeRun.checks_passed}/{activeRun.checks_total}</span>
				</div>
			</section>

			<div class="sa-toolbar">
				<div class="sa-search">
					<Input
						type="search"
						placeholder={m.seo_audit_search()}
						bind:value={searchQuery}
					/>
				</div>
				<div class="sa-toolbar-controls">
					<Select
						bind:value={statusFilter}
						options={[
							{ value: 'all', label: m.seo_audit_filter_all() },
							{ value: 'issues', label: m.seo_audit_filter_issues() },
							{ value: 'passed', label: m.seo_audit_filter_passed() },
						]}
					/>
					<Select
						bind:value={displayMode}
						options={[
							{ value: 'grouped', label: m.seo_audit_display_grouped() },
							{ value: 'flat', label: m.seo_audit_display_flat() },
						]}
					/>
				</div>
			</div>

			{#if displayMode === 'grouped'}
				<div class="sa-groups">
					{#each groupedChecks as group (group.key)}
						<div class="sa-group">
							<button
								type="button"
								class="sa-group-head"
								aria-expanded={!collapsedGroups[group.key]}
								onclick={() => toggleGroup(group.key)}
							>
								<span class="sa-group-title">
									<Icon icon={collapsedGroups[group.key] ? ChevronRight : ChevronDown} size={14} />
									{group.label}
								</span>
								<span class="sa-group-count sa-num">{group.items.length}</span>
							</button>
							{#if !collapsedGroups[group.key]}
								<div class="sa-check-list">
									{#each group.items as item (item.id)}
										<div class="sa-check-row" data-expanded={Boolean(expandedIds[item.id])}>
											<button
												type="button"
												class="sa-check-trigger"
												aria-expanded={Boolean(expandedIds[item.id])}
												onclick={() => toggleCheck(item.id)}
											>
												<span class="sa-status-icon" data-status={item.status}>
													{#if item.status === 'pass'}
														<Icon icon={CheckCircle2} size={16} />
													{:else if item.status === 'fail'}
														<Icon icon={XCircle} size={16} />
													{:else if item.status === 'warn'}
														<Icon icon={AlertTriangle} size={16} />
													{:else}
														<Icon icon={Info} size={16} />
													{/if}
												</span>
												<span class="sa-check-title">{item.title}</span>
												<span class="sa-check-chevron">
													<Icon icon={expandedIds[item.id] ? ChevronDown : ChevronRight} size={14} />
												</span>
											</button>
											{#if expandedIds[item.id]}
												<div class="sa-check-detail">
													<p class="sa-check-summary">{item.summary}</p>
													{#if item.recommendation}
														<p class="sa-check-rec">{item.recommendation}</p>
													{/if}
													{#if item.status !== 'pass' && onAskKoda}
														<div class="sa-check-actions">
															<Button variant="secondary" size="sm" onclick={() => onAskKoda(item)}>
																<Icon icon={Sparkles} size={14} />
																{m.seo_audit_ask_koda()}
															</Button>
														</div>
													{/if}
												</div>
											{/if}
										</div>
									{/each}
								</div>
							{/if}
						</div>
					{/each}
				</div>
			{:else}
				<div class="sa-group">
					<div class="sa-check-list">
						{#each filteredChecks as item (item.id)}
							<div class="sa-check-row" data-expanded={Boolean(expandedIds[item.id])}>
								<button
									type="button"
									class="sa-check-trigger"
									aria-expanded={Boolean(expandedIds[item.id])}
									onclick={() => toggleCheck(item.id)}
								>
									<span class="sa-status-icon" data-status={item.status}>
										{#if item.status === 'pass'}
											<Icon icon={CheckCircle2} size={16} />
										{:else if item.status === 'fail'}
											<Icon icon={XCircle} size={16} />
										{:else if item.status === 'warn'}
											<Icon icon={AlertTriangle} size={16} />
										{:else}
											<Icon icon={Info} size={16} />
										{/if}
									</span>
									<span class="sa-check-title">{item.title}</span>
									<span class="sa-check-chevron">
										<Icon icon={expandedIds[item.id] ? ChevronDown : ChevronRight} size={14} />
									</span>
								</button>
								{#if expandedIds[item.id]}
									<div class="sa-check-detail">
										<p class="sa-check-summary">{item.summary}</p>
										{#if item.recommendation}
											<p class="sa-check-rec">{item.recommendation}</p>
										{/if}
										{#if item.status !== 'pass' && onAskKoda}
											<div class="sa-check-actions">
												<Button variant="secondary" size="sm" onclick={() => onAskKoda(item)}>
													<Icon icon={Sparkles} size={14} />
													{m.seo_audit_ask_koda()}
												</Button>
											</div>
										{/if}
									</div>
								{/if}
							</div>
						{/each}
					</div>
				</div>
			{/if}
		{/if}
	{:else if activeTab === 'history'}
		{#if !overview?.history.length}
			<StateBanner kind="empty" title={m.seo_audit_empty_title()} detail={m.seo_audit_history_empty()} />
		{:else}
			<div class="sa-table-wrap" data-nv-scroll>
				<table class="sa-table">
					<thead>
						<tr>
							<th>{m.seo_audit_col_audit()}</th>
							<th>{m.seo_audit_col_version()}</th>
							<th>{m.seo_audit_score_performance()}</th>
							<th>{m.seo_audit_score_accessibility()}</th>
							<th>{m.seo_audit_score_best_practices()}</th>
							<th>{m.seo_audit_score_seo()}</th>
							<th>{m.seo_audit_col_changes()}</th>
							<th>{m.seo_audit_col_when()}</th>
						</tr>
					</thead>
					<tbody>
						{#each overview.history as run (run.id)}
							<tr
								class="sa-history-row"
								class:selected={activeRun?.id === run.id}
								onclick={() => openHistoryRun(run)}
							>
								<td>{auditLabel(run.audit_type)}</td>
								<td class="sa-num">v{run.code_version}</td>
								<td class="sa-num">{run.performance_score ?? '—'}</td>
								<td class="sa-num">{run.accessibility_score ?? '—'}</td>
								<td class="sa-num">{run.best_practices_score ?? '—'}</td>
								<td class="sa-num">{run.seo_score ?? '—'}</td>
								<td>{run.changes_summary}</td>
								<td class="sa-muted">{formatWhen(run.created_at)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	{:else if overview}
		<div class="sa-autopilot">
			<section class="sa-card">
				<h3 class="sa-card-title">{m.seo_audit_autopilot_audits()}</h3>
				<div class="sa-setting-list">
					<div class="sa-setting-row">
						<div class="sa-setting-copy">
							<span class="sa-setting-label">{m.seo_audit_autopilot_quick()}</span>
							<span class="sa-setting-hint">{m.seo_audit_autopilot_quick_desc()}</span>
						</div>
						<Switch
							checked={overview.autopilot.quick_audit_enabled}
							disabled={!canEdit || savingAutopilot}
							label={m.seo_audit_autopilot_quick()}
							onchange={(next) => onSaveAutopilot?.({ quick_audit_enabled: next })}
						/>
					</div>

					<div class="sa-setting-row">
						<div class="sa-setting-copy">
							<span class="sa-setting-label">
								{m.seo_audit_autopilot_standard()}
								{#if !overview.can_use_paid_audits}
									<Badge tone="neutral">{m.branding_badge_plan_tag()}</Badge>
								{/if}
							</span>
							<span class="sa-setting-hint">{m.seo_audit_autopilot_standard_desc()}</span>
						</div>
						{#if overview.can_use_paid_audits}
							<Switch
								checked={overview.autopilot.standard_audit_enabled}
								disabled={!canEdit || savingAutopilot}
								label={m.seo_audit_autopilot_standard()}
								onchange={(next) => onSaveAutopilot?.({ standard_audit_enabled: next })}
							/>
						{:else}
							<Button variant="secondary" size="sm" href="/settings/billing">{m.seo_audit_upgrade()}</Button>
						{/if}
					</div>

					<div class="sa-setting-row">
						<div class="sa-setting-copy">
							<span class="sa-setting-label">
								{m.seo_audit_autopilot_comprehensive()}
								{#if !overview.can_use_paid_audits}
									<Badge tone="neutral">{m.branding_badge_plan_tag()}</Badge>
								{/if}
							</span>
							<span class="sa-setting-hint">{m.seo_audit_autopilot_comprehensive_desc()}</span>
						</div>
						{#if overview.can_use_paid_audits}
							<Switch
								checked={overview.autopilot.comprehensive_audit_enabled}
								disabled={!canEdit || savingAutopilot}
								label={m.seo_audit_autopilot_comprehensive()}
								onchange={(next) => onSaveAutopilot?.({ comprehensive_audit_enabled: next })}
							/>
						{:else}
							<Button variant="secondary" size="sm" href="/settings/billing">{m.seo_audit_upgrade()}</Button>
						{/if}
					</div>
				</div>
			</section>

			<section class="sa-card">
				<h3 class="sa-card-title">{m.seo_audit_autopilot_fixes()}</h3>
				<div class="sa-radio-list" role="radiogroup" aria-label={m.seo_audit_autopilot_fixes()}>
					{#each [
						{ value: 'off', label: m.seo_audit_autopilot_off(), hint: m.seo_audit_autopilot_off_desc(), recommended: false },
						{ value: 'critical_high', label: m.seo_audit_autopilot_critical(), hint: m.seo_audit_autopilot_critical_desc(), recommended: true },
						{ value: 'all', label: m.seo_audit_autopilot_all(), hint: m.seo_audit_autopilot_all_desc(), recommended: false },
					] as opt (opt.value)}
						<label class="sa-radio-row">
							<input
								type="radio"
								name="seo-auto-fix"
								value={opt.value}
								checked={overview.autopilot.auto_fix_mode === opt.value}
								disabled={!canEdit || savingAutopilot}
								onchange={() => onSaveAutopilot?.({ auto_fix_mode: opt.value })}
							/>
							<span class="sa-setting-copy">
								<span class="sa-setting-label">
									{opt.label}
									{#if opt.recommended}
										<Badge tone="accent">{m.seo_audit_autopilot_recommended()}</Badge>
									{/if}
								</span>
								<span class="sa-setting-hint">{opt.hint}</span>
							</span>
						</label>
					{/each}
				</div>

				<div class="sa-setting-row sa-setting-divider">
					<div class="sa-setting-copy">
						<span class="sa-setting-label">{m.seo_audit_autopilot_publish()}</span>
					</div>
					<Switch
						checked={overview.autopilot.auto_publish_fixes}
						disabled={!canEdit || savingAutopilot || overview.autopilot.auto_fix_mode === 'off'}
						label={m.seo_audit_autopilot_publish()}
						onchange={(next) => onSaveAutopilot?.({ auto_publish_fixes: next })}
					/>
				</div>
			</section>
		</div>
	{/if}
</div>

<style>
	.sa-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 16px;
		color: var(--nv-text);
		font-family: var(--nv-font-sans);
	}

	.sa-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		border-bottom: 1px solid var(--nv-border);
	}

	.sa-tabs {
		display: flex;
		align-items: center;
		gap: 20px;
		overflow-x: auto;
	}

	.sa-tab {
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		padding: 12px 0;
		font-size: var(--nv-text-md);
		font-weight: 400;
		color: var(--nv-text-2);
		cursor: pointer;
		white-space: nowrap;
		transition: color 140ms var(--nv-ease-out), border-color 140ms var(--nv-ease-out);
	}

	.sa-tab:hover {
		color: var(--nv-text);
	}

	.sa-tab.active {
		color: var(--nv-text);
		font-weight: 500;
		border-bottom-color: var(--nv-text);
	}

	.sa-skeleton {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.sa-ring-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}

	.sa-ring-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		padding: 16px 12px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
	}

	.sa-ring-wrap {
		position: relative;
		width: 60px;
		height: 60px;
		display: grid;
		place-items: center;
	}

	.sa-ring-svg {
		width: 60px;
		height: 60px;
		transform: rotate(-90deg);
	}

	.sa-ring-track {
		fill: none;
		stroke: var(--nv-border);
		stroke-width: 4;
	}

	.sa-ring-arc {
		fill: none;
		stroke: var(--nv-accent);
		stroke-width: 4;
		stroke-linecap: round;
	}

	.sa-ring-wrap[data-tone='warn'] .sa-ring-arc {
		stroke: var(--nv-warn);
	}

	.sa-ring-wrap[data-tone='danger'] .sa-ring-arc {
		stroke: var(--nv-danger);
	}

	.sa-ring-wrap[data-tone='neutral'] .sa-ring-arc {
		stroke: var(--nv-border);
	}

	.sa-ring-num {
		position: absolute;
		font-size: var(--nv-text-lg);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.sa-ring-label {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
		text-align: center;
	}

	.sa-meta-grid {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 12px;
		padding: 12px 16px;
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
	}

	.sa-meta-cell {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.sa-meta-label {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.sa-meta-value {
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.sa-num {
		font-variant-numeric: tabular-nums;
	}

	.sa-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.sa-search {
		flex: 1 1 200px;
		min-width: 0;
	}

	.sa-toolbar-controls {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
	}

	.sa-groups {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sa-group {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow: hidden;
	}

	.sa-group-head {
		width: 100%;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 12px 16px;
		background: var(--nv-surface-2);
		border: none;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		font-weight: 500;
		cursor: pointer;
	}

	.sa-group-title {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.sa-group-count {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.sa-check-list {
		display: flex;
		flex-direction: column;
	}

	.sa-check-row + .sa-check-row {
		border-top: 1px solid var(--nv-border);
	}

	.sa-check-trigger {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px 16px;
		background: transparent;
		border: none;
		text-align: left;
		color: var(--nv-text);
		font-size: var(--nv-text-md);
		cursor: pointer;
		transition: background 140ms var(--nv-ease-out);
	}

	.sa-check-trigger:hover {
		background: var(--nv-surface-2);
	}

	.sa-status-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.sa-status-icon[data-status='pass'] {
		color: var(--nv-accent);
	}

	.sa-status-icon[data-status='warn'] {
		color: var(--nv-warn);
	}

	.sa-status-icon[data-status='fail'] {
		color: var(--nv-danger);
	}

	.sa-check-title {
		flex: 1 1 auto;
		min-width: 0;
	}

	.sa-check-chevron {
		color: var(--nv-text-2);
		display: inline-flex;
	}

	.sa-check-detail {
		padding: 0 16px 16px 44px;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.sa-check-summary {
		margin: 0;
		font-size: var(--nv-text-md);
		color: var(--nv-text);
	}

	.sa-check-rec {
		margin: 0;
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	.sa-check-actions {
		padding-top: 4px;
	}

	.sa-table-wrap {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		overflow-x: auto;
	}

	.sa-table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--nv-text-md);
	}

	.sa-table th,
	.sa-table td {
		padding: 12px 16px;
		text-align: left;
		border-bottom: 1px solid var(--nv-border);
		white-space: nowrap;
	}

	.sa-table th {
		font-size: var(--nv-text-sm);
		font-weight: 500;
		color: var(--nv-text-2);
		background: var(--nv-surface-2);
	}

	.sa-history-row {
		cursor: pointer;
		transition: background 140ms var(--nv-ease-out);
	}

	.sa-history-row:hover,
	.sa-history-row.selected {
		background: var(--nv-surface-2);
	}

	.sa-muted {
		color: var(--nv-text-2);
	}

	.sa-autopilot {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.sa-card {
		background: var(--nv-surface);
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.sa-card-title {
		margin: 0;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sa-setting-list,
	.sa-radio-list {
		display: flex;
		flex-direction: column;
	}

	.sa-setting-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		padding: 12px 0;
	}

	.sa-setting-row + .sa-setting-row,
	.sa-setting-divider {
		border-top: 1px solid var(--nv-border);
	}

	.sa-radio-row {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 12px 0;
		cursor: pointer;
	}

	.sa-radio-row + .sa-radio-row {
		border-top: 1px solid var(--nv-border);
	}

	.sa-radio-row input {
		margin-top: 4px;
		accent-color: var(--nv-accent);
	}

	.sa-setting-copy {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.sa-setting-label {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		font-size: var(--nv-text-md);
		font-weight: 500;
		color: var(--nv-text);
	}

	.sa-setting-hint {
		font-size: var(--nv-text-sm);
		color: var(--nv-text-2);
	}

	@container (max-width: 640px) {
		.sa-ring-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.sa-meta-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.sa-toolbar {
			flex-direction: column;
			align-items: stretch;
		}

		.sa-search {
			flex: 0 0 auto;
		}

		.sa-toolbar-controls {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@container (max-width: 440px) {
		.sa-header {
			flex-direction: column;
			align-items: stretch;
			padding-bottom: 12px;
		}
	}
</style>
