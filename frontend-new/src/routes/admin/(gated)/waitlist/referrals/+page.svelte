<script lang="ts">
	import { enhance } from '$app/forms';
	import { goto } from '$app/navigation';
	import { Download, ShieldAlert, Trophy } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import type { AdminReferralEntry } from '$lib/admin/waitlist';
	import { formatLaunchTokens } from '$lib/waitlist/referrals';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import StatTile from '$lib/ds/admin/StatTile.svelte';
	import FilterBar from '$lib/ds/admin/FilterBar.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data, form } = $props();

	const language = getLocale();
	const tag = language === 'en' ? 'en-GB' : 'id-ID';
	const number = (value: number) => value.toLocaleString(tag);
	const sharePct = (value: number) => `${value.toLocaleString(tag, { maximumFractionDigits: 1 })}%`;
	const canWrite = $derived(can(data.access, 'waitlist', 'write'));
	const canManage = $derived(can(data.access, 'waitlist', 'manage'));

	const statusOptions = [
		{ value: '', label: m.admin_waitlist_referrals_filter_all() },
		{ value: 'eligible', label: m.admin_waitlist_referrals_filter_eligible() },
		{ value: 'disqualified', label: m.admin_waitlist_referrals_filter_disqualified() },
	];

	const columns: TableColumn<AdminReferralEntry>[] = [
		{ key: 'rank', label: m.admin_waitlist_referrals_col_rank() },
		{ key: 'builder', label: m.admin_waitlist_referrals_col_builder() },
		{ key: 'code', label: m.admin_waitlist_referrals_col_code(), phone: false },
		{ key: 'invites', label: m.admin_waitlist_referrals_col_invites(), align: 'end' },
		{ key: 'reward', label: m.admin_waitlist_referrals_col_reward(), align: 'end', phone: false },
		{ key: 'status', label: m.admin_waitlist_referrals_col_status(), phone: false },
		{ key: 'actions', label: m.admin_waitlist_referrals_col_actions(), align: 'end' },
	];

	const exportHref = $derived(`/admin/waitlist/referrals/export.csv${data.query ? `?${data.query}` : ''}`);
	const keep = $derived<Record<string, string>>(data.filter.status ? { status: data.filter.status } : {});

	let pendingTarget = $state<AdminReferralEntry | null>(null);
	let disqualifyOpen = $state(false);
	let reinstateOpen = $state(false);
	let reasonDraft = $state('');
	let busy = $state(false);
	let actionForm: HTMLFormElement | undefined = $state();
	let formId = $state('');
	let formDisqualified = $state<'true' | 'false'>('true');
	let formReason = $state('');

	function filterStatus(value: string) {
		const params = new URLSearchParams(data.query);
		if (value) params.set('status', value);
		else params.delete('status');
		goto(`?${params.toString()}`, { keepFocus: true });
	}

	function openDisqualify(entry: AdminReferralEntry) {
		pendingTarget = entry;
		reasonDraft = entry.disqualified_reason || '';
		disqualifyOpen = true;
	}

	function openReinstate(entry: AdminReferralEntry) {
		pendingTarget = entry;
		reinstateOpen = true;
	}

	function submitEligibility(disqualified: boolean, reason: string) {
		if (!pendingTarget) return;
		formId = pendingTarget.id;
		formDisqualified = disqualified ? 'true' : 'false';
		formReason = disqualified ? reason.trim() : '';
		disqualifyOpen = false;
		reinstateOpen = false;
		queueMicrotask(() => actionForm?.requestSubmit());
	}
</script>

<PageHeader title={m.admin_page_waitlist_referrals()} intro={m.admin_waitlist_referrals_intro()} />

{#if data.report.ok}
	{@const report = data.report.data}
	<div class="flex flex-col gap-6">
		<div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
			<StatTile
				label={m.admin_waitlist_referrals_kpi_referred()}
				value={number(report.summary.total_referred_signups)}
				note={m.admin_waitlist_referrals_kpi_referred_note({ share: sharePct(report.summary.referral_share_pct) })}
			/>
			<StatTile
				label={m.admin_waitlist_referrals_kpi_verified()}
				value={number(report.summary.verified_referred_signups)}
				note={m.admin_waitlist_referrals_kpi_verified_note({ pending: number(report.summary.pending_referred_signups) })}
			/>
			<StatTile label={m.admin_waitlist_referrals_kpi_referrers()} value={number(report.summary.total_referrers)} />
			<StatTile
				label={m.admin_waitlist_referrals_kpi_pool()}
				value={formatLaunchTokens(report.summary.total_prize_pool_tokens, language)}
				note={m.admin_waitlist_referrals_kpi_pool_note()}
			/>
		</div>

		{#if form?.action === 'eligibility'}
			<Notice
				kind={form.ok ? 'success' : 'error'}
				text={form.ok ? m.admin_waitlist_referrals_updated() : m.admin_waitlist_action_failed()}
				detail={form.ok ? undefined : form.problem?.message}
			/>
		{/if}

		<FilterBar
			label={m.admin_waitlist_search()}
			placeholder={m.admin_waitlist_referrals_search_placeholder()}
			name="q"
			query={data.filter.q}
			submitLabel={m.admin_waitlist_search_submit()}
			{keep}
		>
			{#snippet filters()}
				<Select label={m.admin_waitlist_referrals_col_status()} value={data.filter.status} options={statusOptions} onchange={filterStatus} />
			{/snippet}
			{#snippet actions()}
				{#if canWrite}
					<Button label={m.admin_waitlist_referrals_export()} variant="secondary" iconStart={Download} href={exportHref} />
				{/if}
			{/snippet}
		</FilterBar>

		{#if report.entries.length === 0}
			<p class="rounded-md p-6 text-center text-ui text-text-2 outline -outline-offset-1 outline-border">
				{m.admin_waitlist_referrals_empty()}
			</p>
		{:else}
			<AdminTable
				label={m.admin_page_waitlist_referrals()}
				{columns}
				rows={report.entries}
				rowKey={(row) => row.id}
				muted={(row) => row.disqualified}
			>
				{#snippet cell(row, column)}
					{#if column.key === 'rank'}
						{#if row.rank}
							<span class={['inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 font-mono text-caption font-semibold tabular-nums', row.rank === 1 ? 'bg-accent text-accent-ink' : row.rank <= 3 ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
								{#if row.rank === 1}<Trophy size={12} aria-hidden="true" />{/if}
								#{row.rank}
							</span>
						{:else}
							<span class="font-mono text-caption text-text-3">—</span>
						{/if}
					{:else if column.key === 'builder'}
						<span class="flex min-w-0 flex-col gap-0.5">
							<span class="truncate font-medium text-text">{row.display_name}</span>
							<span class="truncate font-mono text-label text-text-3">{row.email}</span>
							{#if row.same_ip_flagged_count > 0}
								<span class="inline-flex w-fit items-center gap-1 rounded bg-warning-bg px-1.5 py-0.5 text-label text-warning">
									<ShieldAlert size={12} aria-hidden="true" />
									{m.admin_waitlist_referrals_ip_flag({ count: number(row.same_ip_flagged_count) })}
								</span>
							{/if}
							{#if row.disqualified && row.disqualified_reason}
								<span class="truncate text-label text-text-3">{row.disqualified_reason}</span>
							{/if}
						</span>
					{:else if column.key === 'code'}
						<span class="font-mono text-caption text-text-2">{row.referral_code}</span>
					{:else if column.key === 'invites'}
						<span class="flex flex-col items-end font-mono tabular-nums">
							<span class="font-medium text-text">{number(row.verified_referrals)}</span>
							{#if row.pending_referrals > 0}
								<span class="text-label text-text-3">+{number(row.pending_referrals)}</span>
							{/if}
						</span>
					{:else if column.key === 'reward'}
						<span class={['font-mono text-caption tabular-nums', row.reward_tokens > 0 ? 'font-semibold text-accent' : 'text-text-3']}>
							{formatLaunchTokens(row.reward_tokens, language)}
						</span>
					{:else if column.key === 'status'}
						<Status
							kind={row.disqualified ? 'failed' : 'live'}
							label={row.disqualified ? m.admin_waitlist_referrals_status_disqualified() : m.admin_waitlist_referrals_status_eligible()}
							small
						/>
					{:else if column.key === 'actions'}
						{#if canManage}
							{#if row.disqualified}
								<Button label={m.admin_waitlist_referrals_reinstate()} variant="secondary" onclick={() => openReinstate(row)} />
							{:else}
								<Button label={m.admin_waitlist_referrals_disqualify()} variant="ghost" onclick={() => openDisqualify(row)} />
							{/if}
						{/if}
					{/if}
				{/snippet}
			</AdminTable>
		{/if}
	</div>
{:else}
	<LoadFailed title={m.admin_waitlist_referrals_failed()} problem={data.report.problem} />
{/if}

<form
	bind:this={actionForm}
	method="POST"
	action="?/eligibility"
	hidden
	use:enhance={() => {
		busy = true;
		return async ({ update }) => {
			await update({ reset: false });
			busy = false;
		};
	}}
>
	<input type="hidden" name="id" value={formId} />
	<input type="hidden" name="disqualified" value={formDisqualified} />
	<input type="hidden" name="reason" value={formReason} />
</form>

<Dialog
	bind:open={disqualifyOpen}
	title={m.admin_waitlist_referrals_disqualify_title({ name: pendingTarget?.display_name ?? '' })}
	description={m.admin_waitlist_referrals_disqualify_body()}
>
	<div class="pt-2">
		<TextField
			label={m.admin_waitlist_referrals_reason_label()}
			name="disqualify_reason"
			bind:value={reasonDraft}
			placeholder={m.admin_waitlist_referrals_reason_placeholder()}
			autocomplete="off"
		/>
	</div>
	{#snippet actions()}
		<Button label={m.admin_cancel()} variant="ghost" onclick={() => (disqualifyOpen = false)} />
		<Button label={m.admin_waitlist_referrals_disqualify()} variant="danger" loading={busy} onclick={() => submitEligibility(true, reasonDraft)} />
	{/snippet}
</Dialog>

<ConfirmDialog
	bind:open={reinstateOpen}
	title={m.admin_waitlist_referrals_reinstate_title({ name: pendingTarget?.display_name ?? '' })}
	body={m.admin_waitlist_referrals_reinstate_body()}
	confirmLabel={m.admin_waitlist_referrals_reinstate()}
	cancelLabel={m.admin_cancel()}
	{busy}
	onconfirm={() => submitEligibility(false, '')}
/>
