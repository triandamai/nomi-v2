<script lang="ts">
	import { ChevronDown } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { clock } from '$lib/clock';
	import {
		approvalFields,
		approvalFrom,
		dueLabel,
		entryCrew,
		entryDetail,
		entryTime,
		entryTitle,
		fieldLabel,
		filterCounts,
		inboxEntries,
		inboxFeed,
		isRequest,
		noticesOf,
		type ApprovalEntry,
		type Filter,
		type InboxEntry,
		type InviteEntry,
		type MoveEntry,
		type PublishEntry,
		type RequestEntry,
		type UpdateGroup,
	} from '$lib/inbox/feed';
	import { inboxAction } from '$lib/inbox/actions';
	import { initials } from '$lib/projects/peers';
	import { toasts } from '$lib/toasts';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import InboxRow from '$lib/ui/blocks/InboxRow.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import FilterPills from './FilterPills.svelte';
	import InboxEmpty from './InboxEmpty.svelte';
	import PageFrame from '../PageFrame.svelte';

	let { data } = $props();

	const UNDO_MS = 10_000;

	const time = clock();
	const language = getLocale();

	let filter = $state<Filter>('all');
	let earlierOpen = $state(false);
	let opened = $state<string[]>([]);
	let busy = $state<string>();
	let markingRead = $state(false);
	let retrying = $state(false);
	let confirming = $state<MoveEntry | PublishEntry>();

	const key = (entry: InboxEntry) => `${entry.kind}:${entry.id}`;
	const inbox = $derived(data.inbox);
	const zone = $derived(data.timeZone ?? undefined);
	const notifications = $derived(inbox?.notifications ?? []);
	const entries = $derived(inboxEntries(notifications, inbox?.requests ?? null));
	const counts = $derived(filterCounts(entries, inbox?.counts ?? { all: 0, unread: 0 }, notifications, inbox?.requests ?? null));
	const feed = $derived(inboxFeed(entries, filter, time.now));
	const more = $derived(filter !== 'needs' && !!inbox && inbox.shown < inbox.pages);
	const nothing = $derived(!feed.needs.length && !feed.updates.length && !feed.earlier.length && !more);
	const filters = $derived<{ value: Filter; label: string; count: number }[]>([
		{ value: 'all', label: m.inbox_filter_all(), count: counts.all },
		{ value: 'needs', label: m.inbox_filter_needs(), count: counts.needs },
		{ value: 'unread', label: m.inbox_filter_unread(), count: counts.unread },
	]);

	const personInitials = (entry: InboxEntry) => (entry.kind === 'publish' || entry.kind === 'invite' || entry.kind === 'move' ? initials(entry.who) : undefined);
	const isOpen = (id: string) => opened.includes(id);
	const toggle = (id: string) => (opened = isOpen(id) ? opened.filter((one) => one !== id) : [...opened, id]);

	const couldnt = (detail: string) => detail && toasts.show({ kind: 'error', title: detail });

	async function retry() {
		retrying = true;
		await invalidate('app:inbox');
		retrying = false;
	}

	async function send(entry: InboxEntry, name: string, fields: Record<string, string>, keepalive = false): Promise<boolean> {
		busy = key(entry);
		const result = await inboxAction(name, fields, { keepalive });
		busy = undefined;
		if (!result.ok) couldnt(result.message);
		await invalidate('app:shell');
		return result.ok;
	}

	async function answer(entry: RequestEntry, name: string, fields: Record<string, string>): Promise<boolean> {
		return send(entry, name, { id: entry.id, notices: noticesOf(entry, notifications).join(','), ...fields });
	}

	async function join(entry: InviteEntry) {
		if (!(await answer(entry, 'invite', { do: 'accept' }))) return;
		toasts.show({
			kind: 'success',
			title: m.inbox_joined({ place: entry.project?.name ?? entry.org }),
			detail: entry.project ? m.inbox_joined_project_detail() : m.inbox_joined_detail(),
			action: { label: m.inbox_open(), onclick: () => void goto(entry.project ? `/projects/${entry.project.id}` : '/projects') },
		});
	}

	async function approve(entry: ApprovalEntry) {
		if (await answer(entry, 'approval', { session: entry.sessionId, do: 'approve' })) toasts.show({ kind: 'success', title: m.inbox_approved({ name: approvalFrom(entry) }) });
	}

	async function deny(entry: ApprovalEntry) {
		if (!(await answer(entry, 'approval', { session: entry.sessionId, do: 'deny' }))) return;
		toasts.show({
			kind: 'info',
			title: m.inbox_approval_declined({ name: approvalFrom(entry) }),
			duration: UNDO_MS,
			action: { label: m.action_undo(), onclick: () => void undoDeny(entry) },
		});
	}

	async function undoDeny(entry: ApprovalEntry) {
		if (await answer(entry, 'approval', { session: entry.sessionId, do: 'undo' })) toasts.show({ kind: 'info', title: m.inbox_approval_undone({ name: approvalFrom(entry) }) });
	}

	async function decline(entry: InviteEntry | MoveEntry | PublishEntry) {
		const project = entry.kind === 'publish' ? { project: entry.projectId } : undefined;
		if (!(await answer(entry, entry.kind, { do: 'decline', ...project }))) return;
		const said = {
			invite: () => m.inbox_invite_declined(),
			move: () => m.inbox_move_declined(entry as MoveEntry),
			publish: () => m.inbox_publish_declined(entry as PublishEntry),
		};
		toasts.show({ kind: 'info', title: said[entry.kind]() });
	}

	async function confirm(entry: MoveEntry | PublishEntry) {
		confirming = undefined;
		if (entry.kind === 'move') {
			if (await answer(entry, 'move', { do: 'approve' })) toasts.show({ kind: 'success', title: m.inbox_moved(entry) });
			return;
		}
		if (await answer(entry, 'publish', { project: entry.projectId, do: 'approve' })) toasts.show({ kind: 'success', title: m.inbox_publishing(entry) });
	}

	const inApp = (link: string | null): link is string => !!link && link.startsWith('/') && !link.startsWith('//');
	const markRead = (group: UpdateGroup) => send(group.latest, 'read', { id: group.unread.join(',') });

	async function openUpdate(group: UpdateGroup) {
		if (group.unread.length) await markRead(group);
		if (inApp(group.latest.link)) await goto(group.latest.link);
	}

	async function markAllRead() {
		markingRead = true;
		const result = await inboxAction('readAll');
		markingRead = false;
		if (!result.ok) return void couldnt(result.message);
		await invalidate('app:shell');
		toasts.show({ kind: 'success', title: m.inbox_all_read() });
	}
</script>

<svelte:head><title>{m.nav_inbox()} · {m.app_name()}</title></svelte:head>

{#snippet requestActions(entry: InboxEntry)}
	{@const working = busy === key(entry)}
	{#if entry.kind === 'approval'}
		{#if approvalFields(entry.input).length}
			<Button variant="ghost" size="sm" onclick={() => toggle(key(entry))}>{m.inbox_details()}</Button>
		{:else}
			<Button variant="ghost" size="sm" href="/chat/{entry.sessionId}">{m.inbox_open_chat()}</Button>
		{/if}
		<Button size="sm" disabled={working} onclick={() => deny(entry)}>{m.inbox_decline()}</Button>
		<Button variant="primary" size="sm" loading={working} onclick={() => approve(entry)}>{m.approval_approve()}</Button>
	{:else if entry.kind === 'invite'}
		<Button size="sm" disabled={working} onclick={() => decline(entry)}>{m.inbox_decline()}</Button>
		<Button variant="primary" size="sm" loading={working} onclick={() => join(entry)}>{m.inbox_join()}</Button>
	{:else if entry.kind === 'move'}
		<Button size="sm" disabled={working} onclick={() => decline(entry)}>{m.inbox_decline()}</Button>
		<Button variant="primary" size="sm" loading={working} onclick={() => (confirming = entry)}>{m.inbox_accept()}</Button>
	{:else if entry.kind === 'publish'}
		<Button size="sm" disabled={working} onclick={() => decline(entry)}>{m.inbox_decline()}</Button>
		<Button variant="primary" size="sm" loading={working} onclick={() => (confirming = entry)}>{m.inbox_publish_yes()}</Button>
	{/if}
{/snippet}

{#snippet needsRow(entry: InboxEntry)}
	{#snippet actions()}{@render requestActions(entry)}{/snippet}
	{#snippet approvalDetails()}
		{#if entry.kind === 'approval'}
			<dl class="ix-fields">
				{#each approvalFields(entry.input) as field (field.key)}
					<div class="ix-field">
						<dt>{fieldLabel(field.key)}</dt>
						<dd>{field.value}</dd>
					</div>
				{/each}
			</dl>
			<Button variant="ghost" size="sm" href="/chat/{entry.sessionId}">{m.inbox_open_chat()}</Button>
		{/if}
	{/snippet}
	<InboxRow
		title={entryTitle(entry)}
		detail={entryDetail(entry, language)}
		time={entryTime(entry, time.now, zone, language)}
		agent={entryCrew(entry)}
		initials={personInitials(entry)}
		busy={busy === key(entry)}
		{actions}
		children={isRequest(entry) && isOpen(key(entry)) ? approvalDetails : undefined}
	/>
{/snippet}

{#snippet updateRow(group: UpdateGroup)}
	{@const entry = group.latest}
	{#snippet repeats()}
		<button type="button" class="ix-more" aria-expanded={isOpen(key(entry))} onclick={() => toggle(key(entry))}>
			<span>{m.inbox_repeats_more({ count: group.repeats.length })}</span>
			<span class="ix-chevron" data-open={isOpen(key(entry))}><Icon icon={ChevronDown} size={14} /></span>
		</button>
		{#if isOpen(key(entry))}
			<ul class="ix-repeats">
				{#each group.repeats as repeat (repeat.id)}<li>{dueLabel(repeat, time.now, zone, language)}</li>{/each}
			</ul>
		{/if}
	{/snippet}
	<InboxRow
		title={entry.title}
		detail={entryDetail(entry, language)}
		time={entryTime(entry, time.now, zone, language)}
		agent={entryCrew(entry)}
		unread={group.unread.length > 0}
		busy={busy === key(entry)}
		markReadLabel={m.inbox_mark_read()}
		onOpen={inApp(entry.link) ? () => void openUpdate(group) : undefined}
		onMarkRead={() => void markRead(group)}
		children={group.repeats.length ? repeats : undefined}
	/>
{/snippet}

{#snippet showOlder()}
	<div class="ix-older">
		<Button variant="ghost" size="sm" onclick={() => goto(`?shown=${(inbox?.shown ?? 1) + 1}`, { noScroll: true, keepFocus: true })}>{m.inbox_show_older()}</Button>
	</div>
{/snippet}

{#snippet loadingRows()}
	<div class="ix-list" role="status" aria-label={m.inbox_loading()}>
		{#each [58, 44, 66, 50, 38] as width (width)}
			<div class="ix-skeleton">
				<Skeleton shape="circle" height="24px" />
				<div class="ix-skeleton-copy">
					<Skeleton width="{width}%" height="14px" />
					<Skeleton width="{width - 16}%" height="12px" />
				</div>
			</div>
		{/each}
	</div>
{/snippet}

{#snippet headActs()}
	<button type="button" class="ws-btn" disabled={counts.unread === 0 || markingRead} onclick={markAllRead}>{m.inbox_mark_all_read()}</button>
{/snippet}

<PageFrame {data} title={m.nav_inbox()} acts={headActs}>
	{#if !inbox}
		{#if retrying}
			{@render loadingRows()}
		{:else}
			<StateBanner kind="error" title={m.inbox_error_title()} detail={m.inbox_error_body()} actionLabel={m.action_retry()} onAction={retry} />
		{/if}
	{:else}
		<FilterPills label={m.inbox_filter_label()} options={filters} value={filter} onchange={(next) => (filter = next)} />

		{#if !inbox.requests}
			<StateBanner kind="error" title={m.inbox_requests_failed()} actionLabel={m.action_retry()} onAction={retry} />
		{/if}

		{#if feed.needs.length}
			<section class="ix-section">
				<h2 class:sr-only={filter === 'needs'}>{m.inbox_filter_needs()}</h2>
				<ul class="ix-list">
					{#each feed.needs as entry (key(entry))}<li data-entry={entry.id}>{@render needsRow(entry)}</li>{/each}
				</ul>
			</section>
		{/if}

		{#if feed.updates.length}
			<section class="ix-section">
				<h2 class:sr-only={filter === 'unread'}>{m.inbox_section_updates()}</h2>
				<ul class="ix-list">
					{#each feed.updates as group (group.latest.id)}<li data-entry={group.latest.id}>{@render updateRow(group)}</li>{/each}
				</ul>
			</section>
		{/if}

		{#if filter === 'all' && (feed.earlier.length || more)}
			<section class="ix-section">
				<h2>
					<button type="button" class="ix-more" aria-expanded={earlierOpen} onclick={() => (earlierOpen = !earlierOpen)}>
						<span>{m.inbox_earlier()}</span>
						{#if feed.earlier.length}<span class="ix-count">{feed.earlier.length}</span>{/if}
						<span class="ix-chevron" data-open={earlierOpen}><Icon icon={ChevronDown} size={14} /></span>
					</button>
				</h2>
				{#if earlierOpen}
					{#if feed.earlier.length}
						<ul class="ix-list">
							{#each feed.earlier as entry (key(entry))}<li data-entry={entry.id}>{@render updateRow({ latest: entry, repeats: [], unread: [] })}</li>{/each}
						</ul>
					{/if}
					{#if more}{@render showOlder()}{/if}
				{/if}
			</section>
		{:else if more}
			{@render showOlder()}
		{/if}

		{#if nothing}
			<InboxEmpty title={filter === 'all' ? m.inbox_clear_title() : filter === 'needs' ? m.inbox_empty_needs_title() : m.inbox_empty_unread_title()}>
				{#if filter !== 'all'}
					<Button size="sm" onclick={() => (filter = 'all')}>{m.inbox_show_everything()}</Button>
				{/if}
			</InboxEmpty>
		{/if}
	{/if}

	{#if confirming}
		{@const entry = confirming}
		<Dialog open title={entry.kind === 'move' ? m.inbox_move_confirm_title(entry) : m.inbox_publish_confirm_title(entry)} size="sm" onclose={() => (confirming = undefined)}>
			<p class="ix-confirm">{entry.kind === 'move' ? m.inbox_move_confirm_body() : m.inbox_publish_confirm_body(entry)}</p>
			{#snippet footer()}
				<div class="ix-dialog-acts">
					<Button onclick={() => (confirming = undefined)}>{m.action_cancel()}</Button>
					<Button variant="primary" onclick={() => void confirm(entry)}>{entry.kind === 'move' ? m.inbox_move_confirm() : m.inbox_publish_yes()}</Button>
				</div>
			{/snippet}
		</Dialog>
	{/if}
</PageFrame>

<style>
	.ws-btn {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		height: 34px;
		padding: 0 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ws-btn:disabled {
		color: var(--nv-text-3);
		cursor: default;
	}

	.ix-count {
		font-size: 11.5px;
		opacity: 0.78;
		font-variant-numeric: tabular-nums;
	}

	.ix-section {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ix-section h2 {
		margin: 0;
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text-2);
	}

	.ix-list {
		margin: 0;
		padding: 0;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
		list-style: none;
	}

	.ix-list > li {
		position: relative;
	}

	.ix-list > li:last-child :global(.ir) {
		border-end-start-radius: calc(var(--nv-r-lg) - 1px);
		border-end-end-radius: calc(var(--nv-r-lg) - 1px);
	}

	.ix-list > li:first-child :global(.ir) {
		border-start-start-radius: calc(var(--nv-r-lg) - 1px);
		border-start-end-radius: calc(var(--nv-r-lg) - 1px);
	}

	.ix-list > li + li,
	.ix-skeleton + .ix-skeleton {
		border-top: 1px solid var(--nv-border);
	}

	.ix-more {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-height: 24px;
		padding: 0;
		border: 0;
		background: none;
		color: var(--nv-text-2);
		font: inherit;
		font-size: var(--nv-text-control);
		cursor: pointer;
	}

	.ix-more::before {
		content: '';
		position: absolute;
		inset: -10px;
	}

	.ix-chevron {
		display: inline-flex;
		transition: transform var(--nv-dur-fast) ease;
	}

	.ix-chevron[data-open='true'] {
		transform: rotate(180deg);
	}

	.ix-repeats {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin: 8px 0 0;
		padding: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		list-style: none;
	}

	.ix-fields {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 0 0 8px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		background: var(--nv-surface-2);
	}

	.ix-field {
		display: grid;
		grid-template-columns: 96px minmax(0, 1fr);
		gap: 12px;
		font-size: var(--nv-text-control);
		line-height: 1.45;
	}

	.ix-field dt {
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.ix-field dd {
		max-height: 240px;
		margin: 0;
		overflow-y: auto;
		color: var(--nv-text);
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.ix-older {
		display: flex;
		justify-content: center;
	}

	.ix-skeleton {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 68px;
		padding: 12px 16px;
	}

	.ix-skeleton-copy {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 8px;
	}

	.ix-confirm {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ix-dialog-acts {
		display: flex;
		width: 100%;
		justify-content: flex-end;
		gap: 8px;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-btn:hover:not(:disabled) {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}

		.ix-more:hover {
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px) {
		.ix-field {
			grid-template-columns: minmax(0, 1fr);
			gap: 4px;
		}

		.ix-dialog-acts {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.ix-dialog-acts :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
