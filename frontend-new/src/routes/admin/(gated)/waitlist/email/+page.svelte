<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { dateTime } from '$lib/admin/format';
	import { BUSINESS_TYPES, ENTRY_STATUSES, SOURCES, type Campaign } from '$lib/admin/waitlist';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import TextArea from '$lib/ds/admin/TextArea.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data, form } = $props();

	const language = getLocale();
	const number = (value: number) => value.toLocaleString(language === 'en' ? 'en-GB' : 'id-ID');
	const canWrite = $derived(can(data.access, 'waitlist', 'write'));
	const canManage = $derived(can(data.access, 'waitlist', 'manage'));

	const any = { value: '', label: m.admin_waitlist_any() };
	const senderOptions = [
		{ value: 'nomi', label: m.admin_waitlist_sender_nomi() },
		{ value: 'ceo', label: m.admin_waitlist_sender_ceo() },
	];
	let senderValue = $state<'nomi' | 'ceo'>('nomi');
	let subjectValue = $state('');
	let bodyValue = $state('');
	let actionLabelValue = $state('');
	let actionUrlValue = $state('');
	let opensNomi = $state(false);

	function openNomi(on: boolean) {
		if (!on || actionUrlValue) return;
		actionUrlValue = '/sign-in';
		actionLabelValue ||= m.admin_waitlist_opens_action();
	}

	function loadCeoPreset() {
		senderValue = 'ceo';
		subjectValue = m.admin_waitlist_ceo_preset_subject();
		bodyValue = m.admin_waitlist_ceo_preset_body();
		actionLabelValue = m.admin_waitlist_ceo_preset_action();
		actionUrlValue = '/manifesto';
	}
	const statusOptions = [
		any,
		...ENTRY_STATUSES.map((value) => ({
			value,
			label: {
				pending: m.admin_waitlist_status_pending,
				waiting: m.admin_waitlist_status_waiting,
				emailed: m.admin_waitlist_status_emailed,
				joined: m.admin_waitlist_status_joined,
				unsubscribed: m.admin_waitlist_status_unsubscribed,
			}[value](),
		})),
	];
	const sourceOptions = [any, ...SOURCES.map((value) => ({ value, label: { form: m.admin_waitlist_source_form, beta: m.admin_waitlist_source_beta }[value]() }))];
	const typeOptions = [
		any,
		...BUSINESS_TYPES.map((value) => ({ value, label: { umkm: m.waitlist_type_umkm, small_business: m.waitlist_type_small_business, company: m.waitlist_type_company, freelancer: m.waitlist_type_freelancer, other: m.waitlist_type_other }[value]() })),
	];

	const campaignLabel: Record<Campaign['status'], () => string> = { draft: m.admin_waitlist_campaign_draft, sending: m.admin_waitlist_campaign_sending, sent: m.admin_waitlist_campaign_sent };
	const campaignKind: Record<Campaign['status'], 'idle' | 'working' | 'live'> = { draft: 'idle', sending: 'working', sent: 'live' };

	const columns: TableColumn<Campaign>[] = [
		{ key: 'wave', label: m.admin_waitlist_col_wave() },
		{ key: 'subject', label: m.admin_waitlist_col_subject() },
		{ key: 'progress', label: m.admin_waitlist_col_progress(), phone: false },
		{ key: 'actions', label: m.admin_waitlist_col_actions(), align: 'end' },
	];

	let sending = $state<Campaign | null>(null);
	let confirming = $state(false);
	let sendForm: HTMLFormElement | undefined = $state();
	let sendId = $state('');

	const keep = () => ({ update }: { update: (options?: { reset?: boolean }) => Promise<void> }) => update({ reset: false });
</script>

<PageHeader title={m.admin_page_waitlist_email()} intro={m.admin_waitlist_email_intro()} />

<div class="flex flex-col gap-6">
	{#if canWrite}
		{#snippet footer()}
			<div class="flex flex-wrap items-center gap-2">
				<Button label={m.admin_waitlist_load_ceo_preset()} variant="ghost" type="button" onclick={loadCeoPreset} />
				<Button label={m.admin_waitlist_save_draft()} variant="inverse" type="submit" />
			</div>
		{/snippet}
		<form method="POST" action="?/draft" use:enhance={keep}>
			<FormSection title={m.admin_waitlist_compose()} description={m.admin_waitlist_compose_desc()} {footer}>
				<div class="flex flex-col gap-4">
					<Select label={m.admin_waitlist_sender()} name="sender" bind:value={senderValue} options={senderOptions} />
					<TextField label={m.admin_waitlist_subject()} name="subject" bind:value={subjectValue} placeholder="Nomi rilis 7 Feb 2027: kamu di urutan depan" autocomplete="off" />
					<TextArea label={m.admin_waitlist_body()} name="body" bind:value={bodyValue} rows={8} helper={m.admin_waitlist_body_helper()} placeholder="Sebentar lagi Nomi yang baru rilis. Kamu ada di daftar tunggu, jadi kamu yang pertama dapet akses." />
					<div class="grid gap-4 sm:grid-cols-2">
						<TextField label={m.admin_waitlist_action_label()} name="action_label" bind:value={actionLabelValue} placeholder="Baca manifesto" autocomplete="off" />
						<TextField label={m.admin_waitlist_action_url()} name="action_url" bind:value={actionUrlValue} placeholder="/manifesto" helper={m.admin_waitlist_action_url_helper()} mono autocomplete="off" />
					</div>
					<fieldset class="flex flex-col gap-3">
						<legend class="mb-2 text-caption text-text-2">{m.admin_waitlist_audience()}</legend>
						<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
							<Select label={m.admin_waitlist_status()} name="status" options={statusOptions} />
							<Select label={m.admin_waitlist_source()} name="source" options={sourceOptions} />
							<Select label={m.admin_waitlist_type()} name="business_type" options={typeOptions} />
							<TextField label={m.admin_waitlist_limit()} name="limit" placeholder="500" mono autocomplete="off" helper={m.admin_waitlist_limit_helper()} smallHelper />
						</div>
					</fieldset>
					<div class="flex items-start justify-between gap-4 rounded-md p-4 outline -outline-offset-1 outline-border">
						<div class="flex min-w-0 flex-col gap-1">
							<span class="text-ui text-text">{m.admin_waitlist_opens()}</span>
							<span class="text-caption text-text-2">{m.admin_waitlist_opens_helper()}</span>
						</div>
						<Toggle label={m.admin_waitlist_opens()} bind:checked={opensNomi} onchange={openNomi} />
						{#if opensNomi}<input type="hidden" name="opens_nomi" value="on" />{/if}
					</div>
				</div>
				{#if form?.action === 'draft' && form.ok}
					{@const drafted = form.data as { wave: number; reach: number }}
					<Notice kind="success" text={m.admin_waitlist_draft_saved({ wave: String(drafted.wave), count: number(drafted.reach) })} />
				{:else if form?.action === 'draft' && !form.ok}
					<Notice kind="error" text={form.problem?.message ?? m.admin_waitlist_action_failed()} />
				{/if}
			</FormSection>
		</form>
	{/if}

	<section class="flex flex-col gap-3" aria-labelledby="waves-title">
		<h2 id="waves-title" class="text-ui font-medium text-text">{m.admin_waitlist_history()}</h2>
		{#if form?.action === 'test'}
			<Notice kind={form.ok ? 'success' : 'error'} text={form.ok ? m.admin_waitlist_test_sent() : m.admin_waitlist_action_failed()} detail={form.ok ? undefined : form.problem?.message} />
		{:else if form?.action === 'send'}
			<Notice
				kind={form.ok ? 'success' : 'error'}
				text={form.ok
					? m.admin_waitlist_queued({ count: number((form.data as { queued: number }).queued) })
					: form.problem?.code === 'already_sent'
						? m.admin_waitlist_already_sent()
						: form.problem?.code === 'too_many_today'
							? m.admin_waitlist_too_many({ room: number(form.problem.room ?? 0) })
							: m.admin_waitlist_action_failed()}
			/>
		{/if}
		{#if data.campaigns.ok}
			{#if data.campaigns.data.length === 0}
				<p class="rounded-md p-6 text-center text-ui text-text-2 outline -outline-offset-1 outline-border">{m.admin_waitlist_history_empty()}</p>
			{:else}
				<AdminTable label={m.admin_waitlist_history()} {columns} rows={data.campaigns.data} rowKey={(row) => row.id}>
					{#snippet cell(row, column)}
						{#if column.key === 'wave'}
							<span class="flex flex-col gap-1">
								<span class="font-mono">{m.admin_waitlist_wave({ wave: String(row.wave) })}</span>
								<Status kind={campaignKind[row.status]} label={campaignLabel[row.status]()} small />
							</span>
						{:else if column.key === 'subject'}
							<span class="flex min-w-0 flex-col gap-0.5">
								<span class="truncate text-text">{row.subject}</span>
								<span class="flex flex-wrap items-center gap-2 font-mono text-label text-text-3">
									<span>{dateTime(row.sent_at ?? row.created_at, language)}</span>
									{#if row.sender === 'ceo'}
										<span class="rounded bg-accent-bg px-1.5 py-0.5 text-accent">{m.admin_waitlist_sender_badge_ceo()}</span>
									{/if}
									{#if row.opens_nomi}
										<span class="rounded bg-surface-2 px-1.5 py-0.5 text-text-2">{m.admin_waitlist_opens_badge()}</span>
									{/if}
								</span>
							</span>
						{:else if column.key === 'progress'}
							<span class="font-mono text-caption tabular-nums">{m.admin_waitlist_progress({ sent: number(row.sent), queued: number(row.queued), failed: number(row.failed) })}</span>
						{:else if column.key === 'actions'}
							<span class="flex flex-wrap justify-end gap-2">
								{#if canWrite}
									<form method="POST" action="?/test" use:enhance={keep}>
										<input type="hidden" name="id" value={row.id} />
										<Button label={m.admin_waitlist_send_test()} variant="ghost" type="submit" />
									</form>
								{/if}
								{#if canManage && row.status === 'draft'}
									<Button label={m.admin_waitlist_send()} variant="inverse" onclick={() => {
										sending = row;
										confirming = true;
									}} />
								{/if}
							</span>
						{/if}
					{/snippet}
				</AdminTable>
			{/if}
		{:else}
			<LoadFailed title={m.admin_waitlist_campaigns_failed()} problem={data.campaigns.problem} />
		{/if}
	</section>
</div>

<form bind:this={sendForm} method="POST" action="?/send" use:enhance={keep} hidden>
	<input type="hidden" name="id" value={sendId} />
</form>

<ConfirmDialog
	bind:open={confirming}
	title={m.admin_waitlist_send_title({ wave: String(sending?.wave ?? '') })}
	body={sending?.opens_nomi ? m.admin_waitlist_send_opens_body({ subject: sending.subject }) : m.admin_waitlist_send_body({ subject: sending?.subject ?? '' })}
	confirmLabel={m.admin_waitlist_send_confirm()}
	cancelLabel={m.admin_cancel()}
	onconfirm={() => {
		sendId = sending?.id ?? '';
		confirming = false;
		queueMicrotask(() => sendForm?.requestSubmit());
	}}
/>
