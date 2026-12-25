<script lang="ts">
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AppOperations, Problem } from '$lib/admin/api';
	import { dateOnly, full } from '$lib/admin/format';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import ConfirmDialog from '$lib/ds/admin/ConfirmDialog.svelte';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	type Props = {
		operations: { ok: true; data: AppOperations } | { ok: false; problem: Problem };
		canManage: boolean;
		form: { action?: string; ok?: boolean; problem?: Problem } | null | undefined;
	};
	let { operations, canManage, form }: Props = $props();

	type Left = { key: string; project: string; what: string; status: string; since: string; byHand: boolean };

	const language = getLocale();
	const facts = $derived(
		operations.ok
			? [
					{ label: m.admin_app_ops_apps(), value: m.admin_app_ops_of({ used: full(operations.data.cloud_run_apps, language), limit: full(operations.data.limits.max_apps, language) }) },
					{ label: m.admin_app_ops_running(), value: full(operations.data.publishes.running, language) },
					{
						label: m.admin_app_ops_today(),
						value: m.admin_app_ops_today_value({ succeeded: full(operations.data.publishes.succeeded_today, language), failed: full(operations.data.publishes.failed_today, language) }),
					},
					{ label: m.admin_app_ops_publish_minutes(), value: full(operations.data.publishes.minutes_this_month, language) },
					{ label: m.admin_app_ops_workspace_minutes(), value: full(operations.data.workspace_minutes_this_month, language) },
				]
			: [],
	);
	const left = $derived<Left[]>(
		operations.ok
			? [
					...operations.data.cleanups.map((row) => ({
						key: `app/${row.project_id}`,
						project: row.project_id,
						what: row.apps.join(', '),
						status: row.attempts ? m.admin_app_ops_retrying({ count: row.attempts }) : m.admin_app_ops_waiting(),
						since: row.created_at,
						byHand: false,
					})),
					...operations.data.databases_to_delete.map((row) => ({
						key: `database/${row.project_id}`,
						project: row.project_id,
						what: row.resources.join(', '),
						status: m.admin_app_ops_by_hand(),
						since: row.created_at,
						byHand: true,
					})),
				]
			: [],
	);
	const columns: TableColumn<Left>[] = $derived([
		{ key: 'what', label: m.admin_app_ops_what() },
		{ key: 'since', label: m.admin_app_ops_since(), phone: false },
		...(canManage && left.some((row) => row.byHand) ? [{ key: 'actions', label: m.admin_app_databases_actions(), align: 'end' as const }] : []),
	]);

	let marking = $state<Left | null>(null);
	let confirmOpen = $state(false);
	let markForm: HTMLFormElement | undefined = $state();
</script>

{#if operations.ok}
	<FormSection title={m.admin_app_ops()} description={m.admin_app_ops_desc()}>
		<dl class="grid gap-4 sm:grid-cols-2">
			{#each facts as fact (fact.label)}
				<div class="flex flex-col gap-1">
					<dt class="text-caption text-text-2">{fact.label}</dt>
					<dd class="text-ui font-medium text-text tabular-nums">{fact.value}</dd>
				</div>
			{/each}
		</dl>
	</FormSection>

	<FormSection title={m.admin_app_ops_left()} description={m.admin_app_ops_left_desc()}>
		{#if left.length === 0}
			<p class="text-ui text-text-2">{m.admin_app_ops_left_none()}</p>
		{:else}
			<AdminTable label={m.admin_app_ops_left()} {columns} rows={left} rowKey={(row) => row.key}>
				{#snippet cell(row, column)}
					{#if column.key === 'what'}
						<span class="flex min-w-0 flex-col">
							<span class="font-mono text-label wrap-anywhere">{row.what}</span>
							<span class="text-caption text-text-2">{row.status}</span>
						</span>
					{:else if column.key === 'since'}
						<span class="font-mono text-label text-text-2">{dateOnly(row.since, language)}</span>
					{:else if column.key === 'actions' && row.byHand}
						<span class="-mr-3 inline-flex">
							<Button
								label={m.admin_app_ops_mark()}
								variant="ghost"
								aria-label={m.admin_app_ops_mark_label({ databases: row.what })}
								onclick={() => ((marking = row), (confirmOpen = true))}
							/>
						</span>
					{/if}
				{/snippet}
			</AdminTable>
		{/if}
		<Outcome {form} action="databasesDeleted" done={m.admin_app_ops_marked()} failed={m.admin_app_ops_mark_failed()} />
	</FormSection>
{:else}
	<LoadFailed title={m.admin_app_ops_failed()} problem={operations.problem} />
{/if}

{#if canManage}
	<form
		bind:this={markForm}
		method="POST"
		action="?/databasesDeleted"
		use:enhance={() => async ({ update }) => {
			await update({ reset: false });
			marking = null;
		}}
		hidden
	>
		<input type="hidden" name="project_id" value={marking?.project ?? ''} />
	</form>
	<ConfirmDialog
		bind:open={confirmOpen}
		title={m.admin_app_ops_mark_title()}
		body={m.admin_app_ops_mark_body({ databases: marking?.what ?? '' })}
		confirmLabel={m.admin_app_ops_mark()}
		cancelLabel={m.admin_cancel()}
		onconfirm={() => {
			confirmOpen = false;
			markForm?.requestSubmit();
		}}
	/>
{/if}
