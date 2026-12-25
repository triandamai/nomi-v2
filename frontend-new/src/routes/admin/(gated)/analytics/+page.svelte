<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { ArrowDown, ArrowUp, ArrowUpDown, Download } from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { goto, invalidateAll } from '$app/navigation';
	import { navigating } from '$app/state';
	import { appExamples } from '$lib/home/examples';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AnalyticsRange, AnalyticsSection, AnalyticsViewport } from '$lib/admin/api';
	import { compact, full } from '$lib/admin/format';
	import {
		analyticsHref,
		chatIsQuiet,
		crewMascotFor,
		exportHref,
		formatDecimal,
		formatPercent,
		homeIsQuiet,
		overviewIsQuiet,
		shortDay,
		sortCrewRows,
		type CrewSortKey,
		type SortDirection,
	} from '$lib/admin/analytics';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import '$lib/ui/tokens.css';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import AnalyticsChartCard from './AnalyticsChartCard.svelte';
	import BuildJourneyCard from './BuildJourneyCard.svelte';

	let { data } = $props();

	const language = getLocale();
	let activeSection = $derived<AnalyticsSection>(data.section);
	let activeRange = $derived<AnalyticsRange>(data.range);
	let activeViewport = $derived<AnalyticsViewport>(data.viewport);
	let sortKey = $state<CrewSortKey>('turns');
	let sortDir = $state<SortDirection>('desc');
	let retrying = $state(false);

	function detectTheme(pref: string | undefined): 'light' | 'dark' {
		if (browser) {
			const attr = document.documentElement.dataset.theme;
			if (attr === 'light' || attr === 'dark') return attr;
			return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
		}
		return pref === 'light' ? 'light' : 'dark';
	}

	let resolvedTheme = $state<'light' | 'dark'>(detectTheme(untrack(() => data.theme)));

	onMount(() => {
		resolvedTheme = detectTheme(data.theme);
		const observer = new MutationObserver(() => {
			resolvedTheme = detectTheme(data.theme);
		});
		observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
		const media = window.matchMedia('(prefers-color-scheme: light)');
		const onMedia = () => {
			resolvedTheme = detectTheme(data.theme);
		};
		media.addEventListener('change', onMedia);
		return () => {
			observer.disconnect();
			media.removeEventListener('change', onMedia);
		};
	});

	const isRefreshing = $derived(
		retrying || (navigating.to !== null && navigating.to.url.pathname === '/admin/analytics'),
	);

	const rangeOptions = $derived([
		{ value: '7d', label: m.admin_analytics_range_7d() },
		{ value: '30d', label: m.admin_analytics_range_30d() },
		{ value: '90d', label: m.admin_analytics_range_90d() },
	]);

	const viewportOptions = $derived([
		{ value: 'all', label: m.admin_analytics_viewport_all() },
		{ value: 'desktop', label: m.admin_analytics_viewport_desktop() },
		{ value: 'mobile', label: m.admin_analytics_viewport_mobile() },
	]);

	const sectionOptions = $derived([
		{ value: 'overview', label: m.admin_analytics_tab_overview() },
		{ value: 'home', label: m.admin_analytics_tab_home() },
		{ value: 'chat', label: m.admin_analytics_tab_chat() },
	]);

	const csvUrl = $derived(
		exportHref({
			range: activeRange,
			viewport: activeViewport,
			section: activeSection,
		}),
	);

	function navigateFilters(next: {
		range?: AnalyticsRange;
		viewport?: AnalyticsViewport;
		section?: AnalyticsSection;
	}) {
		const target = analyticsHref({
			range: next.range ?? activeRange,
			viewport: next.viewport ?? activeViewport,
			section: next.section ?? activeSection,
		});
		void goto(target, { keepFocus: true, noScroll: true, replaceState: true });
	}

	async function retryLoad() {
		retrying = true;
		try {
			await invalidateAll();
		} finally {
			retrying = false;
		}
	}

	function toggleSort(key: CrewSortKey) {
		if (sortKey === key) {
			sortDir = sortDir === 'desc' ? 'asc' : 'desc';
		} else {
			sortKey = key;
			sortDir = key === 'name' ? 'asc' : 'desc';
		}
	}

	function stepLabel(step: string): string {
		if (step === 'home_visit') return m.admin_analytics_step_home_visit();
		if (step === 'prompt_sent') return m.admin_analytics_step_prompt_sent();
		if (step === 'reply_completed') return m.admin_analytics_step_reply_completed();
		if (step === 'returned_d7') return m.admin_analytics_step_returned_d7();
		return step;
	}

	function modeLabel(key: string): string {
		if (key === 'app') return m.admin_analytics_mode_app();
		if (key === 'deck') return m.admin_analytics_mode_deck();
		return m.admin_analytics_mode_chat();
	}

	function entryLabel(key: string): string {
		if (key === 'composer') return m.admin_analytics_entry_composer();
		if (key === 'starter') return m.admin_analytics_entry_starter();
		if (key === 'community') return m.admin_analytics_entry_community();
		if (key === 'continue') return m.admin_analytics_entry_continue();
		return m.admin_analytics_entry_other();
	}

	function communityLabel(key: string): string {
		if (key === 'remix') return m.admin_analytics_comm_remix();
		if (key === 'filter') return m.admin_analytics_comm_filter();
		return m.admin_analytics_comm_preview();
	}

	function viewportLabel(key: string): string {
		if (key === 'desktop') return m.admin_analytics_viewport_desktop();
		if (key === 'tablet') return m.admin_analytics_viewport_tablet();
		if (key === 'mobile') return m.admin_analytics_viewport_mobile();
		return m.admin_analytics_viewport_all();
	}

	function reasonLabel(key: string): string {
		if (key === 'wrong_crew') return m.admin_analytics_reason_wrong_crew();
		if (key === 'inaccurate') return m.admin_analytics_reason_inaccurate();
		if (key === 'too_long') return m.admin_analytics_reason_too_long();
		if (key === 'wrong_memory') return m.admin_analytics_reason_wrong_memory();
		if (key === 'ignored') return m.admin_analytics_reason_ignored();
		if (key === 'not_relevant') return m.admin_analytics_reason_not_relevant();
		if (key === 'outdated') return m.admin_analytics_reason_outdated();
		if (key === 'unsafe') return m.admin_analytics_reason_unsafe();
		return m.admin_analytics_reason_other();
	}

	function diagnosticLabel(key: string): string {
		if (key === 'vision_blocked') return m.admin_analytics_diag_vision_blocked();
		if (key === 'locked') return m.admin_analytics_diag_locked();
		if (key === 'no_text') return m.admin_analytics_diag_no_text();
		if (key === 'damaged') return m.admin_analytics_diag_damaged();
		if (key === 'partial') return m.admin_analytics_diag_partial();
		return key;
	}

	function starterLabel(key: string): string {
		if (key === 'pos_qris') return m.home_starter_pos_label();
		if (key === 'bca_recap') return m.home_starter_bca_label();
		if (key === 'pitch_deck') return m.home_starter_deck_label();
		return appExamples().find((example) => example.key === key)?.label ?? key.replace(/_/g, ' ');
	}

	const currentLoaded = $derived(
		activeSection === 'home' ? data.home : activeSection === 'chat' ? data.chat : data.overview,
	);
</script>

<div class="an-root" data-nv-root data-theme={resolvedTheme}>
	<header class="an-header">
		<div class="an-heading">
			<h1 class="an-title">{m.admin_analytics_title()}</h1>
			<p class="an-intro">{m.admin_analytics_intro()}</p>
		</div>

		<Button variant="secondary" size="md" href={csvUrl} class="an-export-btn">
			<Icon icon={Download} size={14} />
			<span>{m.admin_analytics_export_csv()}</span>
		</Button>
	</header>

	<div class="an-toolbar">
		<nav class="an-tabs" aria-label={m.admin_analytics_section_label()}>
			<Segmented
				ariaLabel={m.admin_analytics_section_label()}
				size="sm"
				options={sectionOptions}
				value={activeSection}
				onchange={(val) => navigateFilters({ section: val as AnalyticsSection })}
				class="an-tabs-seg"
			/>
		</nav>

		<div class="an-filter-group">
			<Segmented
				ariaLabel={m.admin_analytics_range_label()}
				size="sm"
				options={rangeOptions}
				value={activeRange}
				onchange={(val) => navigateFilters({ range: val as AnalyticsRange })}
			/>
			<Segmented
				ariaLabel={m.admin_analytics_viewport_label()}
				size="sm"
				options={viewportOptions}
				value={activeViewport}
				onchange={(val) => navigateFilters({ viewport: val as AnalyticsViewport })}
			/>
		</div>
	</div>

	{#if isRefreshing}
		<section class="an-loading" role="status" aria-busy="true" aria-label={m.admin_analytics_loading_label()}>
			<div class="an-kpi-grid">
				{#each [0, 1, 2, 3] as idx (idx)}
					<Card padding="md">
						<div class="an-skel-stack">
							<Skeleton shape="line" width="52%" height="12px" />
							<Skeleton shape="line" width="38%" height="26px" />
							<Skeleton shape="line" width="76%" height="12px" />
						</div>
					</Card>
				{/each}
			</div>
			<Card padding="md">
				<div class="an-skel-stack">
					<Skeleton shape="line" width="28%" height="14px" />
					<Skeleton shape="card" height="184px" />
				</div>
			</Card>
		</section>
	{:else if !currentLoaded.ok}
		<StateBanner
			kind="error"
			title={m.admin_analytics_failed_title()}
			detail={m.admin_analytics_failed_detail()}
			actionLabel={m.admin_analytics_retry()}
			onAction={() => void retryLoad()}
		/>
	{:else if activeSection === 'overview' && data.overview.ok}
		{@const ov = data.overview.data}
		{#if data.journeys.ok}
			<BuildJourneyCard journeys={data.journeys.data} {language} />
		{/if}
		{#if overviewIsQuiet(ov)}
			<StateBanner
				kind="empty"
				title={m.admin_analytics_empty_title()}
				detail={m.admin_analytics_empty_detail()}
			/>
		{:else}
			<section class="an-kpi-grid" aria-label={m.admin_analytics_tab_overview()}>
				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_kpi_active()}</span>
					<div class="an-kpi-val-row">
						<strong class="an-kpi-value" title={full(ov.kpis.dau, language)}>
							{compact(ov.kpis.dau, language)} / {compact(ov.kpis.wau, language)}
						</strong>
						<Badge tone="accent">{m.admin_analytics_kpi_stickiness({ pct: formatPercent(ov.kpis.stickiness_pct, language) })}</Badge>
					</div>
					<span class="an-kpi-note">
						{m.admin_analytics_kpi_active_note({
							dau: full(ov.kpis.dau, language),
							wau: full(ov.kpis.wau, language),
							mau: full(ov.kpis.mau, language),
						})}
					</span>
				</Card>

				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_kpi_home_prompt()}</span>
					<strong class="an-kpi-value">{formatPercent(ov.kpis.home_to_prompt_pct, language)}</strong>
					<span class="an-kpi-note">
						{m.admin_analytics_kpi_prompts_note({ count: full(ov.kpis.total_prompts, language) })}
					</span>
				</Card>

				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_kpi_completion()}</span>
					<strong class="an-kpi-value">{formatPercent(ov.kpis.reply_completion_pct, language)}</strong>
					<span class="an-kpi-note">
						{m.admin_analytics_kpi_replies_note({ count: full(ov.kpis.total_replies, language) })}
					</span>
				</Card>

				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_kpi_feedback()}</span>
					<strong class="an-kpi-value">{formatPercent(ov.kpis.positive_feedback_pct, language)}</strong>
					<span class="an-kpi-note">
						{m.admin_analytics_kpi_shares_note({
							shares: full(ov.kpis.shares_created, language),
							views: full(ov.kpis.shared_views, language),
						})}
					</span>
				</Card>
			</section>

			<AnalyticsChartCard
				title={m.admin_analytics_daily_title()}
				chart="line"
				locale={language === 'id' ? 'id-ID' : 'en-US'}
				chartLabel={m.admin_usage_view_chart()}
				tableLabel={m.admin_usage_view_table()}
				labels={ov.daily.map((d) => shortDay(d.date, language))}
				series={[
					{ name: m.admin_analytics_series_prompts(), values: ov.daily.map((d) => d.prompts) },
					{ name: m.admin_analytics_series_replies(), values: ov.daily.map((d) => d.replies) },
					{ name: m.admin_analytics_series_active(), values: ov.daily.map((d) => d.active_users) },
				]}
			/>

			<Card padding="md">
				<header class="an-card-head">
					<div class="an-card-copy">
						<h2 class="an-card-title">{m.admin_analytics_funnel_title()}</h2>
						<p class="an-card-note">{m.admin_analytics_funnel_note()}</p>
					</div>
				</header>
				<ol class="an-bar-list">
					{#each ov.funnel as step (step.step)}
						{@const ratio = Math.max(0, Math.min(1, step.pct / 100))}
						<li class="an-bar-item">
							<div class="an-bar-meta">
								<span class="an-bar-name">{stepLabel(step.step)}</span>
								<span class="an-bar-nums">
									<span class="an-bar-count">{m.admin_analytics_users_count({ count: full(step.users, language) })}</span>
									<strong class="an-bar-pct">{formatPercent(step.pct, language)}</strong>
								</span>
							</div>
							<div class="an-bar-track" aria-hidden="true">
								<span class="an-bar-fill" style={`transform: scaleX(${ratio})`}></span>
							</div>
						</li>
					{/each}
				</ol>
			</Card>
		{/if}
	{:else if activeSection === 'home' && data.home.ok}
		{@const hm = data.home.data}
		{#if homeIsQuiet(hm)}
			<StateBanner
				kind="empty"
				title={m.admin_analytics_empty_title()}
				detail={m.admin_analytics_empty_detail()}
			/>
		{:else}
			<div class="an-two-col">
				{#if hm.composer_modes.length > 0}
					<AnalyticsChartCard
						title={m.admin_analytics_home_modes_title()}
						chart="donut"
						locale={language === 'id' ? 'id-ID' : 'en-US'}
						chartLabel={m.admin_usage_view_chart()}
						tableLabel={m.admin_usage_view_table()}
						labels={hm.composer_modes.map((item) => modeLabel(item.key))}
						series={[{ name: m.admin_analytics_col_count(), values: hm.composer_modes.map((item) => item.count) }]}
					/>
				{/if}

				{#if hm.entry_points.length > 0}
					<AnalyticsChartCard
						title={m.admin_analytics_home_entries_title()}
						chart="bar"
						locale={language === 'id' ? 'id-ID' : 'en-US'}
						chartLabel={m.admin_usage_view_chart()}
						tableLabel={m.admin_usage_view_table()}
						labels={hm.entry_points.map((item) => entryLabel(item.key))}
						series={[{ name: m.admin_analytics_col_count(), values: hm.entry_points.map((item) => item.count) }]}
					/>
				{/if}
			</div>

			<div class="an-two-col">
				<Card padding="md">
					<header class="an-card-head">
						<h2 class="an-card-title">{m.admin_analytics_home_crew_funnel_title()}</h2>
						<Badge tone={hm.custom_crew_funnel.abandoned_pct > 50 ? 'warn' : 'neutral'}>
							{m.admin_analytics_home_crew_drop({ pct: formatPercent(hm.custom_crew_funnel.abandoned_pct, language) })}
						</Badge>
					</header>
					{@const crewBase = Math.max(hm.custom_crew_funnel.opened, 1)}
					<ol class="an-bar-list">
						{#each [
							{ key: 'opened', label: m.admin_analytics_home_crew_opened(), value: hm.custom_crew_funnel.opened },
							{ key: 'step1', label: m.admin_analytics_home_crew_step1(), value: hm.custom_crew_funnel.step1_done },
							{ key: 'created', label: m.admin_analytics_home_crew_created(), value: hm.custom_crew_funnel.created },
						] as row (row.key)}
							{@const ratio = hm.custom_crew_funnel.opened > 0 ? Math.min(1, row.value / crewBase) : 0}
							<li class="an-bar-item">
								<div class="an-bar-meta">
									<span class="an-bar-name">{row.label}</span>
									<strong class="an-bar-pct">{full(row.value, language)}</strong>
								</div>
								<div class="an-bar-track" aria-hidden="true">
									<span class="an-bar-fill an-bar-fill-info" style={`transform: scaleX(${ratio})`}></span>
								</div>
							</li>
						{/each}
					</ol>
				</Card>

				<Card padding="md">
					<header class="an-card-head">
						<h2 class="an-card-title">{m.admin_analytics_home_palette_title()}</h2>
						<Badge tone={hm.palette.zero_result_pct > 25 ? 'warn' : 'accent'}>
							{m.admin_analytics_home_palette_zero({ pct: formatPercent(hm.palette.zero_result_pct, language) })}
						</Badge>
					</header>
					<div class="an-mini-stats">
						<div class="an-mini-stat">
							<span class="an-mini-label">{m.admin_analytics_home_palette_opens()}</span>
							<strong class="an-mini-value">{full(hm.palette.opens, language)}</strong>
						</div>
						<div class="an-mini-stat">
							<span class="an-mini-label">{m.admin_analytics_home_palette_selections()}</span>
							<strong class="an-mini-value">{full(hm.palette.selections, language)}</strong>
						</div>
					</div>
				</Card>
			</div>

			<div class="an-two-col">
				{#if hm.top_starters.length > 0}
					<Card padding="none">
						<header class="an-table-head">
							<h2 class="an-card-title">{m.admin_analytics_home_starters_title()}</h2>
						</header>
						<div class="an-table-scroll" data-nv-scroll role="region" aria-label={m.admin_analytics_home_starters_title()}>
							<table class="an-table">
								<thead>
									<tr>
										<th scope="col">{m.admin_analytics_col_starter()}</th>
										<th scope="col">{m.admin_analytics_col_crew()}</th>
										<th scope="col" class="an-num">{m.admin_analytics_col_clicks()}</th>
									</tr>
								</thead>
								<tbody>
									{#each hm.top_starters as s (`${s.starter_key}-${s.agent}`)}
										<tr>
											<td>{starterLabel(s.starter_key)}</td>
											<td>{s.agent}</td>
											<td class="an-num">{full(s.clicks, language)}</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</Card>
				{:else}
					<Card padding="md">
						<h2 class="an-card-title">{m.admin_analytics_home_starters_title()}</h2>
						<p class="an-empty-copy">{m.admin_analytics_home_starters_empty()}</p>
					</Card>
				{/if}

				<div class="an-stack">
					{#if hm.viewport_split.length > 0}
						<Card padding="none">
							<header class="an-table-head">
								<h2 class="an-card-title">{m.admin_analytics_home_viewports_title()}</h2>
							</header>
							<div class="an-table-scroll" data-nv-scroll role="region" aria-label={m.admin_analytics_home_viewports_title()}>
								<table class="an-table">
									<thead>
										<tr>
											<th scope="col">{m.admin_analytics_col_viewport()}</th>
											<th scope="col" class="an-num">{m.admin_analytics_col_visits()}</th>
											<th scope="col" class="an-num">{m.admin_analytics_col_submits()}</th>
										</tr>
									</thead>
									<tbody>
										{#each hm.viewport_split as vp (vp.viewport)}
											<tr>
												<td>{viewportLabel(vp.viewport)}</td>
												<td class="an-num">{full(vp.visits, language)}</td>
												<td class="an-num">{full(vp.submits, language)}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						</Card>
					{/if}
					{#if hm.community_actions.length > 0}
						<Card padding="none">
							<header class="an-table-head">
								<h2 class="an-card-title">{m.admin_analytics_home_community_title()}</h2>
							</header>
							<div class="an-table-scroll" data-nv-scroll role="region" aria-label={m.admin_analytics_home_community_title()}>
								<table class="an-table">
									<thead>
										<tr>
											<th scope="col">{m.admin_analytics_col_action()}</th>
											<th scope="col" class="an-num">{m.admin_analytics_col_count()}</th>
											<th scope="col" class="an-num">{m.admin_analytics_col_share()}</th>
										</tr>
									</thead>
									<tbody>
										{#each hm.community_actions as item (item.key)}
											<tr>
												<td>{communityLabel(item.key)}</td>
												<td class="an-num">{full(item.count, language)}</td>
												<td class="an-num">{formatPercent(item.share_pct, language)}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						</Card>
					{/if}
				</div>
			</div>
		{/if}
	{:else if activeSection === 'chat' && data.chat.ok}
		{@const ch = data.chat.data}
		{#if chatIsQuiet(ch)}
			<StateBanner
				kind="empty"
				title={m.admin_analytics_empty_title()}
				detail={m.admin_analytics_empty_detail()}
			/>
		{:else}
			{@const sortedCrew = sortCrewRows(ch.crew_leaderboard, sortKey, sortDir)}
			<section class="an-kpi-grid" aria-label={m.admin_analytics_tab_chat()}>
				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_chat_dm()}</span>
					<strong class="an-kpi-value">{full(ch.thread_mix.dm_sessions, language)}</strong>
				</Card>
				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_chat_group()}</span>
					<strong class="an-kpi-value">{full(ch.thread_mix.group_sessions, language)}</strong>
				</Card>
				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_chat_project()}</span>
					<strong class="an-kpi-value">{full(ch.thread_mix.project_sessions, language)}</strong>
				</Card>
				<Card padding="md" class="an-kpi-card">
					<span class="an-kpi-label">{m.admin_analytics_chat_avg_turns()}</span>
					<strong class="an-kpi-value">{formatDecimal(ch.thread_mix.avg_turns_per_session, language)}</strong>
				</Card>
			</section>

			<Card padding="none">
				<header class="an-table-head">
					<div class="an-card-copy">
						<h2 class="an-card-title">{m.admin_analytics_chat_leaderboard_title()}</h2>
						<p class="an-card-note">{m.admin_analytics_chat_leaderboard_note()}</p>
					</div>
				</header>

				{#if sortedCrew.length === 0}
					<p class="an-empty-copy an-empty-pad">{m.admin_analytics_chat_leaderboard_empty()}</p>
				{:else}
					<div class="an-table-scroll" data-nv-scroll role="region" aria-label={m.admin_analytics_chat_leaderboard_title()}>
						<table class="an-table">
							<thead>
								<tr>
									{#each [
										{ key: 'name', label: m.admin_analytics_col_crew(), align: 'start' },
										{ key: 'turns', label: m.admin_analytics_col_turns(), align: 'end' },
										{ key: 'unique_users', label: m.admin_analytics_col_people(), align: 'end' },
										{ key: 'group_turns', label: m.admin_analytics_col_group(), align: 'end' },
										{ key: 'positive_pct', label: m.admin_analytics_col_positive(), align: 'end' },
										{ key: 'stop_pct', label: m.admin_analytics_col_stopped(), align: 'end' },
										{ key: 'error_pct', label: m.admin_analytics_col_errors(), align: 'end' },
									] as col (col.key)}
										<th
											scope="col"
											class={col.align === 'end' ? 'an-num' : ''}
											aria-sort={sortKey === col.key ? (sortDir === 'asc' ? 'ascending' : 'descending') : 'none'}
										>
											<button
												type="button"
												class="an-sort-btn"
												class:an-sort-end={col.align === 'end'}
												onclick={() => toggleSort(col.key as CrewSortKey)}
											>
												<span>{col.label}</span>
												<Icon
													icon={sortKey === col.key ? (sortDir === 'asc' ? ArrowUp : ArrowDown) : ArrowUpDown}
													size={12}
												/>
											</button>
										</th>
									{/each}
								</tr>
							</thead>
							<tbody>
								{#each sortedCrew as crew (crew.agent_type)}
									{@const mascot = crewMascotFor(crew.agent_type)}
									<tr>
										<td>
											<div class="an-crew-cell">
												{#if mascot}
													<Mascot agent={mascot} size={20} live={false} />
												{/if}
												<span class="an-crew-name">{crew.name}</span>
												{#if crew.is_custom}
													<Badge tone="violet">{m.admin_analytics_badge_custom()}</Badge>
												{/if}
											</div>
										</td>
										<td class="an-num">{full(crew.turns, language)}</td>
										<td class="an-num">{full(crew.unique_users, language)}</td>
										<td class="an-num">{full(crew.group_turns, language)}</td>
										<td class="an-num">{formatPercent(crew.positive_pct, language)}</td>
										<td class="an-num">{formatPercent(crew.stop_pct, language)}</td>
										<td class="an-num">{formatPercent(crew.error_pct, language)}</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</Card>

			<Card padding="md">
				<header class="an-card-head">
					<h2 class="an-card-title">{m.admin_analytics_chat_features_title()}</h2>
				</header>
				<div class="an-feature-grid">
					{#each [
						{ label: m.admin_analytics_feat_mentions(), value: full(ch.feature_adoption.mentions, language) },
						{ label: m.admin_analytics_feat_voice(), value: full(ch.feature_adoption.voice_sends, language) },
						{ label: m.admin_analytics_feat_uploads(), value: full(ch.feature_adoption.attachments, language) },
						{ label: m.admin_analytics_feat_vision(), value: full(ch.feature_adoption.vision_switches, language) },
						{ label: m.admin_analytics_feat_made_ready(), value: full(ch.feature_adoption.made_files_ready, language) },
						{ label: m.admin_analytics_feat_made_dl(), value: full(ch.feature_adoption.made_files_downloaded, language) },
						{ label: m.admin_analytics_feat_plans(), value: full(ch.feature_adoption.plans_started, language) },
						{
							label: m.admin_analytics_feat_approvals(),
							value: `${full(ch.feature_adoption.approvals_approved, language)} / ${full(ch.feature_adoption.approvals_denied, language)}`,
						},
						{ label: m.admin_analytics_feat_regenerates(), value: full(ch.feature_adoption.regenerates, language) },
						{ label: m.admin_analytics_feat_model_switches(), value: full(ch.feature_adoption.model_switches, language) },
					] as feat (feat.label)}
						<div class="an-feat-tile">
							<span class="an-mini-label">{feat.label}</span>
							<strong class="an-feat-value">{feat.value}</strong>
						</div>
					{/each}
				</div>
			</Card>

			<div class="an-two-col">
				<Card padding="md">
					<header class="an-card-head">
						<h2 class="an-card-title">{m.admin_analytics_chat_reasons_title()}</h2>
					</header>
					{#if ch.feedback_reasons.length === 0}
						<p class="an-empty-copy">{m.admin_analytics_chat_reasons_empty()}</p>
					{:else}
						<ul class="an-bar-list">
							{#each ch.feedback_reasons as reason (reason.key)}
								{@const ratio = Math.max(0, Math.min(1, reason.share_pct / 100))}
								<li class="an-bar-item">
									<div class="an-bar-meta">
										<span class="an-bar-name">{reasonLabel(reason.key)}</span>
										<span class="an-bar-nums">
											<span class="an-bar-count">{full(reason.count, language)}</span>
											<strong class="an-bar-pct">{formatPercent(reason.share_pct, language)}</strong>
										</span>
									</div>
									<div class="an-bar-track" aria-hidden="true">
										<span class="an-bar-fill an-bar-fill-warn" style={`transform: scaleX(${ratio})`}></span>
									</div>
								</li>
							{/each}
						</ul>
					{/if}
				</Card>

				<div class="an-stack">
					{#if ch.attachment_issues.length > 0}
						<Card padding="none">
							<header class="an-table-head">
								<h2 class="an-card-title">{m.admin_analytics_chat_attachments_title()}</h2>
							</header>
							<div class="an-table-scroll" data-nv-scroll role="region" aria-label={m.admin_analytics_chat_attachments_title()}>
								<table class="an-table">
									<thead>
										<tr>
											<th scope="col">{m.admin_analytics_col_issue()}</th>
											<th scope="col" class="an-num">{m.admin_analytics_col_count()}</th>
											<th scope="col" class="an-num">{m.admin_analytics_col_recovered()}</th>
										</tr>
									</thead>
									<tbody>
										{#each ch.attachment_issues as item (item.diagnostic)}
											<tr>
												<td>{diagnosticLabel(item.diagnostic)}</td>
												<td class="an-num">{full(item.count, language)}</td>
												<td class="an-num">{full(item.recovered_count, language)}</td>
											</tr>
										{/each}
									</tbody>
								</table>
							</div>
						</Card>
					{:else}
						<Card padding="md">
							<h2 class="an-card-title">{m.admin_analytics_chat_attachments_title()}</h2>
							<p class="an-empty-copy">{m.admin_analytics_chat_attachments_empty()}</p>
						</Card>
					{/if}

					<Card padding="md">
						<header class="an-card-head">
							<h2 class="an-card-title">{m.admin_analytics_chat_shares_title()}</h2>
							{#if ch.shares.open_reports > 0}
								<Badge tone="danger">{full(ch.shares.open_reports, language)} {m.admin_analytics_shares_reports()}</Badge>
							{/if}
						</header>
						<div class="an-mini-stats">
							<div class="an-mini-stat">
								<span class="an-mini-label">{m.admin_analytics_shares_created()}</span>
								<strong class="an-mini-value">{full(ch.shares.created, language)}</strong>
							</div>
							<div class="an-mini-stat">
								<span class="an-mini-label">{m.admin_analytics_shares_views()}</span>
								<strong class="an-mini-value">{full(ch.shares.total_views, language)}</strong>
							</div>
							<div class="an-mini-stat">
								<span class="an-mini-label">{m.admin_analytics_shares_masked()}</span>
								<strong class="an-mini-value">{formatPercent(ch.shares.masked_pct, language)}</strong>
							</div>
							<div class="an-mini-stat">
								<span class="an-mini-label">{m.admin_analytics_shares_files_open()}</span>
								<strong class="an-mini-value">{formatPercent(ch.shares.files_open_pct, language)}</strong>
							</div>
						</div>
					</Card>
				</div>
			</div>
		{/if}
	{/if}
</div>

<style>
	.an-root {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 20px;
		background: transparent;
		color: var(--nv-text);
		min-width: 0;
	}

	.an-header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px 16px;
	}

	.an-heading {
		display: flex;
		flex-direction: column;
		gap: 4px;
		min-width: 0;
	}

	.an-title {
		margin: 0;
		font-size: 22px;
		line-height: 1.2;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.an-intro {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.an-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px 12px;
		min-width: 0;
	}

	.an-filter-group {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.an-tabs {
		display: flex;
		align-items: center;
		min-width: 0;
	}

	.an-tabs :global(.an-tabs-seg) {
		width: min(300px, 100%);
	}

	.an-loading,
	.an-stack {
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-width: 0;
	}

	.an-skel-stack {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.an-kpi-grid {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 12px;
	}

	.an-root :global(.an-kpi-card) {
		display: flex;
		flex-direction: column;
		gap: 8px;
		min-width: 0;
	}

	.an-kpi-val-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px 8px;
		min-width: 0;
	}

	.an-kpi-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
		min-width: 0;
	}

	.an-kpi-value {
		font-size: 24px;
		line-height: 1.15;
		font-weight: 600;
		letter-spacing: -0.02em;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.an-kpi-note {
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.an-two-col {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 16px;
		align-items: start;
	}

	.an-card-head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		margin-bottom: 14px;
	}

	.an-card-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.an-card-title {
		margin: 0;
		font-size: 15px;
		line-height: 1.3;
		font-weight: 600;
		letter-spacing: -0.01em;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.an-card-note {
		margin: 0;
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.an-bar-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.an-bar-item {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.an-bar-meta {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 12px;
		font-size: 13px;
	}

	.an-bar-name {
		color: var(--nv-text);
		font-weight: 500;
		min-width: 0;
	}

	.an-bar-nums {
		display: inline-flex;
		align-items: baseline;
		gap: 8px;
		flex-shrink: 0;
		font-variant-numeric: tabular-nums;
	}

	.an-bar-count {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.an-bar-pct {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
	}

	.an-bar-track {
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		overflow: hidden;
	}

	.an-bar-fill {
		display: block;
		width: 100%;
		height: 100%;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transform-origin: left center;
		transition: transform var(--nv-dur-menu) var(--nv-ease-out);
	}

	.an-bar-fill-info {
		background: var(--nv-info);
	}

	.an-bar-fill-warn {
		background: var(--nv-warn);
	}

	.an-mini-stats {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	.an-mini-stat,
	.an-feat-tile {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
		min-width: 0;
	}

	.an-mini-label {
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.an-mini-value {
		font-size: 20px;
		line-height: 1.2;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.an-feature-grid {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 10px;
	}

	.an-feat-value {
		font-size: 17px;
		line-height: 1.25;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text);
	}

	.an-table-head {
		padding: 14px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.an-table-scroll {
		overflow-x: auto;
		-webkit-overflow-scrolling: touch;
		touch-action: pan-x pan-y;
	}

	.an-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13px;
	}

	.an-table th {
		padding: 8px 14px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-rail);
		text-align: left;
		font-weight: 500;
		color: var(--nv-text-2);
		white-space: nowrap;
	}

	.an-table td {
		padding: 10px 14px;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text);
		white-space: nowrap;
	}

	.an-table tbody tr:last-child td {
		border-bottom: none;
	}

	.an-num {
		text-align: right;
		font-variant-numeric: tabular-nums;
	}

	.an-sort-btn {
		width: 100%;
		display: inline-flex;
		align-items: center;
		justify-content: flex-start;
		gap: 4px;
		padding: 4px 0;
		border: none;
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
		user-select: none;
		touch-action: manipulation;
		transition: color var(--nv-dur-fast) ease;
	}

	.an-sort-end {
		justify-content: flex-end;
	}

	@media (hover: hover) and (pointer: fine) {
		.an-sort-btn:hover {
			color: var(--nv-text);
		}
	}

	.an-sort-btn:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
		border-radius: var(--nv-r-xs);
	}

	.an-crew-cell {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.an-crew-name {
		font-weight: 500;
		color: var(--nv-text);
	}

	.an-empty-copy {
		margin: 8px 0 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.an-empty-pad {
		margin: 0;
		padding: 16px;
	}

	@container (max-width: 900px) {
		.an-kpi-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.an-two-col {
			grid-template-columns: minmax(0, 1fr);
		}

		.an-feature-grid {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}

	@container (max-width: 440px) {
		.an-header :global(.an-export-btn) {
			width: 100%;
		}

		.an-tabs,
		.an-filter-group {
			width: 100%;
		}

		.an-filter-group > :global(*) {
			flex: 1 1 100%;
		}

		.an-tabs :global(.an-tabs-seg) {
			width: 100%;
		}

		.an-feature-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.an-kpi-value {
			font-size: 20px;
		}
	}

	@container (max-width: 320px) {
		.an-kpi-grid,
		.an-mini-stats {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.an-bar-fill {
			transition: none;
		}
	}
</style>
