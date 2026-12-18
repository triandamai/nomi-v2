<script lang="ts">
	import { enhance } from '$app/forms';
	import { ArrowDownRight, ArrowUpRight, Check, DoorClosed, Film, Image as ImageIcon, Link2, MailWarning, Minus, Search, Trophy } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { dateTime } from '$lib/admin/format';
	import { change, countOf, insightsOf, RANGES, ratio, VISITS_KEPT_DAYS, weekly, type Change, type SourceRow } from '$lib/admin/waitlist';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import StatTile from '$lib/ds/admin/StatTile.svelte';
	import UsageChart, { type ChartBar } from '$lib/ds/admin/UsageChart.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import { attachStreamVideo, isVideoSource } from '$lib/media/hls';
	import { formatLaunchTokens } from '$lib/waitlist/referrals';
	import { resolvePublicAssetUrl } from '$lib/waitlist/video';
	import FunnelSteps from './_components/FunnelSteps.svelte';
	import SourceList from './_components/SourceList.svelte';

	let { data, form } = $props();

	const language = getLocale();
	const tag = language === 'en' ? 'en-GB' : 'id-ID';
	const number = (value: number) => value.toLocaleString(tag);
	const percent = (share: number) => `${(share * 100).toLocaleString(tag, { maximumFractionDigits: 1 })}%`;
	const perDay = (value: number) => value.toLocaleString(tag, { maximumFractionDigits: value < 10 ? 1 : 0 });
	const canManage = $derived(can(data.access, 'waitlist', 'manage'));
	const initiallyOpen = () => (data.summary.ok ? data.summary.data.settings.status === 'open' : true);
	const initialHeroAsset = () => (data.summary.ok ? (data.summary.data.settings.hero_asset_url ?? '') : '');
	let open = $state(initiallyOpen());
	let heroAssetUrl = $state(initialHeroAsset());
	let heroSourceMode = $state<'url' | 'storage'>('url');
	let storageQuery = $state('');
	let heroPreviewVideoEl = $state<HTMLVideoElement | undefined>(undefined);

	const previewHeroUrl = $derived(resolvePublicAssetUrl(heroAssetUrl.trim()));

	const selectableAssets = $derived.by(() => {
		const q = storageQuery.trim().toLowerCase();
		const media = data.publicAssets.filter(
			(item) =>
				item.content_type.startsWith('video/') ||
				item.content_type.startsWith('image/') ||
				/\.(m3u8|mp4|webm|mov|m4v|webp|png|jpe?g|gif|avif)$/i.test(item.path),
		);
		const sorted = [...media].sort((a, b) => {
			const aVid = a.content_type.startsWith('video/') || /\.(m3u8|mp4|webm|mov|m4v)$/i.test(a.path) ? 0 : 1;
			const bVid = b.content_type.startsWith('video/') || /\.(m3u8|mp4|webm|mov|m4v)$/i.test(b.path) ? 0 : 1;
			return aVid - bVid;
		});
		if (!q) return sorted;
		return sorted.filter((item) => item.path.toLowerCase().includes(q) || item.name.toLowerCase().includes(q));
	});

	function formatAssetBytes(bytes: number): string {
		if (bytes < 1024) return `${bytes} B`;
		if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
		return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
	}

	function isSelectedAsset(publicUrl: string, path: string): boolean {
		const current = heroAssetUrl.trim();
		if (!current) return false;
		return current === publicUrl || current === `/public/assets/${path}` || resolvePublicAssetUrl(current) === `/public/assets/${path}`;
	}

	$effect(() => {
		const url = previewHeroUrl;
		const el = heroPreviewVideoEl;
		if (!el || !isVideoSource(url)) return;
		return attachStreamVideo(el, { src: url, autoplay: false });
	});
	let confirmingMode = $state(false);
	let modeBusy = $state(false);
	let modeForm: HTMLFormElement | undefined = $state();

	const dayLabel = (date: string) => new Intl.DateTimeFormat(tag, { day: 'numeric', month: 'short', timeZone: 'UTC' }).format(new Date(`${date}T00:00:00Z`));
	const rangeLabel = (days: number) => (days === 365 ? m.admin_waitlist_range_year() : m.admin_waitlist_range_days({ days: String(days) }));

	function roundUp(value: number): number {
		if (value <= 5) return 5;
		const step = 10 ** Math.floor(Math.log10(value));
		return Math.ceil(value / step) * step;
	}

	const typeLabels: Record<string, () => string> = {
		umkm: m.waitlist_type_umkm,
		small_business: m.waitlist_type_small_business,
		company: m.waitlist_type_company,
		freelancer: m.waitlist_type_freelancer,
		other: m.waitlist_type_other,
	};

	function compare(days: number, now: number, before: number): string {
		const moved = change(now, before);
		const args = { days: String(days), previous: number(before), percent: String(moved.percent) };
		if (moved.direction === 'up') return m.admin_waitlist_compare_up(args);
		if (moved.direction === 'down') return m.admin_waitlist_compare_down(args);
		if (moved.direction === 'new') return m.admin_waitlist_compare_new(args);
		return m.admin_waitlist_compare_same(args);
	}

	function movedLabel(moved: Change): string {
		if (moved.direction === 'up') return m.admin_waitlist_kpi_up({ percent: String(moved.percent) });
		if (moved.direction === 'down') return m.admin_waitlist_kpi_down({ percent: String(moved.percent) });
		if (moved.direction === 'new') return m.admin_waitlist_kpi_new();
		return m.admin_waitlist_kpi_same();
	}

	const visitsCovered = $derived(data.days <= VISITS_KEPT_DAYS);

	const before = (part: number, whole: number, days: string) => (whole > 0 ? m.admin_waitlist_kpi_before({ value: percent(ratio(part, whole)), days }) : m.admin_waitlist_kpi_new());

	const visitRows = (rows: SourceRow[], label: (key: string) => string = (key) => key) =>
		rows.map((row) => ({
			key: row.key,
			label: label(row.key),
			signups: row.signups,
			detail: visitsCovered ? m.admin_waitlist_row_detail({ visits: number(row.visits), percent: percent(ratio(row.signups, row.visits)) }) : undefined,
		}));
</script>

{#snippet kpi(label: string, value: string, lines: string[])}
	<div class="flex min-w-0 flex-col gap-1.5">
		<span class="text-caption text-text-2">{label}</span>
		<span class="font-mono text-display text-text tabular-nums">{value}</span>
		{#each lines as line, index (index)}<span class="text-caption text-text-3">{line}</span>{/each}
	</div>
{/snippet}

<PageHeader title={m.admin_page_waitlist()} intro={m.admin_waitlist_intro()} />

<nav class="mb-4 flex flex-wrap gap-2" aria-label={m.admin_waitlist_range()}>
	{#each RANGES as range (range)}
		<a
			href={`?days=${range}`}
			aria-current={data.days === range ? 'page' : undefined}
			class={['rounded-full px-3 py-1.5 text-caption outline -outline-offset-1 outline-border hover:text-text pointer-coarse:min-h-11 pointer-coarse:py-3', data.days === range ? 'bg-surface-2 text-text' : 'text-text-2']}
		>
			{rangeLabel(range)}
		</a>
	{/each}
</nav>

{#if data.summary.ok}
	{@const s = insightsOf(data.summary.data)}
	{@const folded = data.days > 90}
	{@const series = folded ? weekly(s.days) : s.days}
	{@const max = roundUp(Math.max(0, ...series.map((day) => day.submits)))}
	{@const every = folded ? 4 : 7}
	{@const bars: ChartBar[] = series.map((day, index) => ({
		key: day.date,
		value: day.submits,
		tick: index % every === 0 || (index === series.length - 1 && index % every >= every / 2 + 1) ? dayLabel(day.date) : undefined,
		tooltip: [dayLabel(day.date), m.admin_waitlist_chart_tip({ submits: number(day.submits), visitors: number(day.visitors) })],
	}))}
	{@const days = String(data.days)}
	{@const moved = change(s.submits, s.previous.submits)}
	{@const todo = [
		...(s.pending > 0
			? [{ key: 'pending', icon: MailWarning, title: m.admin_waitlist_todo_pending_title({ count: number(s.pending) }), body: m.admin_waitlist_todo_pending_body({ percent: percent(ratio(s.pending, s.total)) }), href: '/admin/waitlist/people?status=pending', action: m.admin_waitlist_todo_pending_action() }]
			: []),
		...(s.settings.status === 'closed'
			? [{ key: 'closed', icon: DoorClosed, title: m.admin_waitlist_todo_closed_title(), body: m.admin_waitlist_todo_closed_body(), href: '#form-settings', action: m.admin_waitlist_todo_closed_action() }]
			: []),
		...(s.detailed && s.visitors === 0 ? [{ key: 'quiet', icon: Link2, title: m.admin_waitlist_todo_quiet_title(), body: m.admin_waitlist_todo_quiet_body(), href: undefined, action: undefined }] : []),
	]}
	<div class="flex flex-col gap-6">
		<section class="flex flex-col gap-5 rounded-md bg-bg p-5 outline -outline-offset-1 outline-border" aria-labelledby="wl-overview">
			<header class="flex flex-col gap-1">
				<h2 id="wl-overview" class="text-heading text-text">
					{data.days === 365 ? m.admin_waitlist_headline_year({ count: number(s.submits) }) : m.admin_waitlist_headline({ count: number(s.submits), days })}
				</h2>
				{#if s.detailed}<p class="text-ui text-text-2">{compare(data.days, s.submits, s.previous.submits)}</p>{/if}
			</header>
			{#if s.detailed}
				<div class="grid gap-6 border-t border-border pt-5 sm:grid-cols-2 xl:grid-cols-4">
					<div class="flex min-w-0 flex-col gap-1.5">
						<span class="text-caption text-text-2">{m.admin_waitlist_kpi_signups()}</span>
						<span class="font-mono text-display text-text tabular-nums">{number(s.submits)}</span>
						<span class={['inline-flex items-center gap-1 text-caption', moved.direction === 'up' ? 'text-accent' : moved.direction === 'down' ? 'text-danger' : 'text-text-3']}>
							{#if moved.direction === 'up'}<ArrowUpRight size={14} aria-hidden="true" />{:else if moved.direction === 'down'}<ArrowDownRight size={14} aria-hidden="true" />{:else}<Minus size={14} aria-hidden="true" />{/if}
							{movedLabel(moved)}
						</span>
						<span class="text-caption text-text-3">{m.admin_waitlist_kpi_vs_before({ days })}</span>
						<span class="text-caption text-text-3">{m.admin_waitlist_kpi_per_day({ count: perDay(s.submits / data.days) })}</span>
					</div>
					{#if visitsCovered}
						{@render kpi(m.admin_waitlist_kpi_conversion(), percent(ratio(s.submits, s.visitors)), [
							before(s.previous.submits, s.previous.visitors, days),
							m.admin_waitlist_kpi_conversion_note({ submits: number(s.submits), visitors: number(s.visitors) }),
						])}
					{:else}
						{@render kpi(m.admin_waitlist_kpi_conversion(), '—', [m.admin_waitlist_visits_kept({ days: String(VISITS_KEPT_DAYS) })])}
					{/if}
					{@render kpi(m.admin_waitlist_kpi_verified(), percent(ratio(s.verified, s.submits)), [
						before(s.previous.verified, s.previous.submits, days),
						m.admin_waitlist_kpi_verified_note({ verified: number(s.verified), submits: number(s.submits) }),
					])}
					{@render kpi(m.admin_waitlist_kpi_campaign(), percent(ratio(s.campaign, s.submits)), [
						before(s.previous.campaign, s.previous.submits, days),
						m.admin_waitlist_kpi_campaign_note({ campaign: number(s.campaign), submits: number(s.submits) }),
					])}
				</div>
			{:else}
				<Notice kind="info" text={m.admin_waitlist_needs_update()} />
			{/if}
		</section>

		{#if todo.length > 0}
			<section class="flex flex-col gap-3" aria-labelledby="wl-todo">
				<h2 id="wl-todo" class="text-ui font-medium text-text">{m.admin_waitlist_todo()}</h2>
				<div class="grid gap-3 md:grid-cols-2">
					{#each todo as item (item.key)}
						{@const Glyph = item.icon}
						<article class="flex flex-col gap-3 rounded-md bg-bg p-4 outline -outline-offset-1 outline-border">
							<span class="flex size-9 items-center justify-center rounded-md bg-accent-bg text-accent" aria-hidden="true"><Glyph size={18} /></span>
							<h3 class="text-ui font-medium text-text">{item.title}</h3>
							<p class="text-caption text-text-2">{item.body}</p>
							{#if item.href}<a href={item.href} class="w-fit text-caption text-accent underline-offset-2 hover:underline pointer-coarse:min-h-11 pointer-coarse:py-3">{item.action}</a>{/if}
						</article>
					{/each}
				</div>
			</section>
		{/if}

		<UsageChart title={folded ? m.admin_waitlist_chart_week() : m.admin_waitlist_chart()} {bars} {max} axis={[number(max), number(max / 2), '0']} />
		{#if !visitsCovered}<p class="-mt-4 text-caption text-text-3">{m.admin_waitlist_visits_kept({ days: String(VISITS_KEPT_DAYS) })}</p>{/if}

		{#if s.detailed}
			<FunnelSteps
				title={m.admin_waitlist_funnel()}
				description={m.admin_waitlist_funnel_desc()}
				steps={[
					...(visitsCovered ? [{ key: 'visited', label: m.admin_waitlist_step_visited(), count: s.funnel.visitors }] : []),
					{ key: 'submitted', label: m.admin_waitlist_step_submitted(), count: s.funnel.submitted },
					{ key: 'verified', label: m.admin_waitlist_step_verified(), count: s.funnel.verified },
					{ key: 'joined', label: m.admin_waitlist_step_joined(), count: s.funnel.joined },
				]}
				{number}
				ofPrevious={(share) => m.admin_waitlist_step_of_previous({ percent: percent(share) })}
			>
				{#snippet aside()}
					<span>{m.admin_waitlist_side_manifesto({ count: number(s.funnel.manifesto_clicks) })}</span>
					<span>{m.admin_waitlist_side_demo({ count: number(s.playground_clicks) })}</span>
				{/snippet}
			</FunnelSteps>

			<section class="flex flex-col gap-3" aria-labelledby="wl-sources">
				<header class="flex flex-col gap-0.5">
					<h2 id="wl-sources" class="text-ui font-medium text-text">{m.admin_waitlist_sources()}</h2>
					<p class="text-caption text-text-3">{m.admin_waitlist_sources_desc()}</p>
				</header>
				<div class="grid items-start gap-3 lg:grid-cols-2">
					<SourceList title={m.admin_waitlist_landing()} description={m.admin_waitlist_landing_desc()} rows={visitRows(s.landing_pages)} total={s.submits} empty={m.admin_waitlist_empty_period()} {number} {percent} />
					<SourceList title={m.admin_waitlist_referrers()} description={m.admin_waitlist_referrers_desc()} rows={visitRows(s.referrers, (key) => (key === 'direct' ? m.admin_waitlist_direct() : key))} total={s.submits} empty={m.admin_waitlist_empty_period()} {number} {percent} />
					<SourceList title={m.admin_waitlist_utm_sources()} description={m.admin_waitlist_utm_sources_desc()} rows={visitRows(s.utm_sources)} total={s.submits} empty={m.admin_waitlist_empty_utm()} {number} {percent} />
					<SourceList title={m.admin_waitlist_utm_mediums()} description={m.admin_waitlist_utm_mediums_desc()} rows={visitRows(s.utm_mediums)} total={s.submits} empty={m.admin_waitlist_empty_utm()} {number} {percent} />
					<SourceList title={m.admin_waitlist_utm_campaigns()} description={m.admin_waitlist_utm_campaigns_desc()} rows={visitRows(s.utm_campaigns)} total={s.submits} empty={m.admin_waitlist_empty_utm()} {number} {percent} />
					<SourceList
						title={m.admin_waitlist_types()}
						description={m.admin_waitlist_types_desc()}
						rows={s.period_business_types.map((each) => ({ key: each.key, label: typeLabels[each.key]?.() ?? each.key, signups: each.count }))}
						total={s.submits}
						empty={m.admin_waitlist_empty_period()}
						{number}
						{percent}
					/>
				</div>
			</section>
		{/if}

		<section class="flex flex-col gap-3" aria-labelledby="wl-list">
			<header class="flex flex-col gap-0.5">
				<h2 id="wl-list" class="text-ui font-medium text-text">{m.admin_waitlist_whole_list()}</h2>
				<p class="text-caption text-text-3">{m.admin_waitlist_whole_list_desc()}</p>
			</header>
			<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
				<StatTile label={m.admin_waitlist_total()} value={number(s.total)} note={m.admin_waitlist_total_note({ beta: number(countOf(s.by_source, 'beta')), form: number(countOf(s.by_source, 'form')) })} />
				<StatTile label={m.admin_waitlist_pending()} value={number(countOf(s.by_status, 'pending'))} />
				<StatTile label={m.admin_waitlist_waiting()} value={number(countOf(s.by_status, 'waiting'))} />
				<StatTile label={m.admin_waitlist_emailed()} value={number(countOf(s.by_status, 'emailed'))} />
				<StatTile label={m.admin_waitlist_joined()} value={number(countOf(s.by_status, 'joined'))} />
				<StatTile label={m.admin_waitlist_unsubscribed()} value={number(countOf(s.by_status, 'unsubscribed'))} />
			</div>
		</section>

		{#if data.referrals}
			{@const refSummary = data.referrals.summary}
			<section class="flex flex-col gap-4 rounded-md bg-bg p-5 outline -outline-offset-1 outline-border" aria-labelledby="wl-referrals">
				<header class="flex flex-wrap items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<Trophy size={16} class="text-accent" aria-hidden="true" />
						<h2 id="wl-referrals" class="text-ui font-medium text-text">{m.admin_waitlist_referrals_card_title()}</h2>
					</div>
					<a href="/admin/waitlist/referrals" class="text-caption font-medium text-accent underline-offset-2 hover:underline">
						{m.admin_waitlist_referrals_card_action()}
					</a>
				</header>
				<p class="-mt-2 text-caption text-text-3">{m.admin_waitlist_referrals_card_desc()}</p>
				<div class="grid gap-3 sm:grid-cols-3">
					<StatTile label={m.admin_waitlist_referrals_kpi_verified()} value={number(refSummary.verified_referred_signups)} />
					<StatTile label={m.admin_waitlist_referrals_kpi_referrers()} value={number(refSummary.total_referrers)} />
					<StatTile label={m.admin_waitlist_referrals_kpi_pool()} value={formatLaunchTokens(refSummary.total_prize_pool_tokens, language)} />
				</div>
				{#if data.referrals.entries.length > 0}
					<div class="divide-y divide-border border-t border-border pt-2">
						{#each data.referrals.entries.slice(0, 3) as winner (winner.id)}
							<div class="flex flex-wrap items-center justify-between gap-2 py-2.5 text-caption">
								<span class="flex min-w-0 items-center gap-2">
									<span class="font-mono font-semibold text-accent">#{winner.rank ?? '—'}</span>
									<span class="truncate font-medium text-text">{winner.display_name}</span>
									<span class="truncate font-mono text-label text-text-3">{winner.email}</span>
								</span>
								<span class="flex items-center gap-3 font-mono tabular-nums">
									<span class="text-text-2">{number(winner.verified_referrals)}</span>
									<span class="font-semibold text-accent">{formatLaunchTokens(winner.reward_tokens, language)}</span>
								</span>
							</div>
						{/each}
					</div>
				{/if}
			</section>
		{/if}

		{#if data.beta.ok}
			{@const beta = data.beta.data}
			{@const waitlistActive = beta.beta === 'closed'}
			<div id="waitlist-mode" class="scroll-mt-6">
				{#snippet modeFooter()}
					<Button
						label={waitlistActive ? m.admin_waitlist_mode_disable() : m.admin_waitlist_mode_enable()}
						variant={waitlistActive ? 'inverse' : 'danger'}
						loading={modeBusy}
						onclick={() => (confirmingMode = true)}
					/>
				{/snippet}
				<FormSection title={m.admin_waitlist_mode_section()} description={m.admin_waitlist_mode_desc()} footer={canManage ? modeFooter : undefined} danger={!waitlistActive}>
					{#snippet aside()}
						<Status kind={waitlistActive ? 'live' : 'attention'} label={waitlistActive ? m.admin_waitlist_mode_active() : m.admin_waitlist_mode_inactive()} />
					{/snippet}
					<div class="flex flex-col gap-4">
						<div class="grid gap-3 sm:grid-cols-2">
							<StatTile label={m.admin_beta_users()} value={number(beta.beta_users)} note={m.admin_beta_users_note({ count: number(beta.already_on_list) })} />
							<StatTile label={m.admin_beta_staff()} value={number(beta.staff)} note={m.admin_beta_staff_note({ domains: beta.staff_domains.map((domain) => `@${domain}`).join(', ') })} />
						</div>
						<p class="font-mono text-label text-text-3">{m.admin_beta_changed({ when: dateTime(beta.changed_at, language) })}</p>
					</div>
					{#if form?.action === 'mode' && form.ok}
						{@const modeResult = form.data as { beta: string; moved_to_waitlist: number }}
						<Notice kind="success" text={modeResult.beta === 'closed' ? m.admin_waitlist_mode_enabled_done({ count: number(modeResult.moved_to_waitlist) }) : m.admin_waitlist_mode_disabled_done()} />
					{:else if form?.action === 'mode' && !form.ok}
						<Notice kind="error" text={m.admin_waitlist_action_failed()} detail={form.problem?.message || undefined} />
					{/if}
				</FormSection>

				<form
					bind:this={modeForm}
					method="POST"
					action="?/mode"
					hidden
					use:enhance={() => {
						modeBusy = true;
						return async ({ update }) => {
							await update({ reset: false });
							modeBusy = false;
						};
					}}
				>
					<input type="hidden" name="beta" value={waitlistActive ? 'open' : 'closed'} />
				</form>

				<ConfirmDialog
					bind:open={confirmingMode}
					title={waitlistActive ? m.admin_waitlist_mode_disable_title() : m.admin_waitlist_mode_enable_title()}
					body={waitlistActive ? m.admin_waitlist_mode_disable_body() : m.admin_waitlist_mode_enable_body({ count: number(beta.beta_users) })}
					confirmLabel={waitlistActive ? m.admin_waitlist_mode_disable() : m.admin_waitlist_mode_enable()}
					cancelLabel={m.admin_cancel()}
					busy={modeBusy}
					onconfirm={() => {
						confirmingMode = false;
						modeForm?.requestSubmit();
					}}
				/>
			</div>
		{/if}

		{#snippet footer()}<Button label={m.admin_save()} variant="inverse" type="submit" />{/snippet}
		<form id="form-settings" class="scroll-mt-6" method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
			<FormSection title={m.admin_waitlist_settings()} description={m.admin_waitlist_settings_desc()} footer={canManage ? footer : undefined}>
				{#snippet aside()}
					<Status kind={s.settings.status === 'open' ? 'live' : 'attention'} label={s.settings.status === 'open' ? m.admin_waitlist_open() : m.admin_waitlist_closed()} />
				{/snippet}
				<div class="flex flex-col gap-4">
					<Toggle label={m.admin_waitlist_open_switch()} bind:checked={open} disabled={!canManage} />
					<input type="hidden" name="open" value={open ? 'on' : ''} />
					<TextArea label={m.admin_waitlist_closed_message()} name="closed_message" value={s.settings.closed_message} helper={m.admin_waitlist_closed_message_helper()} maxlength={500} disabled={!canManage} />
					<TextField label={m.admin_waitlist_launch_date()} name="launch_date" value={s.settings.launch_date} placeholder="2027-02-07" helper={m.admin_waitlist_launch_date_helper()} mono disabled={!canManage} autocomplete="off" />
					<div class="flex flex-col gap-3">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<span class="text-caption font-medium text-text">{m.admin_waitlist_hero_asset()}</span>
							<div class="inline-flex rounded-md bg-surface-2 p-0.5 outline -outline-offset-1 outline-border" role="tablist">
								<button
									type="button"
									role="tab"
									aria-selected={heroSourceMode === 'url'}
									class={[
										'rounded px-2.5 py-1 text-caption font-medium transition-colors',
										heroSourceMode === 'url' ? 'bg-bg text-text' : 'text-text-2 hover:text-text',
									]}
									onclick={() => (heroSourceMode = 'url')}
								>
									{m.admin_waitlist_hero_source_url()}
								</button>
								<button
									type="button"
									role="tab"
									aria-selected={heroSourceMode === 'storage'}
									class={[
										'rounded px-2.5 py-1 text-caption font-medium transition-colors',
										heroSourceMode === 'storage' ? 'bg-bg text-text' : 'text-text-2 hover:text-text',
									]}
									onclick={() => (heroSourceMode = 'storage')}
								>
									{m.admin_waitlist_hero_source_storage()} ({data.publicAssets.length})
								</button>
							</div>
						</div>

						{#if heroSourceMode === 'url'}
							<TextField
								label={m.admin_waitlist_hero_asset()}
								name="hero_asset_url"
								bind:value={heroAssetUrl}
								placeholder="https://assets.nomi.build/waitlist/hero.mp4"
								helper={m.admin_waitlist_hero_asset_helper()}
								mono
								disabled={!canManage}
								autocomplete="off"
							/>
						{:else}
							<input type="hidden" name="hero_asset_url" value={heroAssetUrl} />
							<div class="flex flex-col gap-2.5 rounded-md bg-surface-2 p-3 outline -outline-offset-1 outline-border">
								<div class="flex items-center gap-2 rounded-md bg-bg px-2.5 py-1.5 outline -outline-offset-1 outline-border">
									<Search size={14} class="shrink-0 text-text-3" aria-hidden="true" />
									<input
										type="search"
										bind:value={storageQuery}
										placeholder={m.admin_waitlist_hero_storage_search()}
										aria-label={m.admin_waitlist_hero_storage_search()}
										class="w-full bg-transparent text-caption text-text outline-none placeholder:text-text-3"
									/>
								</div>
								{#if selectableAssets.length === 0}
									<p class="py-4 text-center text-caption text-text-3">{m.admin_waitlist_hero_storage_empty()}</p>
								{:else}
									<div class="flex max-h-56 flex-col gap-1.5 overflow-y-auto pr-0.5">
										{#each selectableAssets as asset (asset.path)}
											{@const selected = isSelectedAsset(asset.public_url, asset.path)}
											{@const isVid = asset.content_type.startsWith('video/') || /\.(m3u8|mp4|webm|mov|m4v)$/i.test(asset.path)}
											<button
												type="button"
												disabled={!canManage}
												class={[
													'flex w-full items-center justify-between gap-3 rounded-md px-3 py-2 text-left transition-colors outline -outline-offset-1',
													selected
														? 'bg-accent/10 text-text outline-accent'
														: 'bg-bg text-text outline-border hover:bg-surface',
												]}
												onclick={() => (heroAssetUrl = asset.public_url)}
											>
												<div class="flex min-w-0 items-center gap-2.5">
													<span class="flex size-7 shrink-0 items-center justify-center rounded bg-surface-2 text-text-2">
														{#if isVid}
															<Film size={14} aria-hidden="true" />
														{:else}
															<ImageIcon size={14} aria-hidden="true" />
														{/if}
													</span>
													<div class="min-w-0">
														<p class="truncate font-mono text-caption font-medium text-text">{asset.path}</p>
														<p class="text-label text-text-3">{formatAssetBytes(asset.size_bytes)}</p>
													</div>
												</div>
												<span class={['shrink-0 text-label font-medium', selected ? 'inline-flex items-center gap-1 text-accent' : 'text-text-2']}>
													{#if selected}
														<Check size={13} aria-hidden="true" />
														{m.admin_waitlist_hero_storage_selected()}
													{:else}
														{m.admin_waitlist_hero_storage_select()}
													{/if}
												</span>
											</button>
										{/each}
									</div>
								{/if}
								{#if heroAssetUrl.trim()}
									<div class="flex items-center justify-between gap-2 border-t border-border pt-2">
										<span class="truncate font-mono text-label text-text-2">{heroAssetUrl.trim()}</span>
										{#if canManage}
											<button
												type="button"
												class="shrink-0 text-label text-text-3 underline-offset-2 hover:text-text hover:underline"
												onclick={() => (heroAssetUrl = '')}
											>
												{m.admin_waitlist_hero_storage_clear()}
											</button>
										{/if}
									</div>
								{/if}
							</div>
						{/if}

						<a href="/admin/storage/public" class="w-fit text-caption text-accent underline-offset-2 hover:underline">
							{m.admin_waitlist_hero_asset_manage()}
						</a>
						{#if previewHeroUrl}
							<div class="overflow-hidden rounded-md bg-surface-2 p-2 outline -outline-offset-1 outline-border">
								{#if isVideoSource(previewHeroUrl)}
									<video bind:this={heroPreviewVideoEl} controls controlslist="nodownload" playsinline muted preload="metadata" class="max-h-56 w-full rounded">
										<track kind="captions" />
									</video>
								{:else}
									<img src={previewHeroUrl} alt="" class="max-h-56 w-full rounded object-contain" />
								{/if}
							</div>
						{/if}
					</div>
					<p class="font-mono text-label text-text-3">{dateTime(s.settings.updated_at, language)}</p>
				</div>
				{#if form?.action === 'save' && form.ok}
					<Notice kind="success" text={m.admin_waitlist_saved()} />
				{:else if form?.action === 'save' && !form.ok}
					<Notice kind="error" text={m.admin_waitlist_save_failed()} detail={form.problem?.message || undefined} />
				{/if}
			</FormSection>
		</form>
	</div>
{:else}
	<LoadFailed title={m.admin_waitlist_failed()} problem={data.summary.problem} />
{/if}
