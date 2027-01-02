<script lang="ts">
	import { ChevronRight, FileText } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { dateTime, full } from '$lib/admin/format';
	import { sandboxState } from '$lib/admin/logs';
	import LoadFailed from '$lib/admin/ui/LoadFailed.svelte';
	import { timeZone } from '$lib/admin/zone.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import FilterBar from '$lib/ds/admin/FilterBar.svelte';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import Pager from '$lib/ds/admin/Pager.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	const PATH = '/admin/observability/sandboxes';

	let { data } = $props();

	const language = getLocale();
	const zone = timeZone(() => null);
	let typed = $derived(data.query);

	function at(change: { problems?: boolean; page?: number }): string {
		const search = new URLSearchParams();
		if (data.query) search.set('query', data.query);
		if (change.problems ?? data.problems) search.set('problems', 'true');
		if (change.page && change.page > 1) search.set('page', String(change.page));
		return search.size > 0 ? `${PATH}?${search}` : PATH;
	}

	const nothing = $derived(
		data.query
			? { title: m.admin_logs_none_title(), body: m.admin_logs_none_body() }
			: data.problems
				? { title: m.admin_logs_calm_title(), body: m.admin_logs_calm_body() }
				: { title: m.admin_logs_empty_title(), body: m.admin_logs_empty_body() },
	);
</script>

<PageHeader title={m.admin_page_sandbox_log()} intro={m.admin_logs_sandboxes_intro()} />

<FilterBar label={m.admin_logs_search()} placeholder={m.admin_logs_search_placeholder()} bind:query={typed} submitLabel={m.admin_logs_search_submit()} keep={data.problems ? { problems: 'true' } : {}}>
	{#snippet filters()}
		<Button label={data.problems ? m.admin_logs_everything() : m.admin_logs_problems()} variant="secondary" href={at({ problems: !data.problems })} />
	{/snippet}
</FilterBar>

{#if !data.feed.ok}
	<LoadFailed title={m.admin_logs_failed()} problem={data.feed.problem} />
{:else}
	{@const { entries, page, more } = data.feed.data}
	{#if entries.length === 0}
		<EmptyState icon={FileText} title={nothing.title} body={nothing.body} />
	{:else}
		<ul aria-label={m.admin_page_sandbox_log()} class="w-full overflow-hidden rounded-md border border-border bg-bg">
			{#each entries as project (project.project_id)}
				{@const now = sandboxState(project.state)}
				<li class="border-b border-border last:border-b-0">
					<a href="{PATH}/{project.project_id}" class="flex min-h-11 items-center gap-3 px-4 py-3 -outline-offset-2 hover:bg-surface">
						<span class="flex min-w-0 flex-1 flex-col gap-1 sm:flex-row sm:items-start sm:gap-4">
							<span class="flex min-w-0 flex-1 flex-col gap-0.5">
								<span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
									<span class="min-w-0 text-ui font-medium break-words text-text">{project.project_name}</span>
									<Tag kind={now.kind} label={now.label} />
								</span>
								{#if project.owner_email}<span class="text-caption break-all text-text-2">{project.owner_email}</span>{/if}
							</span>
							<span class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-1 font-mono text-label tabular-nums text-text-2 sm:h-5">
								{#if project.problems > 0}<span class="text-danger">{m.admin_logs_sandbox_problems({ count: full(project.problems, language) })}</span>{/if}
								<span>{m.admin_logs_sandbox_entries({ count: full(project.entries, language) })}</span>
								<time datetime={project.changed_at}>{dateTime(project.changed_at, language, zone.value)}</time>
							</span>
						</span>
						<span aria-hidden="true" class="inline-flex text-text-3"><Icon icon={ChevronRight} size={14} /></span>
					</a>
				</li>
			{/each}
		</ul>
	{/if}
	{#if page > 1 || more}
		<Pager
			label={m.admin_logs_pages()}
			summary={m.admin_logs_page({ page: full(page, language) })}
			previousLabel={m.admin_previous()}
			nextLabel={m.admin_next()}
			previousHref={page > 1 ? at({ page: page - 1 }) : undefined}
			nextHref={more ? at({ page: page + 1 }) : undefined}
		/>
	{/if}
{/if}
