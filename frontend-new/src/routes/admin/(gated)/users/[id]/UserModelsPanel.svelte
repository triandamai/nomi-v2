<script lang="ts">
	import { Cpu, Trash2 } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AdminUserModel, Problem } from '$lib/admin/api';
	import { dateOnly } from '$lib/admin/format';
	import type { Loaded } from '$lib/server/admin';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	type Props = {
		models: Loaded<AdminUserModel[]> | null;
		canDelete: boolean;
		form: { action?: string; ok?: boolean; problem?: Problem } | null | undefined;
	};
	let { models, canDelete, form }: Props = $props();

	const language = getLocale();

	const columns: TableColumn<AdminUserModel>[] = $derived([
		{ key: 'model', label: m.admin_user_models_col_model(), sort: (row) => row.label },
		{ key: 'status', label: m.admin_user_projects_col_status(), phone: false },
		{ key: 'added', label: m.admin_user_models_col_added(), phone: false, sort: (row) => row.created_at ?? '' },
		...(canDelete ? [{ key: 'actions', label: m.admin_col_actions(), align: 'end' as const }] : []),
	]);

	let deleting = $state<AdminUserModel | null>(null);
	let confirmOpen = $state(false);
	let deleteForm: HTMLFormElement | undefined = $state();
</script>

<Outcome {form} action="deleteModel" done={m.admin_user_model_deleted()} failed={m.admin_user_model_delete_failed()} />

{#if models?.ok}
	{#if models.data.length === 0}
		<EmptyState icon={Cpu} title={m.admin_user_models_empty_title()} body={m.admin_user_models_empty_body()} />
	{:else}
		<AdminTable label={m.admin_user_models_table()} {columns} rows={models.data} rowKey={(row) => row.id}>
			{#snippet cell(row, column)}
				{#if column.key === 'model'}
					<span class="flex min-w-0 flex-col">
						<span class="font-medium text-text">{row.label}</span>
						{#if row.provider !== row.label}<span class="text-caption text-text-3">{row.provider}</span>{/if}
						{#if row.model_id}<span class="font-mono text-label break-all text-text-3">{row.model_id}</span>{/if}
					</span>
				{:else if column.key === 'status'}
					<span class="flex flex-wrap items-center gap-1.5">
						<Tag kind={row.in_use ? 'go' : 'neutral'} label={row.in_use ? m.admin_user_model_in_use() : m.admin_user_model_not_in_use()} />
						{#if row.status === 'rejected'}
							<Tag kind="no-go" label={m.admin_user_model_key_refused()} />
						{:else if row.status === 'balance_empty'}
							<Tag kind="no-go" label={m.admin_user_model_balance_empty()} />
						{/if}
					</span>
				{:else if column.key === 'added'}
					<span class="font-mono text-label text-text-2">{row.created_at ? dateOnly(row.created_at, language) : '—'}</span>
				{:else if column.key === 'actions'}
					<div class="flex justify-end">
						<Button
							variant="ghost-danger"
							iconStart={Trash2}
							label={m.admin_user_project_delete()}
							onclick={() => {
								deleting = row;
								confirmOpen = true;
							}}
						/>
					</div>
				{/if}
			{/snippet}
		</AdminTable>
	{/if}
{:else if models}
	<LoadFailed title={m.admin_user_models_failed()} problem={models.problem} />
{/if}

<form bind:this={deleteForm} method="POST" action="?/deleteModel" use:enhance hidden>
	<input type="hidden" name="model_id" value={deleting?.id ?? ''} />
</form>

<ConfirmDialog
	bind:open={confirmOpen}
	title={m.admin_user_project_delete_title({ name: deleting?.label ?? '' })}
	body={m.admin_user_model_delete_body()}
	confirmLabel={m.admin_user_project_delete()}
	cancelLabel={m.admin_cancel()}
	onconfirm={() => {
		confirmOpen = false;
		deleteForm?.requestSubmit();
	}}
/>
