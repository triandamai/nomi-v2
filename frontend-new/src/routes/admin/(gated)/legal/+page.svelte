<script lang="ts">
	import { enhance } from '$app/forms';
	import { Plus, Scale } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import type { LegalListItem } from '$lib/admin/legal';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	// Admin › Legal (legal: view): the documents people read on /legal and agree to, what's public
	// and what's in draft. With write: add a document. Built directly from the console's components
	// (the owner asked for admin screens without pen frames).
	let { data, form } = $props();

	const language = getLocale();
	const canWrite = $derived(can(data.access, 'legal', 'write'));
	// A refused create keeps its dialog open with the reason.
	const refusedCreate = () => form?.action === 'create' && !form.ok;
	let creating = $state(refusedCreate());

	const columns: TableColumn<LegalListItem>[] = [
		{ key: 'document', label: m.admin_legal_col_document(), sort: (row) => row.sort },
		{ key: 'consent', label: m.admin_legal_col_consent(), phone: false },
		{ key: 'published', label: m.admin_legal_col_published() },
		{ key: 'draft', label: m.admin_legal_col_draft(), phone: false },
		{ key: 'updated', label: m.admin_legal_col_updated(), align: 'end', phone: false },
	];

	const date = (iso: string | null) => (iso ? new Date(iso).toLocaleDateString(language, { day: 'numeric', month: 'short', year: 'numeric' }) : '—');
	const nothingPublic = $derived(data.documents.ok && data.documents.data.length > 0 && data.documents.data.every((d) => !d.current_version));
</script>

<PageHeader title={m.admin_page_legal()} intro={m.admin_legal_intro()}>
	{#snippet actions()}
		{#if canWrite}<Button label={m.admin_legal_new()} variant="inverse" iconStart={Plus} onclick={() => (creating = true)} />{/if}
	{/snippet}
</PageHeader>

{#if !data.documents.ok}
	<LoadFailed title={m.admin_legal_load_failed()} problem={data.documents.problem} />
{:else if data.documents.data.length === 0}
	<EmptyState icon={Scale} title={m.admin_legal_empty_title()} body={m.admin_legal_empty_body()} />
{:else}
	{#if nothingPublic}<Notice kind="warning" text={m.admin_legal_nothing_public()} />{/if}
	<AdminTable label={m.admin_page_legal()} {columns} rows={data.documents.data} rowKey={(row) => row.slug} muted={(row) => row.deleted}>
		{#snippet cell(row, column)}
			{#if column.key === 'document'}
				<span class="flex min-w-0 flex-col">
					<a href="/admin/legal/{row.slug}" class="truncate rounded-xs font-medium text-text outline-offset-2 hover:underline">{row.title ?? row.slug}</a>
					<span class="font-mono text-label text-text-3">/legal/{row.slug}{row.deleted ? ` · ${m.admin_legal_withdrawn()}` : ''}</span>
				</span>
			{:else if column.key === 'consent'}
				{#if row.consent_key}<Tag kind="neutral" label={row.consent_key} />{:else}<span class="text-text-3">—</span>{/if}
			{:else if column.key === 'published'}
				{#if row.current_version}<span class="font-mono text-label text-text-2">v{row.current_version}</span>{:else}<span class="text-text-3">{m.admin_legal_not_yet()}</span>{/if}
			{:else if column.key === 'draft'}
				{#if row.draft_version}<Tag kind="no-go" label={m.admin_legal_draft_tag({ version: row.draft_version })} />{:else}<span class="text-text-3">—</span>{/if}
			{:else if column.key === 'updated'}
				<span class="font-mono text-label text-text-3">{date(row.updated_at)}</span>
			{/if}
		{/snippet}
	</AdminTable>
{/if}

{#if canWrite}
	<Dialog bind:open={creating} title={m.admin_legal_new_title()} description={m.admin_legal_new_body()}>
		<form method="POST" action="?/create" use:enhance={() => ({ update }) => update({ reset: false })} class="flex flex-col gap-4">
			<TextField label={m.admin_legal_slug()} name="slug" helper={m.admin_legal_slug_helper()} placeholder="keamanan" mono required autocomplete="off" />
			<TextField label={m.admin_legal_order()} name="sort" value="10" mono autocomplete="off" />
			<TextField label={m.admin_legal_consent_key()} name="consent_key" helper={m.admin_legal_consent_key_helper()} placeholder="security" mono autocomplete="off" />
			<Outcome {form} action="create" failed={m.admin_legal_create_failed()} />
			<div class="flex justify-end gap-3">
				<Button label={m.admin_cancel()} variant="secondary" onclick={() => (creating = false)} />
				<Button label={m.admin_legal_create()} variant="inverse" type="submit" />
			</div>
		</form>
	</Dialog>
{/if}
