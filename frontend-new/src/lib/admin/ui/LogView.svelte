<script lang="ts">
	import { ChevronRight, FileText } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { Problem } from '$lib/admin/api';
	import { dateTime, full } from '$lib/admin/format';
	import type { LogRow } from '$lib/admin/logs';
	import { timeZone } from '$lib/admin/zone.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import FilterBar from '$lib/ds/admin/FilterBar.svelte';
	import PageHeader from '$lib/ds/admin/PageHeader.svelte';
	import Pager from '$lib/ds/admin/Pager.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';
	import LoadFailed from './LoadFailed.svelte';

	// Admin → Observability: a log, newest first. A line says what it was about, how it ended, when
	// and for how long; opening it shows the reason, the details and the end of the output.
	type Props = {
		title: string;
		intro: string;
		path: string;
		query: string;
		problems: boolean;
		rows?: LogRow[];
		page?: number;
		more?: boolean;
		problem?: Problem;
		/** `none` when the log sits inside a page that has its own header. */
		heading?: 'page' | 'none';
		/** A page inside another: back to its list. */
		back?: { href: string; label: string };
		/** `project` when it's one project's page already, so there's nothing to search for. */
		scope?: 'all' | 'project';
		/** What else the address keeps on every link and search (that page's tab). */
		keep?: Record<string, string>;
	};
	let { title, intro, path, query, problems, rows = [], page = 1, more = false, problem, heading = 'page', back, scope = 'all', keep = {} }: Props = $props();

	const language = getLocale();
	const zone = timeZone(() => null);
	let typed = $derived(query);

	function at(change: { problems?: boolean; page?: number }): string {
		const search = new URLSearchParams(keep);
		if (query) search.set('query', query);
		if (change.problems ?? problems) search.set('problems', 'true');
		if (change.page && change.page > 1) search.set('page', String(change.page));
		return search.size > 0 ? `${path}?${search}` : path;
	}

	const nothing = $derived(
		query
			? { title: m.admin_logs_none_title(), body: m.admin_logs_none_body() }
			: problems
				? { title: m.admin_logs_calm_title(), body: m.admin_logs_calm_body() }
				: { title: m.admin_logs_empty_title(), body: m.admin_logs_empty_body() },
	);
</script>

{#if heading === 'page'}
	<PageHeader {title} {intro} {back} />
{/if}

{#snippet narrow()}
	<Button label={problems ? m.admin_logs_everything() : m.admin_logs_problems()} variant="secondary" href={at({ problems: !problems })} />
{/snippet}

{#if scope === 'project'}
	<div class="flex">{@render narrow()}</div>
{:else}
	<FilterBar label={m.admin_logs_search()} placeholder={m.admin_logs_search_placeholder()} bind:query={typed} submitLabel={m.admin_logs_search_submit()} keep={problems ? { ...keep, problems: 'true' } : keep} filters={narrow} />
{/if}

{#if problem}
	<LoadFailed title={m.admin_logs_failed()} {problem} />
{:else}
	{#if rows.length === 0}
		<EmptyState icon={FileText} title={nothing.title} body={nothing.body} />
	{:else}
		<ul aria-label={title} class="w-full overflow-hidden rounded-md border border-border bg-bg">
			{#each rows as row (row.id)}
				<li class="border-b border-border last:border-b-0">
					<details class="group">
						<summary class="flex min-h-11 cursor-pointer list-none items-start gap-3 px-4 py-3 -outline-offset-2 hover:bg-surface">
							<span aria-hidden="true" class="inline-flex h-5 items-center text-text-3 transition-transform group-open:rotate-90 motion-reduce:transition-none"><Icon icon={ChevronRight} size={14} /></span>
							<span class="flex min-w-0 flex-1 flex-col gap-1 sm:flex-row sm:items-start sm:gap-4">
								<span class="flex min-w-0 flex-1 flex-col gap-0.5">
									<span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
										<span class="min-w-0 text-ui font-medium break-words text-text">{row.title}</span>
										<Tag kind={row.state.kind} label={row.state.label} />
									</span>
									{#if row.about}<span class="text-caption break-words text-text-2">{row.about}</span>{/if}
								</span>
								<span class="flex shrink-0 items-center gap-3 font-mono text-label tabular-nums text-text-2 sm:h-5">
									{#if row.took}<span>{row.took}</span>{/if}
									<time datetime={row.at}>{dateTime(row.at, language, zone.value)}</time>
								</span>
							</span>
						</summary>
						<div class="flex flex-col gap-4 border-t border-border bg-surface p-4">
							{#each row.reasons as reason, index (index)}
								<div class="flex flex-col gap-1">
									<p class="text-caption text-text-2">{reason.title}</p>
									<p class="font-mono text-caption leading-normal break-words whitespace-pre-line text-text">{reason.text}</p>
								</div>
							{/each}
							<dl class="grid grid-cols-1 gap-x-6 gap-y-3 sm:grid-cols-2">
								{#each row.facts as fact (fact.label)}
									<div class="flex min-w-0 flex-col gap-0.5">
										<dt class="text-caption text-text-2">{fact.label}</dt>
										<dd class="text-caption break-all text-text">{fact.value}</dd>
									</div>
								{/each}
							</dl>
							{#if row.output}
								<div class="flex flex-col gap-1">
									<p class="text-caption text-text-2">{m.admin_logs_output()}</p>
									<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
									<pre tabindex="0" aria-label={m.admin_logs_output()} class="max-h-96 overflow-auto rounded-sm border border-border bg-bg p-3 font-mono text-caption leading-normal break-words whitespace-pre-wrap text-text">{row.output}</pre>
								</div>
							{/if}
						</div>
					</details>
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

<style>
	summary::-webkit-details-marker {
		display: none;
	}
</style>
