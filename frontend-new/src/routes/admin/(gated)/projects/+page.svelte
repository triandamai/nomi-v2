<script lang="ts">
	import { ArrowRightLeft, FolderKanban, SearchX } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import type { AdminOrganization, AdminOrganizationList, AdminProject } from '$lib/admin/api';
	import { dateOnly } from '$lib/admin/format';
	import { issueSummary, sandboxSummary } from '$lib/admin/projects';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FilterBar from '$lib/ds/admin/FilterBar.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	let { data, form } = $props();

	const language = getLocale();
	const link = 'rounded-xs text-text outline-offset-2 hover:underline';
	const canTransfer = $derived(can(data.access ?? {}, 'projects', 'write'));

	const columns = $derived<TableColumn<AdminProject>[]>([
		{ key: 'project', label: m.admin_col_project(), sort: (row) => row.name },
		{ key: 'owner', label: m.admin_projects_col_owner(), phone: false, sort: (row) => row.owner_email ?? '' },
		{ key: 'sandbox', label: m.admin_projects_col_sandbox() },
		{ key: 'issues', label: m.admin_projects_col_issues(), sort: (row) => row.open_issues },
		{ key: 'created', label: m.admin_projects_col_created(), phone: false, sort: (row) => row.created_at },
		...(canTransfer ? [{ key: 'actions', label: m.admin_col_actions(), align: 'end' as const }] : []),
	]);

	let transferOpen = $state(false);
	let transferring = $state<AdminProject | null>(null);
	let orgQuery = $state('');
	let orgOptions = $state<AdminOrganization[]>([]);
	let targetOrgId = $state('');
	let orgsLoading = $state(false);
	let orgsError = $state<string | null>(null);
	let transferringBusy = $state(false);
	let transferSubmitted = $state(false);
	let transferForm: HTMLFormElement | undefined = $state();
	let orgSearchTimer: ReturnType<typeof setTimeout> | undefined;
	let orgRequestSeq = 0;

	function orgLabel(org: AdminOrganization): string {
		if (org.is_personal && org.owner_email) {
			return m.admin_projects_transfer_personal_label({ name: org.name, owner: org.owner_email });
		}
		return org.name;
	}

	async function loadOrgs(query: string) {
		const seq = ++orgRequestSeq;
		orgsLoading = true;
		orgsError = null;
		const params = new URLSearchParams();
		if (query.trim()) params.set('query', query.trim());
		const url = params.size > 0 ? `/admin/projects/orgs?${params}` : '/admin/projects/orgs';
		const response = await fetch(url).catch(() => null);
		if (seq !== orgRequestSeq) return;
		orgsLoading = false;
		if (!response?.ok) {
			orgOptions = [];
			targetOrgId = '';
			orgsError = m.admin_projects_transfer_load_failed();
			return;
		}
		const payload = (await response.json().catch(() => null)) as AdminOrganizationList | null;
		const currentOrgId = transferring?.org_id ?? '';
		const filtered = (payload?.organizations ?? []).filter((org) => org.id !== currentOrgId);
		orgOptions = filtered;
		targetOrgId = filtered.some((org) => org.id === targetOrgId) ? targetOrgId : (filtered[0]?.id ?? '');
	}

	function openTransfer(project: AdminProject) {
		transferring = project;
		orgQuery = '';
		orgOptions = [];
		targetOrgId = '';
		orgsError = null;
		transferSubmitted = false;
		transferOpen = true;
		void loadOrgs('');
	}

	function onOrgQueryInput(next: string) {
		orgQuery = next;
		clearTimeout(orgSearchTimer);
		orgSearchTimer = setTimeout(() => {
			void loadOrgs(next);
		}, 200);
	}
</script>

<PageHeader title={m.admin_page_projects()} intro={m.admin_projects_intro()} />

<FilterBar
	label={m.admin_projects_search()}
	placeholder={m.admin_projects_search_placeholder()}
	query={data.query}
	keep={data.org ? { org: data.org } : {}}
	submitLabel={m.admin_search_submit()}
/>

{#if data.org}
	<div class="flex flex-wrap items-center justify-between gap-2">
		<Notice kind="info" text={m.admin_projects_org_filter_note()} />
		<Button href="/admin/projects" variant="secondary" label={m.admin_projects_org_filter_clear()} />
	</div>
{/if}

{#if !transferOpen}
	<Outcome {form} action="transfer" done={m.admin_projects_transfer_done()} failed={m.admin_projects_transfer_failed()} />
{/if}

{#if data.projects.ok}
	{#if data.projects.data.length === 0}
		{#if data.query}
			<EmptyState icon={SearchX} title={m.admin_projects_none_title({ query: data.query })} body={m.admin_projects_none_body()} />
		{:else}
			<EmptyState icon={FolderKanban} title={m.admin_projects_empty_title()} body={m.admin_projects_empty_body()} />
		{/if}
	{:else}
		<AdminTable label={m.admin_projects_table()} {columns} rows={data.projects.data} rowKey={(row) => row.id}>
			{#snippet cell(row, column)}
				{#if column.key === 'project'}
					<span class="flex min-w-0 flex-col">
						<a href="/admin/projects/{row.id}" class="font-mono font-medium {link}" aria-label={m.admin_project_open({ project: row.name })}>{row.name}</a>
						{#if row.workspace}<span class="text-caption text-text-3">{row.workspace}</span>{/if}
					</span>
				{:else if column.key === 'owner'}
					<span class="text-text-2">{row.owner_email ?? '—'}</span>
				{:else if column.key === 'sandbox'}
					<a href="/admin/sandboxes?project={row.id}" class={link} aria-label={m.admin_projects_sandbox_link({ project: row.name, summary: sandboxSummary(row) })}>{sandboxSummary(row)}</a>
				{:else if column.key === 'issues'}
					<a href="/admin/projects/{row.id}/issues" class={link} aria-label={m.admin_projects_issues_link({ project: row.name, summary: issueSummary(row) })}>{issueSummary(row)}</a>
				{:else if column.key === 'created'}
					<span class="font-mono text-label text-text-2">{dateOnly(row.created_at, language)}</span>
				{:else if column.key === 'actions' && canTransfer}
					<Button variant="secondary" iconStart={ArrowRightLeft} label={m.admin_projects_transfer()} onclick={() => openTransfer(row)} />
				{/if}
			{/snippet}
		</AdminTable>
	{/if}
{:else}
	<LoadFailed title={m.admin_projects_failed()} problem={data.projects.problem} />
{/if}

<Dialog
	bind:open={transferOpen}
	wide
	title={m.admin_projects_transfer_title({ name: transferring?.name ?? '' })}
	description={m.admin_projects_transfer_desc()}
	onclose={() => {
		clearTimeout(orgSearchTimer);
		transferringBusy = false;
		transferSubmitted = false;
	}}
>
	<div class="flex flex-col gap-3 pt-1">
		<TextField
			label={m.admin_projects_transfer_search()}
			value={orgQuery}
			placeholder={m.admin_projects_transfer_search_placeholder()}
			autocomplete="off"
			oninput={onOrgQueryInput}
		/>
		{#if orgsLoading}
			<p class="text-ui text-text-3">{m.admin_projects_transfer_loading()}</p>
		{:else if orgsError}
			<Notice kind="error" text={orgsError} />
		{:else if orgOptions.length === 0}
			<p class="text-ui text-text-3">{m.admin_projects_transfer_empty()}</p>
		{:else}
			<Select
				label={m.admin_projects_transfer_target()}
				bind:value={targetOrgId}
				options={orgOptions.map((org) => ({ value: org.id, label: orgLabel(org) }))}
			/>
		{/if}
		{#if transferOpen && transferSubmitted && form?.action === 'transfer' && !form.ok}
			<Outcome {form} action="transfer" done={m.admin_projects_transfer_done()} failed={m.admin_projects_transfer_failed()} />
		{/if}
		<form
			bind:this={transferForm}
			method="POST"
			action="?/transfer"
			hidden
			use:enhance={() => {
				transferringBusy = true;
				transferSubmitted = true;
				return async ({ result, update }) => {
					transferringBusy = false;
					await update();
					if (result.type === 'success') {
						transferOpen = false;
						transferring = null;
					}
				};
			}}
		>
			<input type="hidden" name="project_id" value={transferring?.id ?? ''} />
			<input type="hidden" name="target_org_id" value={targetOrgId} />
		</form>
	</div>
	{#snippet actions()}
		<Button label={m.admin_cancel()} variant="ghost" onclick={() => (transferOpen = false)} />
		<Button
			label={m.admin_projects_transfer_confirm()}
			variant="inverse"
			loading={transferringBusy}
			disabled={!targetOrgId || orgsLoading || Boolean(orgsError)}
			onclick={() => transferForm?.requestSubmit()}
		/>
	{/snippet}
</Dialog>
