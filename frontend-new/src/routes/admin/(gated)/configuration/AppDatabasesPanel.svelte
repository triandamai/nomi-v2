<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AppDatabase, DatabaseProject, Problem } from '$lib/admin/api';
	import { dateOnly } from '$lib/admin/format';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import SecretField from '$lib/ds/admin/SecretField.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	type Props = {
		databases: { ok: true; data: AppDatabase[] } | { ok: false; problem: Problem };
		projects: DatabaseProject[] | null;
		canManage: boolean;
		form: { action?: string; ok?: boolean; problem?: Problem; data?: unknown } | null | undefined;
	};
	let { databases, projects, canManage, form }: Props = $props();

	const language = getLocale();
	const columns: TableColumn<AppDatabase>[] = $derived([
		{ key: 'app', label: m.admin_app_databases_app(), sort: (row) => row.project_name },
		{ key: 'resource', label: m.admin_app_databases_resource(), phone: false },
		{ key: 'checked', label: m.admin_app_databases_checked(), phone: false, sort: (row) => row.checked_at },
		...(canManage ? [{ key: 'actions', label: m.admin_app_databases_actions(), align: 'end' as const }] : []),
	]);
	const saved = $derived(form?.action === 'registerDatabase' && form.ok ? form : null);
	const savedFor = $derived((form?.data as { project?: string } | undefined)?.project ?? '');

	let removing = $state<AppDatabase | null>(null);
	let confirmOpen = $state(false);
	let saving = $state(false);
	let removeForm: HTMLFormElement | undefined = $state();
</script>

{#if databases.ok}
	<FormSection title={m.admin_app_databases()} description={m.admin_app_databases_desc()}>
		{#if databases.data.length === 0}
			<p class="text-ui text-text-2">{m.admin_app_databases_empty()}</p>
		{:else}
			<AdminTable label={m.admin_app_databases()} {columns} rows={databases.data} rowKey={(row) => `${row.project_id}/${row.environment}`}>
				{#snippet cell(row, column)}
					{#if column.key === 'app'}
						<span class="flex min-w-0 flex-col">
							<span class="font-medium wrap-anywhere">{row.project_name}</span>
							<span class="text-caption text-text-3">{row.environment}</span>
							<span class="font-mono text-label wrap-anywhere text-text-2 sm:hidden">{row.resource}</span>
						</span>
					{:else if column.key === 'resource'}
						<span class="font-mono text-label wrap-anywhere text-text-2">{row.resource}</span>
					{:else if column.key === 'checked'}
						<span class="font-mono text-label text-text-2">{dateOnly(row.checked_at, language)}</span>
					{:else if column.key === 'actions'}
						<span class="-mr-3 inline-flex">
							<Button
								label={m.admin_app_databases_remove()}
								variant="ghost-danger"
								aria-label={m.admin_app_databases_remove_label({ project: row.project_name, environment: row.environment })}
								onclick={() => ((removing = row), (confirmOpen = true))}
							/>
						</span>
					{/if}
				{/snippet}
			</AdminTable>
		{/if}
		<Outcome {form} action="forgetDatabase" done={m.admin_app_databases_removed()} failed={m.admin_app_databases_remove_failed()} />
	</FormSection>
{:else}
	<LoadFailed title={m.admin_app_databases_failed()} problem={databases.problem} />
{/if}

{#if canManage}
	{#snippet add()}<Button label={m.admin_app_databases_add_action()} variant="inverse" type="submit" loading={saving} />{/snippet}
	<form
		method="POST"
		action="?/registerDatabase"
		use:enhance={() => {
			saving = true;
			return async ({ update }) => {
				await update({ reset: false });
				saving = false;
			};
		}}
	>
		<FormSection title={m.admin_app_databases_add()} description={m.admin_app_databases_add_desc()} footer={add}>
			{#key saved}
				<div class="grid gap-4 sm:grid-cols-2">
					{#if projects}
						<Select
							label={m.admin_app_databases_app()}
							name="project_id"
							options={[
								{ value: '', label: m.admin_app_databases_choose(), disabled: true },
								...projects.map((project) => ({ value: project.id, label: project.owner ? `${project.name} (${project.owner})` : project.name })),
							]}
							required
						/>
					{:else}
						<TextField label={m.admin_app_databases_project_id()} name="project_id" helper={m.admin_app_databases_project_id_helper()} mono required autocomplete="off" />
					{/if}
					<TextField label={m.admin_app_databases_environment()} name="environment" value="production" mono required autocomplete="off" />
					<div class="sm:col-span-2">
						<TextField label={m.admin_app_databases_resource()} name="resource" mono required autocomplete="off" />
					</div>
					<SecretField label={m.admin_app_databases_pooler()} name="pooler_url" set={false} status={m.admin_app_databases_pooler_helper()} required />
					<SecretField label={m.admin_app_databases_direct()} name="direct_url" set={false} status={m.admin_app_databases_direct_helper()} required />
				</div>
			{/key}
			<Outcome {form} action="registerDatabase" done={m.admin_app_databases_saved({ project: savedFor })} failed={m.admin_app_databases_save_failed()} />
		</FormSection>
	</form>

	<form
		bind:this={removeForm}
		method="POST"
		action="?/forgetDatabase"
		use:enhance={() => async ({ update }) => {
			await update({ reset: false });
			removing = null;
		}}
		hidden
	>
		<input type="hidden" name="project_id" value={removing?.project_id ?? ''} />
		<input type="hidden" name="environment" value={removing?.environment ?? ''} />
	</form>
	<ConfirmDialog
		bind:open={confirmOpen}
		title={m.admin_app_databases_remove_title({ project: removing?.project_name ?? '' })}
		body={m.admin_app_databases_remove_body({ environment: removing?.environment ?? '' })}
		confirmLabel={m.admin_app_databases_remove()}
		cancelLabel={m.admin_cancel()}
		onconfirm={() => {
			confirmOpen = false;
			removeForm?.requestSubmit();
		}}
	/>
{/if}
