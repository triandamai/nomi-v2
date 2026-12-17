<script lang="ts">
	import { goto } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { can } from '$lib/admin/access';
	import { dateTime } from '$lib/admin/format';
	import { BUSINESS_TYPES, ENTRY_STATUSES, SOURCES, type Entry } from '$lib/admin/waitlist';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import FilterBar from '$lib/ds/admin/FilterBar.svelte';
	import AdminTable, { type TableColumn } from '$lib/ds/admin/AdminTable.svelte';
	import Pager from '$lib/ds/admin/Pager.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import { Download } from '@lucide/svelte';

	let { data } = $props();

	const language = getLocale();
	const number = (value: number) => value.toLocaleString(language === 'en' ? 'en-GB' : 'id-ID');

	const statusLabels: Record<Entry['status'], () => string> = {
		pending: m.admin_waitlist_status_pending,
		waiting: m.admin_waitlist_status_waiting,
		emailed: m.admin_waitlist_status_emailed,
		joined: m.admin_waitlist_status_joined,
		unsubscribed: m.admin_waitlist_status_unsubscribed,
	};
	const statusKinds: Record<Entry['status'], 'idle' | 'working' | 'live' | 'failed'> = { pending: 'idle', waiting: 'idle', emailed: 'working', joined: 'live', unsubscribed: 'failed' };
	const sourceLabels: Record<Entry['source'], () => string> = { form: m.admin_waitlist_source_form, beta: m.admin_waitlist_source_beta };
	const typeLabels: Record<Entry['business_type'], () => string> = {
		umkm: m.waitlist_type_umkm,
		small_business: m.waitlist_type_small_business,
		company: m.waitlist_type_company,
		freelancer: m.waitlist_type_freelancer,
		other: m.waitlist_type_other,
	};

	const any = { value: '', label: m.admin_waitlist_any() };
	const columns: TableColumn<Entry>[] = [
		{ key: 'email', label: m.admin_waitlist_col_email() },
		{ key: 'type', label: m.admin_waitlist_col_type(), phone: false },
		{ key: 'building', label: m.admin_waitlist_col_building(), phone: false },
		{ key: 'source', label: m.admin_waitlist_col_source(), phone: false },
		{ key: 'status', label: m.admin_waitlist_col_status() },
		{ key: 'joined', label: m.admin_waitlist_col_joined(), align: 'end', phone: false },
	];

	const pageHref = (page: number) => `?${data.query}${data.query ? '&' : ''}page=${page}`;
	const exportHref = $derived(`/admin/waitlist/people/export.csv${data.query ? `?${data.query}` : ''}`);
	const keep = $derived(Object.fromEntries(Object.entries({ status: data.filter.status, source: data.filter.source, business_type: data.filter.business_type }).filter((pair): pair is [string, string] => Boolean(pair[1]))));

	function filterBy(name: string, value: string) {
		const params = new URLSearchParams(data.query);
		if (value) params.set(name, value);
		else params.delete(name);
		goto(`?${params.toString()}`, { keepFocus: true });
	}
</script>

<PageHeader title={m.admin_page_waitlist_people()} intro={m.admin_waitlist_people_intro()} />

<div class="mb-4">
	<FilterBar label={m.admin_waitlist_search()} placeholder={m.admin_waitlist_search_placeholder()} name="q" query={data.filter.q ?? ''} submitLabel={m.admin_waitlist_search_submit()} {keep}>
		{#snippet filters()}
			<Select label={m.admin_waitlist_status()} value={data.filter.status ?? ''} options={[any, ...ENTRY_STATUSES.map((value) => ({ value, label: statusLabels[value]() }))]} onchange={(value) => filterBy('status', value)} />
			<Select label={m.admin_waitlist_source()} value={data.filter.source ?? ''} options={[any, ...SOURCES.map((value) => ({ value, label: sourceLabels[value]() }))]} onchange={(value) => filterBy('source', value)} />
			<Select label={m.admin_waitlist_type()} value={data.filter.business_type ?? ''} options={[any, ...BUSINESS_TYPES.map((value) => ({ value, label: typeLabels[value]() }))]} onchange={(value) => filterBy('business_type', value)} />
		{/snippet}
		{#snippet actions()}
			{#if can(data.access, 'waitlist', 'write')}
				<Button label={m.admin_waitlist_export()} variant="secondary" iconStart={Download} href={exportHref} />
			{/if}
		{/snippet}
	</FilterBar>
</div>

{#if data.entries.ok}
	{@const result = data.entries.data}
	{#if result.entries.length === 0}
		<p class="rounded-md p-6 text-center text-ui text-text-2 outline -outline-offset-1 outline-border">{m.admin_waitlist_people_empty()}</p>
	{:else}
		<AdminTable label={m.admin_waitlist_people_label()} {columns} rows={result.entries} rowKey={(row) => row.id} muted={(row) => row.status === 'unsubscribed'}>
			{#snippet cell(row, column)}
				{#if column.key === 'email'}
					<span class="flex min-w-0 flex-col">
						<span class="truncate text-text">{row.email}</span>
						{#if row.utm_source || row.referrer_host}<span class="truncate font-mono text-label text-text-3">{row.utm_source || row.referrer_host}</span>{/if}
					</span>
				{:else if column.key === 'type'}
					{typeLabels[row.business_type]()}
				{:else if column.key === 'building'}
					<span class="line-clamp-2 max-w-64 text-text-2">{row.building || '—'}</span>
				{:else if column.key === 'source'}
					{sourceLabels[row.source]()}
				{:else if column.key === 'status'}
					<Status kind={statusKinds[row.status]} label={statusLabels[row.status]()} small />
				{:else if column.key === 'joined'}
					<span class="font-mono tabular-nums">{dateTime(row.created_at, language)}</span>
				{/if}
			{/snippet}
		</AdminTable>
		<div class="mt-4">
			<Pager
				label={m.admin_waitlist_pages()}
				summary={m.admin_waitlist_summary({ from: number((result.page - 1) * result.per_page + 1), to: number((result.page - 1) * result.per_page + result.entries.length), total: number(result.total) })}
				previousLabel={m.admin_waitlist_previous()}
				nextLabel={m.admin_waitlist_next()}
				previousHref={result.page > 1 ? pageHref(result.page - 1) : undefined}
				nextHref={result.page * result.per_page < result.total ? pageHref(result.page + 1) : undefined}
			/>
		</div>
	{/if}
{:else}
	<LoadFailed title={m.admin_waitlist_people_failed()} problem={data.entries.problem} />
{/if}
