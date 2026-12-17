<script lang="ts">
	import { FileCode2 } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import { can } from '$lib/admin/access';
	import type { AdminSoulListItem, SoulGroupId } from '$lib/admin/api';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Link from '$lib/ds/actions/Link.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import Outcome from '$lib/admin/ui/Outcome.svelte';

	let { data, form } = $props();

	const canWrite = $derived(can(data.access, 'agents', 'write'));

	const groupTitle = (id: SoulGroupId) => {
		if (id === 'core') return m.admin_souls_group_core();
		if (id === 'sub-agents') return m.admin_souls_group_sub_agents();
		return m.admin_souls_group_agents();
	};

	const groupDescription = (id: SoulGroupId) => {
		if (id === 'core') return m.admin_souls_group_core_desc();
		if (id === 'sub-agents') return m.admin_souls_group_sub_agents_desc();
		return m.admin_souls_group_agents_desc();
	};

	const columns: TableColumn<AdminSoulListItem>[] = [
		{ key: 'name', label: m.admin_col_name(), sort: (row) => row.name },
		{ key: 'file', label: m.admin_souls_col_file(), phone: false },
		{ key: 'description', label: m.admin_souls_col_desc(), phone: false },
		{ key: 'state', label: m.admin_souls_col_state() },
		{ key: 'action', label: m.admin_souls_col_action(), align: 'end' },
	];

	const totalCount = $derived(
		data.souls.ok ? data.souls.data.groups.reduce((acc, g) => acc + g.items.length, 0) : 0,
	);
</script>

{#snippet headerActions()}
	{#if canWrite && data.souls.ok}
		<form method="POST" action="?/sync" use:enhance>
			<Button label={m.admin_souls_sync()} variant="ghost" type="submit" />
		</form>
	{/if}
{/snippet}

<PageHeader
	title={m.admin_page_souls()}
	intro={m.admin_souls_intro()}
	meta={data.souls.ok ? (data.souls.data.s3_enabled ? m.admin_souls_storage_s3() : m.admin_souls_storage_disk()) : undefined}
	actions={canWrite && data.souls.ok ? headerActions : undefined}
/>

<Outcome {form} action="sync" done={m.admin_souls_synced()} failed={m.admin_souls_sync_failed()} />

{#if data.souls.ok}
	{#if totalCount === 0}
		<EmptyState icon={FileCode2} title={m.admin_souls_empty_title()} body={m.admin_souls_empty_body()} />
	{:else}
		<div class="flex flex-col gap-8">
			{#each data.souls.data.groups as group (group.id)}
				<section class="flex flex-col gap-3">
					<div class="flex flex-col gap-1">
						<div class="flex items-baseline gap-2">
							<h2 class="text-ui font-medium text-text">{groupTitle(group.id)}</h2>
							<span class="font-mono text-label text-text-3">{group.items.length}</span>
						</div>
						<p class="text-caption text-text-2">{groupDescription(group.id)}</p>
					</div>

					<AdminTable label={groupTitle(group.id)} {columns} rows={group.items} rowKey={(row) => row.id}>
						{#snippet cell(row, column)}
							{#if column.key === 'name'}
								<div class="flex flex-wrap items-center gap-1.5">
									<span class="font-medium text-text">{row.name}</span>
									{#if row.remixable}
										<Tag kind="neutral" label={m.admin_souls_remixable()} />
									{/if}
								</div>
							{:else if column.key === 'file'}
								<span class="font-mono text-label text-text-2">{row.id}.md</span>
							{:else if column.key === 'description'}
								<span class="text-text-2">{row.description}</span>
							{:else if column.key === 'state'}
								<div class="flex flex-wrap items-center gap-1.5">
									<Tag kind={row.customized ? 'go' : 'neutral'} label={row.customized ? m.admin_souls_customized() : m.admin_souls_default()} />
									<span class="font-mono text-label uppercase text-text-3">{row.source}</span>
									{#if row.current_version > 0}
										<span class="font-mono text-label text-text-3">v{row.current_version}</span>
									{/if}
								</div>
							{:else if column.key === 'action'}
								<div class="flex justify-end">
									<Link
										href="/admin/souls/{encodeURIComponent(row.group)}/{encodeURIComponent(row.slug)}"
										label={canWrite ? m.admin_souls_edit() : m.admin_souls_view()}
										variant="inline"
									/>
								</div>
							{/if}
						{/snippet}
					</AdminTable>
				</section>
			{/each}
		</div>
	{/if}
{:else}
	<LoadFailed title={m.admin_souls_failed()} problem={data.souls.problem} />
{/if}
