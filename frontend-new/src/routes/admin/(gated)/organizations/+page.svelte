<script lang="ts">
	import { Building2, SearchX } from '@lucide/svelte';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import type { AdminOrganization } from '$lib/admin/api';
	import { dateOnly, full } from '$lib/admin/format';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FilterBar from '$lib/ds/admin/FilterBar.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Pager from '$lib/ds/admin/Pager.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';

	let { data } = $props();

	const language = getLocale();
	const canViewProjects = $derived(can(data.access ?? {}, 'projects', 'view'));
	const link = 'rounded-xs font-mono text-text outline-offset-2 hover:underline';

	const columns: TableColumn<AdminOrganization>[] = [
		{ key: 'organization', label: m.admin_organizations_col_org(), sort: (row) => row.name },
		{ key: 'type', label: m.admin_organizations_col_type(), phone: false },
		{ key: 'owner', label: m.admin_organizations_col_owner(), phone: false, sort: (row) => row.owner_email ?? '' },
		{ key: 'members', label: m.admin_organizations_col_members(), align: 'end', sort: (row) => row.member_count },
		{ key: 'projects', label: m.admin_organizations_col_projects(), align: 'end', sort: (row) => row.project_count },
		{ key: 'created', label: m.admin_organizations_col_created(), phone: false, sort: (row) => row.created_at },
	];

	function kindHref(nextKind: 'all' | 'team' | 'personal'): string {
		const params = new URLSearchParams();
		if (data.query) params.set('query', data.query);
		if (nextKind !== 'all') params.set('kind', nextKind);
		return params.size > 0 ? `?${params}` : '/admin/organizations';
	}

	function pageHref(to: number): string {
		const params = new URLSearchParams(page.url.searchParams);
		params.set('page', String(to));
		return `?${params}`;
	}
</script>

<PageHeader title={m.admin_page_organizations()} intro={m.admin_organizations_intro()} />

<FilterBar
	label={m.admin_organizations_search()}
	placeholder={m.admin_organizations_search_placeholder()}
	query={data.query}
	keep={data.kind !== 'all' ? { kind: data.kind } : {}}
	submitLabel={m.admin_search_submit()}
>
	{#snippet filters()}
		<nav aria-label={m.admin_organizations_col_type()} class="flex items-center gap-1">
			{#each [
				{ value: 'all' as const, label: m.admin_organizations_type_all() },
				{ value: 'team' as const, label: m.admin_organizations_type_team() },
				{ value: 'personal' as const, label: m.admin_organizations_type_personal() },
			] as option (option.value)}
				<a
					href={kindHref(option.value)}
					aria-current={data.kind === option.value ? 'page' : undefined}
					class={[
						'inline-flex h-8.5 items-center rounded-sm px-3 text-ui transition-colors',
						data.kind === option.value ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface hover:text-text',
					]}
				>
					{option.label}
				</a>
			{/each}
		</nav>
	{/snippet}
</FilterBar>

{#if data.list.ok}
	{@const list = data.list.data}
	{#if list.organizations.length === 0}
		{#if data.query}
			<EmptyState icon={SearchX} title={m.admin_organizations_none_title({ query: data.query })} body={m.admin_organizations_none_body()} />
		{:else}
			<EmptyState icon={Building2} title={m.admin_organizations_empty_title()} body={m.admin_organizations_empty_body()} />
		{/if}
	{:else}
		{@const from = (data.page - 1) * data.pageSize + 1}
		<AdminTable label={m.admin_organizations_table()} {columns} rows={list.organizations} rowKey={(row) => row.id}>
			{#snippet cell(row, column)}
				{#if column.key === 'organization'}
					<span class="font-medium text-text">{row.name}</span>
				{:else if column.key === 'type'}
					<Tag kind="neutral" label={row.is_personal ? m.admin_organizations_type_personal() : m.admin_organizations_type_team()} />
				{:else if column.key === 'owner'}
					<span class="text-text-2">{row.owner_email ?? '—'}</span>
				{:else if column.key === 'members'}
					<span class="font-mono">{full(row.member_count, language)}</span>
				{:else if column.key === 'projects'}
					{#if canViewProjects}
						<a
							href="/admin/projects?org={row.id}"
							class={link}
							aria-label={m.admin_organizations_projects_link({ name: row.name, count: full(row.project_count, language) })}
						>
							{full(row.project_count, language)}
						</a>
					{:else}
						<span class="font-mono">{full(row.project_count, language)}</span>
					{/if}
				{:else if column.key === 'created'}
					<span class="font-mono text-label text-text-2">{dateOnly(row.created_at, language)}</span>
				{/if}
			{/snippet}
		</AdminTable>
		<Pager
			label={m.admin_organizations_pages()}
			summary={m.admin_pager_summary({ from: full(from, language), to: full(from + list.organizations.length - 1, language), total: full(list.total, language) })}
			previousLabel={m.admin_previous()}
			nextLabel={m.admin_next()}
			previousHref={data.page > 1 ? pageHref(data.page - 1) : undefined}
			nextHref={from + list.organizations.length - 1 < list.total ? pageHref(data.page + 1) : undefined}
		/>
	{/if}
{:else}
	<LoadFailed title={m.admin_organizations_failed()} problem={data.list.problem} />
{/if}
