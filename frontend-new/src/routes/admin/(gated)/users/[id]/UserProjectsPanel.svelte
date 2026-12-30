<script lang="ts">
	import { FolderKanban, HardDrive, Pencil, Trash2 } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AdminUserProject } from '$lib/admin/api';
	import { dateOnly, formatBytes, full } from '$lib/admin/format';
	import { issueSummary, sandboxSummary } from '$lib/admin/projects';
	import type { Loaded } from '$lib/server/admin';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	type Props = {
		userId: string;
		basePath?: string;
		projects: Loaded<AdminUserProject[]> | null;
		canEditProject: boolean;
		canDeleteProject: boolean;
		form: { action?: string; ok?: boolean; problem?: { status: number; message: string } } | null | undefined;
	};
	let { userId, basePath = '/admin/users', projects, canEditProject, canDeleteProject, form }: Props = $props();

	const language = getLocale();
	const link = 'rounded-xs text-text outline-offset-2 hover:underline';

	const columns: TableColumn<AdminUserProject>[] = [
		{ key: 'project', label: m.admin_col_project(), sort: (row) => row.name },
		{ key: 'status', label: m.admin_user_projects_col_status(), phone: false, sort: (row) => row.status },
		{ key: 'files', label: m.admin_user_projects_col_files(), align: 'end', phone: false, sort: (row) => row.file_count },
		{ key: 'sandbox', label: m.admin_projects_col_sandbox(), phone: false },
		{ key: 'issues', label: m.admin_projects_col_issues(), phone: false, sort: (row) => row.open_issues },
		{ key: 'created', label: m.admin_projects_col_created(), phone: false, sort: (row) => row.created_at },
		{ key: 'actions', label: m.admin_col_actions(), align: 'end' },
	];

	let editing = $state<AdminUserProject | null>(null);
	let deleting = $state<AdminUserProject | null>(null);
	let confirmOpen = $state(false);
	let deleteForm: HTMLFormElement | undefined = $state();
</script>

<Outcome {form} action="renameProject" done={m.admin_user_project_renamed()} failed={m.admin_user_project_action_failed()} />
<Outcome {form} action="deleteProject" done={m.admin_user_project_deleted()} failed={m.admin_user_project_action_failed()} />

{#if editing && canEditProject}
	<form
		method="POST"
		action="?/renameProject"
		use:enhance={() =>
			async ({ result, update }) => {
				await update();
				if (result.type === 'success') editing = null;
			}}
	>
		<input type="hidden" name="project_id" value={editing.id} />
		<FormSection title={m.admin_user_project_edit_title({ name: editing.name })} description={m.admin_user_project_edit_desc()}>
			{#snippet footer()}
				<Button label={m.admin_cancel()} variant="ghost" onclick={() => (editing = null)} />
				<Button label={m.admin_save()} variant="inverse" type="submit" />
			{/snippet}
			<div class="grid gap-4 sm:grid-cols-2">
				<TextField label={m.admin_col_project()} name="name" value={editing.name} autocomplete="off" />
				<TextField label={m.admin_user_project_description()} name="description" value={editing.description ?? ''} autocomplete="off" />
			</div>
		</FormSection>
	</form>
{/if}

{#if projects?.ok}
	{#if projects.data.length === 0}
		<EmptyState icon={FolderKanban} title={m.admin_user_projects_empty_title()} body={m.admin_user_projects_empty_body()} />
	{:else}
		<AdminTable label={m.admin_user_projects_table()} {columns} rows={projects.data} rowKey={(row) => row.id}>
			{#snippet cell(row, column)}
				{#if column.key === 'project'}
					<span class="flex min-w-0 flex-col">
						<span class="font-mono font-medium text-text">{row.name}</span>
						{#if row.workspace || row.description}
							<span class="truncate text-caption text-text-3">{[row.workspace, row.description].filter(Boolean).join(' · ')}</span>
						{/if}
					</span>
				{:else if column.key === 'status'}
					<span class="flex flex-wrap items-center gap-1.5">
						<Tag kind="neutral" label={row.status} />
						<span class="font-mono text-label text-text-3">{row.runtime}</span>
					</span>
				{:else if column.key === 'files'}
					<span class="flex flex-col items-end font-mono text-label">
						<span class="text-text">{full(row.file_count, language)}</span>
						<span class="text-text-3">{formatBytes(row.storage_bytes, language)}</span>
					</span>
				{:else if column.key === 'sandbox'}
					<a href="/admin/sandboxes?project={row.id}" class={link}>{sandboxSummary(row)}</a>
				{:else if column.key === 'issues'}
					<a href="/admin/projects/{row.id}/issues" class={link}>{issueSummary(row)}</a>
				{:else if column.key === 'created'}
					<span class="font-mono text-label text-text-2">{dateOnly(row.created_at, language)}</span>
				{:else if column.key === 'actions'}
					<div class="flex items-center justify-end gap-1.5">
						<Button
							href="{basePath}/{userId}?tab=storage&category=project&project={row.id}"
							variant="secondary"
							iconStart={HardDrive}
							label={m.admin_user_project_open_files()}
						/>
						{#if canEditProject}
							<Button variant="ghost" iconStart={Pencil} label={m.admin_user_project_edit()} onclick={() => (editing = row)} />
						{/if}
						{#if canDeleteProject}
							<Button
								variant="ghost-danger"
								iconStart={Trash2}
								label={m.admin_user_project_delete()}
								onclick={() => {
									deleting = row;
									confirmOpen = true;
								}}
							/>
						{/if}
					</div>
				{/if}
			{/snippet}
		</AdminTable>
	{/if}
{:else if projects}
	<LoadFailed title={m.admin_user_projects_failed()} problem={projects.problem} />
{/if}

<form bind:this={deleteForm} method="POST" action="?/deleteProject" use:enhance hidden>
	<input type="hidden" name="project_id" value={deleting?.id ?? ''} />
</form>

<ConfirmDialog
	bind:open={confirmOpen}
	title={m.admin_user_project_delete_title({ name: deleting?.name ?? '' })}
	body={m.admin_user_project_delete_body()}
	confirmLabel={m.admin_user_project_delete()}
	cancelLabel={m.admin_cancel()}
	onconfirm={() => {
		confirmOpen = false;
		deleteForm?.requestSubmit();
	}}
/>
