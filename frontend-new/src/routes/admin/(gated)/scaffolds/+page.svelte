<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { can } from '$lib/admin/access';
	import type { AdminScaffoldSummary } from '$lib/admin/api';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import Link from '$lib/ds/actions/Link.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data } = $props();

	const canWrite = $derived(can(data.access, 'projects', 'write'));

	const columns: TableColumn<AdminScaffoldSummary>[] = [
		{ key: 'name', label: m.admin_col_name(), sort: (row) => row.name },
		{ key: 'stack', label: m.admin_scaffolds_col_stack(), phone: false },
		{ key: 'files', label: m.admin_scaffolds_col_files(), phone: false },
		{ key: 'state', label: m.admin_scaffolds_col_state() },
		{ key: 'action', label: m.admin_scaffolds_col_action(), align: 'end' },
	];
</script>

<PageHeader title={m.admin_page_scaffolds()} intro={m.admin_scaffolds_intro()} />

{#if data.scaffolds.ok}
	<AdminTable label={m.admin_page_scaffolds()} {columns} rows={data.scaffolds.data.scaffolds} rowKey={(row) => row.stack}>
		{#snippet cell(row, column)}
			{#if column.key === 'name'}
				<div class="flex flex-col gap-0.5">
					<span class="font-medium text-text">{row.name}</span>
					{#if row.description}<span class="text-caption text-text-3">{row.description}</span>{/if}
				</div>
			{:else if column.key === 'stack'}
				<span class="font-mono text-label text-text-2">{row.stack}</span>
			{:else if column.key === 'files'}
				<span class="font-mono text-label text-text-2">{row.file_count}</span>
			{:else if column.key === 'state'}
				<Tag kind={row.is_custom ? 'go' : 'neutral'} label={row.is_custom ? m.admin_scaffolds_custom() : m.admin_scaffolds_default()} />
			{:else if column.key === 'action'}
				<div class="flex justify-end">
					<Link
						href="/admin/scaffolds/{encodeURIComponent(row.stack)}"
						label={canWrite ? m.admin_scaffolds_edit() : m.admin_scaffolds_view()}
						variant="inline"
					/>
				</div>
			{/if}
		{/snippet}
	</AdminTable>
{:else}
	<LoadFailed title={m.admin_scaffolds_failed()} problem={data.scaffolds.problem} />
{/if}
