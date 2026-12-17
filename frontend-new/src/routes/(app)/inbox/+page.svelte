<script lang="ts">
	import { AlarmClock, AlarmClockPlus, ArrowRight, Calendar, Check, CheckCheck, ChevronDown, CircleCheck, Clock, Ellipsis, ExternalLink, Inbox, MessageSquare, PanelLeftOpen, Plus, Repeat, X } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { clock } from '$lib/clock';
	import { later } from '$lib/chat/later';
	import { clock as clockTime, dayKey } from '$lib/chat/dates';
	import { agenda, dayName, entryCaption, entryCrew, entryTag, entryTime, filterCounts, inboxEntries, inboxFeed, type Filter, type InboxEntry } from '$lib/inbox/feed';
	import { dueAt, localNow, parseReminder } from '$lib/inbox/quickReminder';
	import { QUICK_REMINDER, inboxAction } from '$lib/inbox/actions';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import type { MenuEntry, MenuItem } from '$lib/ds/overlays/MenuPanel.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import IconButton from '$lib/ds/actions/IconButton.svelte';
	import Menu from '$lib/ds/overlays/Menu.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import SectionLabel from '$lib/ds/status/SectionLabel.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import InboxHeading from '$lib/ds/inbox/InboxHeading.svelte';
	import InboxCard from '$lib/ds/inbox/InboxCard.svelte';
	import InboxRow from '$lib/ds/inbox/InboxRow.svelte';
	import NowLine from '$lib/ds/inbox/NowLine.svelte';
	import EarlierToggle from '$lib/ds/inbox/EarlierToggle.svelte';
	import QuickReminder from '$lib/ds/inbox/QuickReminder.svelte';
	import Agenda from '$lib/ds/inbox/Agenda.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import V4Button from '$lib/ui/primitives/Button.svelte';
	import V4Dialog from '$lib/ui/primitives/Dialog.svelte';
	import ChatWorkspaceShell from '../ChatWorkspaceShell.svelte';

	// The Inbox (App / Inbox BFoiZ): the feed (padded [24,32,20,32], its sections 18 apart) beside
	// the Coming up column (340, its left stroke), which goes under the feed on narrower screens.
	// The top bar (its Mark all read and New reminder) is the layout's. Cancelling a reminder or
	// scheduled work, and ticking one off before it's due, wait ten seconds for an undo, as deleting
	// a chat does; leaving the app sends them at once (the layout flushes them).
	// Left out (AGENTS.md §9): the pen's snooze on reminders still ahead (the backend's snooze moves
	// one to N minutes from now, which would bring it forward). How it reaches you links to Settings ›
	// Notifications, where every kind of notice has its push, email and Inbox switches.
	let { data } = $props();

	// On a phone the Inbox is its own screen (Flow / Mobile — Home, Inbox & You, steps 2 and 4: fpYK0,
	// C6vql9): the large title with Mark all read, what needs the person as cards, the day as a
	// timeline, and New reminder floating over the tab bar, opening the quick reminder in a sheet.
	const guess = () => data.phone;
	const phone = phoneView(guess());
	let drawerOpen = $state(false);
	let reminderOpen = $state(false);
	let rowSheet = $state<InboxEntry | null>(null);
	let markingRead = $state(false);

	async function markAllRead() {
		markingRead = true;
		const result = await inboxAction('readAll');
		markingRead = false;
		if (!result.ok) {
			if (result.message) toasts.show({ kind: 'error', title: m.inbox_action_failed(), detail: result.message });
			return;
		}
		await invalidate('app:shell');
		toasts.show({ kind: 'success', title: m.inbox_all_read() });
	}

	const time = clock();
	const language = getLocale();
	const zone = $derived(data.reminders.timezone);
	const key = (entry: InboxEntry) => `${entry.kind}:${entry.id}`;

	let filter = $state<Filter>('all');
	let expanded = $state(false);
	let leaving = $state<string[]>([]);
	let busy = $state<string>();

	const entries = $derived(inboxEntries(data.notifications, data.reminders).filter((entry) => !leaving.includes(key(entry))));
	const counts = $derived(filterCounts(entries, data.counts));
	const feed = $derived(inboxFeed(entries, filter, time.now, zone));
	const coming = $derived(agenda(entries, time.now, zone));
	const today = $derived(dayKey(time.now, zone));
	const more = $derived(data.shown < data.pages);
	const nothing = $derived(!feed.needs.length && !feed.today.length && !feed.later.length && !feed.earlier.length && !more);
	const phoneLater = $derived(filter === 'reminders' ? feed.later : filter === 'all' ? coming.filter((day) => day.day !== today) : []);
	const phoneNothing = $derived(nothing && phoneLater.length === 0);
	// What's still ahead today, for the phone's line when nothing needs the person (C6vql9).
	const laterToday = $derived(entries.filter((entry) => dayKey(new Date(entry.at), zone) === today && Date.parse(entry.at) > time.now.getTime() && !(entry.kind === 'reminder' && entry.status !== 'active')).length);
	const filters = $derived([
		{ value: 'all', label: m.inbox_filter_all(), count: counts.all },
		{ value: 'needs', label: m.inbox_filter_needs(), count: counts.needs },
		{ value: 'reminders', label: m.inbox_filter_reminders(), count: counts.reminders },
		{ value: 'updates', label: m.inbox_filter_updates(), count: counts.updates },
	]);
	const empty = $derived(
		{
			all: { icon: Inbox, title: m.inbox_empty_all_title(), body: m.inbox_empty_all_body() },
			needs: { icon: CircleCheck, title: m.inbox_empty_needs_title(), body: m.inbox_empty_needs_body() },
			reminders: { icon: AlarmClock, title: m.inbox_empty_reminders_title(), body: m.inbox_empty_reminders_body() },
			updates: { icon: Inbox, title: m.inbox_empty_updates_title(), body: m.inbox_empty_updates_body() },
		}[filter],
	);

	/** Runs an action on an entry; notifications change the sidebar's count, so the shell reloads. */
	async function run(entry: InboxEntry, name: string, fields: Record<string, string>, done?: string, keepalive = false): Promise<boolean> {
		busy = key(entry);
		const result = await inboxAction(name, fields, { keepalive });
		busy = undefined;
		if (!result.ok) {
			if (result.message) toasts.show({ kind: 'error', title: m.inbox_action_failed(), detail: result.message });
			return false;
		}
		if (done) toasts.show({ kind: 'success', title: done });
		await invalidate(entry.kind === 'notification' ? 'app:shell' : 'app:inbox');
		return true;
	}

	/** Takes it out of the list now and sends it in ten seconds, unless the person undoes it. */
	function withUndo(entry: InboxEntry, title: string, send: () => Promise<boolean>) {
		const id = key(entry);
		leaving = [...leaving, id];
		const back = () => (leaving = leaving.filter((one) => one !== id));
		later.schedule(id, () => void send().finally(back), 10_000);
		toasts.show({ kind: 'info', title, duration: 10_000, action: { label: m.action_undo(), onclick: () => later.undo(id) && back() } });
	}

	const inApp = (link: string | null): link is string => !!link && link.startsWith('/') && !link.startsWith('//');

	async function open(entry: Extract<InboxEntry, { kind: 'notification' }>) {
		if (!entry.read) await run(entry, 'read', { id: entry.id });
		if (inApp(entry.link)) await goto(entry.link);
	}

	const finish = (entry: InboxEntry) => run(entry, 'reminder', { id: entry.id, do: 'done' }, m.inbox_marked_done());
	const snooze = (entry: InboxEntry) => run(entry, 'reminder', { id: entry.id, do: 'snooze', minutes: '60' }, m.inbox_snoozed());
	const finishEarly = (entry: InboxEntry) => withUndo(entry, m.inbox_marked_done(), () => run(entry, 'reminder', { id: entry.id, do: 'done' }, undefined, true));

	function menu(entry: Extract<InboxEntry, { kind: 'reminder' | 'task' }>): MenuEntry[] {
		const chat = { label: m.inbox_open_chat(), icon: MessageSquare, onselect: () => void goto(`/chat/${entry.sessionId}`) };
		if (entry.kind === 'task') {
			return [chat, { label: m.inbox_cancel_task(), icon: X, danger: true, onselect: () => withUndo(entry, m.inbox_task_cancelled(), () => run(entry, 'cancelTask', { id: entry.id }, undefined, true)) }];
		}
		const cancel = () => withUndo(entry, m.inbox_reminder_cancelled(), () => run(entry, 'reminder', { id: entry.id, do: 'cancel' }, undefined, true));
		return [chat, { label: entry.repeat ? m.inbox_stop_reminder() : m.inbox_cancel_reminder(), icon: X, danger: true, onselect: cancel }];
	}

	// The quick reminder: read as it's typed, in the zone the backend reads it in.
	let line = $state('');
	let setting = $state(false);
	let failed = $state<{ line: string; message: string }>();
	const parsed = $derived(parseReminder(line, localNow(time.now, zone)));
	const quickError = $derived(failed?.line === line ? failed.message : undefined);
	const REPEATS = { daily: m.inbox_repeat_daily, weekly: m.inbox_repeat_weekly, monthly: m.inbox_repeat_monthly };
	const chips = $derived([
		...(parsed.date ? [{ icon: Calendar, label: dayName(parsed.date, language) }] : []),
		...(parsed.time ? [{ icon: Clock, label: parsed.time }] : []),
		...(parsed.repeat ? [{ icon: Repeat, label: REPEATS[parsed.repeat]() }] : []),
	]);
	const hint = $derived(setting ? m.inbox_quick_saving() : line.trim() && !parsed.time ? m.inbox_quick_needs_time() : m.inbox_quick_add());

	async function remind() {
		const reminder = parsed;
		const due = dueAt(reminder);
		if (!reminder.title) return void (failed = { line, message: m.inbox_remind_what() });
		if (!due) return void (failed = { line, message: m.inbox_remind_when() });
		setting = true;
		const result = await inboxAction('remind', { title: reminder.title, due_at: due, repeat: reminder.repeat ?? '' });
		setting = false;
		if (!result.ok) return void (failed = { line, message: result.message || m.inbox_action_failed() });
		line = '';
		reminderOpen = false;
		toasts.show({ kind: 'success', title: m.inbox_reminder_set({ when: `${dayName(reminder.date!, language)} · ${reminder.time}` }) });
		await invalidate('app:inbox');
	}

</script>

<svelte:head><title>{m.nav_inbox()} · {m.app_name()}</title></svelte:head>

{#snippet row(entry: InboxEntry)}
	{@const done = entry.kind === 'reminder' && (entry.status === 'done' || entry.status === 'cancelled')}
	{@const ahead = !done && Date.parse(entry.at) > time.now.getTime()}
	<InboxRow
		data-entry={entry.id}
		time={entryTime(entry, time.now, zone, language)}
		agent={entryCrew(entry)}
		title={entry.title}
		tag={entryTag(entry, language)}
		caption={entryCaption(entry, time.now) || undefined}
		upcoming={ahead}
		finished={done}
	>
		{#snippet tools()}
			{#if entry.kind === 'notification' && inApp(entry.link)}
				<IconButton icon={ExternalLink} label={m.inbox_open()} variant="ghost" iconSize={14} onclick={() => open(entry)} />
			{:else if entry.kind === 'task' || (entry.kind === 'reminder' && entry.status === 'active')}
				{#if entry.kind === 'reminder' && !entry.repeat}
					<IconButton icon={Check} label={m.inbox_mark_done()} variant="ghost" iconSize={14} disabled={busy === key(entry)} onclick={() => finishEarly(entry)} />
				{/if}
				<Menu items={menu(entry)} align="end">
					{#snippet trigger(props)}<IconButton icon={Ellipsis} label={m.inbox_more({ title: entry.title })} variant="ghost" iconSize={14} {...props} />{/snippet}
				</Menu>
			{/if}
		{/snippet}
	</InboxRow>
{/snippet}

{#snippet phoneRow(entry: InboxEntry)}
	{@const done = entry.kind === 'reminder' && (entry.status === 'done' || entry.status === 'cancelled')}
	{@const ahead = !done && Date.parse(entry.at) > time.now.getTime()}
	{@const muted = done || (!ahead && entry.kind === 'notification' && entry.read)}
	{@const stateText = entryCaption(entry, time.now)}
	<li class="mi-tl-row" data-muted={muted ? 'true' : undefined}>
		<span class="mi-tl-time">{entryTime(entry, time.now, zone, language)}</span>
		<span class="mi-tl-copy">
			<span class="mi-tl-title">{entry.title}</span>
			<span class="mi-tl-meta">
				<span>{entryTag(entry, language)}</span>
				{#if stateText}<span>· {stateText}</span>{/if}
			</span>
		</span>
		{#if entry.kind === 'notification' && inApp(entry.link)}
			<button type="button" aria-label={m.inbox_open()} class="mi-tl-act" onclick={() => open(entry)}>
				<Icon icon={ExternalLink} size={16} />
			</button>
		{:else if entry.kind === 'task' || (entry.kind === 'reminder' && entry.status === 'active')}
			<button type="button" aria-label={m.inbox_more({ title: entry.title })} class="mi-tl-act" onclick={() => (rowSheet = entry)}>
				<Icon icon={Ellipsis} size={16} />
			</button>
		{/if}
	</li>
{/snippet}

{#if phone.current}
	<ChatWorkspaceShell
		theme={data.theme}
		personName={data.person.name}
		recents={data.recents}
		unread={data.unread}
		usage={data.usage}
		crew={data.crew.rows}
		bind:drawerOpen
	>
		<div class="mi-root">
			<header class="mi-head">
				<button
					type="button"
					class="mi-glass"
					aria-label="Open navigation menu"
					onclick={() => (drawerOpen = true)}
				>
					<Icon icon={PanelLeftOpen} size={18} />
					{#if data.unread > 0}
						<span class="mi-dot" aria-label="{data.unread} unread"></span>
					{/if}
				</button>
				<h1 class="mi-title">{m.nav_inbox()}</h1>
				<div class="mi-head-acts">
					<button
						type="button"
						class="mi-glass"
						aria-label={m.inbox_mark_all_read()}
						disabled={data.notifications.every((one) => one.read) || markingRead}
						onclick={markAllRead}
					>
						<Icon icon={CheckCheck} size={18} />
					</button>
					<button
						type="button"
						class="mi-glass mi-glass-accent"
						aria-label={m.inbox_new_reminder()}
						onclick={() => (reminderOpen = true)}
					>
						<Icon icon={Plus} size={18} />
					</button>
				</div>
			</header>

			<div class="mi-scroll" data-nv-scroll>
				<p class="mi-sub">
					{counts.needs > 0 ? m.inbox_meta({ needs: counts.needs, coming: coming.reduce((sum, day) => sum + day.entries.length, 0) }) : m.phone_inbox_sub_clear({ coming: laterToday })}
				</p>

				<div class="mi-filters" role="tablist" aria-label={m.inbox_filter_label()}>
					{#each filters as opt (opt.value)}
						<button
							type="button"
							role="tab"
							aria-selected={filter === opt.value}
							class="mi-filter-pill"
							data-active={filter === opt.value}
							onclick={() => (filter = opt.value as Filter)}
						>
							<span>{opt.label}</span>
							{#if opt.count > 0}
								<span class="mi-filter-count">{opt.count}</span>
							{/if}
						</button>
					{/each}
				</div>

				{#if feed.needs.length}
					<section class="mi-sec">
						<div class="mi-sec-bar">
							<h2 class="mi-sec-head">{m.inbox_filter_needs()}</h2>
							<span class="mi-sec-num">{feed.needs.length}</span>
						</div>
						<div class="mi-cards">
							{#each feed.needs as entry (key(entry))}
								{@const caption = entryCaption(entry, time.now)}
								<article class="mi-card" aria-label={entry.title} data-unread={entry.kind === 'notification' ? 'true' : undefined}>
									<div class="mi-card-top">
										<Badge tone={entry.kind === 'notification' ? 'accent' : 'neutral'}>{entryTag(entry, language)}</Badge>
										<span class="mi-card-time">{entryTime(entry, time.now, zone, language)}</span>
									</div>
									<h3 class="mi-card-title">{entry.title}</h3>
									{#if caption}
										<p class="mi-card-body">{caption}</p>
									{/if}
									<div class="mi-card-acts">
										{#if entry.kind === 'notification'}
											{#if inApp(entry.link)}
												<V4Button variant="primary" size="sm" loading={busy === key(entry)} onclick={() => open(entry)}>
													{m.inbox_open()}
												</V4Button>
											{/if}
											<V4Button variant="secondary" size="sm" onclick={() => run(entry, 'read', { id: entry.id })}>
												{m.inbox_mark_read()}
											</V4Button>
										{:else}
											<V4Button variant="primary" size="sm" loading={busy === key(entry)} onclick={() => finish(entry)}>
												<Icon icon={Check} size={14} />
												<span>{m.inbox_done()}</span>
											</V4Button>
											<V4Button variant="secondary" size="sm" onclick={() => snooze(entry)}>
												<Icon icon={AlarmClockPlus} size={14} />
												<span>{m.inbox_snooze_hour()}</span>
											</V4Button>
										{/if}
									</div>
								</article>
							{/each}
						</div>
					</section>
				{:else if filter === 'all' && !phoneNothing}
					<div class="mi-clear-card">
						<span class="mi-clear-mascot" aria-hidden="true"><Mascot agent="kala" size={32} live /></span>
						<div class="mi-clear-copy">
							<p class="mi-clear-card-title">{m.inbox_empty_needs_title()}</p>
							<p class="mi-clear-card-body">{m.phone_inbox_clear_body()}</p>
						</div>
					</div>
				{/if}

				{#if feed.today.length}
					<section class="mi-sec">
						<div class="mi-sec-bar">
							<h2 class="mi-sec-head">{m.inbox_today({ date: dayName(today, language) })}</h2>
						</div>
						<ul class="mi-tl-list">
							{#each feed.today as entry (key(entry))}{@render phoneRow(entry)}{/each}
						</ul>
					</section>
				{/if}

				{#each phoneLater as day (day.day)}
					<section class="mi-sec">
						<div class="mi-sec-bar">
							<h2 class="mi-sec-head">{dayName(day.day, language)}</h2>
						</div>
						<ul class="mi-tl-list">
							{#each day.entries as entry (key(entry))}{@render phoneRow(entry)}{/each}
						</ul>
					</section>
				{/each}

				{#if feed.earlier.length || more}
					<section class="mi-sec">
						<button
							type="button"
							class="mi-earlier-btn"
							aria-expanded={expanded}
							onclick={() => (expanded = !expanded)}
						>
							<span>{m.inbox_earlier()}</span>
							{#if feed.earlier.length}
								<span class="mi-sec-num">{feed.earlier.length}</span>
							{/if}
							<span class="mi-earlier-ic" data-open={expanded ? 'true' : undefined}>
								<Icon icon={ChevronDown} size={15} />
							</span>
						</button>
						{#if expanded}
							{#if feed.earlier.length}
								<ul class="mi-tl-list">
									{#each feed.earlier as entry (key(entry))}{@render phoneRow(entry)}{/each}
								</ul>
							{/if}
							{#if more}
								<div class="mi-more-wrap">
									<V4Button variant="ghost" size="sm" onclick={() => goto(`?shown=${data.shown + 1}`, { noScroll: true, keepFocus: true })}>
										{m.inbox_show_older()}
									</V4Button>
								</div>
							{/if}
						{/if}
					</section>
				{/if}

				{#if phoneNothing}
					<div class="mi-clear">
						<Mascot agent="kala" size={32} live />
						<p class="mi-clear-title">{empty.title}</p>
						<p class="mi-clear-body">{empty.body}</p>
					</div>
				{/if}
			</div>
		</div>

		<V4Dialog open={reminderOpen} title={m.inbox_new_reminder()} size="sm" onclose={() => (reminderOpen = false)}>
			<form
				class="mi-rem-form"
				onsubmit={(event) => {
					event.preventDefault();
					void remind();
				}}
			>
				<label class="mi-rem-label" for={QUICK_REMINDER}>{m.inbox_quick()}</label>
				<input
					id={QUICK_REMINDER}
					bind:value={line}
					type="text"
					placeholder={m.inbox_quick_placeholder()}
					class="mi-rem-input outline-none"
				/>
				{#if chips.length > 0}
					<div class="mi-rem-chips">
						{#each chips as chip (chip.label)}
							<span class="mi-rem-chip">
								<Icon icon={chip.icon} size={12} />
								<span>{chip.label}</span>
							</span>
						{/each}
					</div>
				{/if}
				{#if quickError}
					<p class="mi-rem-err" role="alert">{quickError}</p>
				{:else}
					<p class="mi-rem-hint">{hint}</p>
				{/if}
				<V4Button type="submit" variant="primary" loading={setting} disabled={!line.trim()}>
					{m.inbox_new_reminder()}
				</V4Button>
			</form>
		</V4Dialog>

		{#if rowSheet && rowSheet.kind !== 'notification'}
			{@const entry = rowSheet}
			<V4Dialog open title={entry.title} onclose={() => (rowSheet = null)}>
				<div class="mi-sheet-list">
					{#if entry.kind === 'reminder' && !entry.repeat}
						<button
							type="button"
							class="mi-sheet-row"
							onclick={() => {
								const chosen = entry;
								rowSheet = null;
								finishEarly(chosen);
							}}
						>
							<span class="mi-sheet-ic"><Icon icon={Check} size={18} /></span>
							<span class="mi-sheet-label">{m.inbox_mark_done()}</span>
						</button>
					{/if}
					{#each menu(entry).filter((item): item is MenuItem => typeof item === 'object' && 'label' in item) as item (item.label)}
						<button
							type="button"
							class="mi-sheet-row"
							data-danger={item.danger ? 'true' : undefined}
							onclick={() => {
								const act = item.onselect;
								rowSheet = null;
								act?.();
							}}
						>
							<span class="mi-sheet-ic"><Icon icon={item.icon ?? MessageSquare} size={18} /></span>
							<span class="mi-sheet-label">{item.label}</span>
						</button>
					{/each}
				</div>
			</V4Dialog>
		{/if}
	</ChatWorkspaceShell>
{:else}
<div class="flex h-full flex-col overflow-y-auto xl:flex-row xl:overflow-hidden">
	<div class="flex min-w-0 flex-1 flex-col gap-4.5 px-4 pt-6 pb-5 lg:px-8 xl:overflow-y-auto">
		<header class="flex flex-wrap items-end gap-x-6 gap-y-3">
			<div class="flex min-w-0 flex-1 basis-80 flex-col gap-1.5">
				<h1 class="text-display font-medium tracking-display text-text">{m.nav_inbox()}</h1>
				<p class="text-body text-text-2">{m.inbox_intro()}</p>
			</div>
			<!-- On the header's bottom line, as drawn (Segmented keeps itself to the start otherwise). -->
			<div class="shrink-0"><Segmented label={m.inbox_filter_label()} options={filters} value={filter} onchange={(value) => (filter = value as Filter)} /></div>
		</header>

		{#if feed.needs.length}
			<section>
				<InboxHeading label={m.inbox_filter_needs()} count={feed.needs.length} />
				<div class="flex flex-col gap-2.5">
					{#each feed.needs as entry (key(entry))}
						<InboxCard
							time={entryTime(entry, time.now, zone, language)}
							agent={entryCrew(entry)}
							title={entry.title}
							tag={entryTag(entry, language)}
							caption={entryCaption(entry, time.now) || undefined}
							unread={entry.kind === 'notification'}
						>
							{#snippet actions()}
								{#if entry.kind === 'notification'}
									{#if inApp(entry.link)}<Button label={m.inbox_open()} variant="inverse" iconEnd={ArrowRight} loading={busy === key(entry)} onclick={() => open(entry)} />{/if}
									<Button label={m.inbox_mark_read()} variant="ghost" iconStart={Check} disabled={busy === key(entry)} onclick={() => run(entry, 'read', { id: entry.id })} />
								{:else}
									<Button label={m.inbox_done()} variant="inverse" iconStart={Check} loading={busy === key(entry)} onclick={() => finish(entry)} />
									<Button label={m.inbox_snooze_hour()} variant="ghost" iconStart={AlarmClockPlus} disabled={busy === key(entry)} onclick={() => snooze(entry)} />
								{/if}
							{/snippet}
						</InboxCard>
					{/each}
				</div>
			</section>
		{/if}

		{#if feed.today.length}
			<section>
				<InboxHeading label={m.inbox_today({ date: dayName(today, language) })} />
				<ul class="flex flex-col border-t border-border">
					{#each feed.today as entry, index (key(entry))}
						{#if index === feed.nowAt}<li><NowLine time={clockTime(time.now, zone)} label={m.inbox_now()} /></li>{/if}
						{@render row(entry)}
					{/each}
					{#if feed.nowAt === feed.today.length}<li><NowLine time={clockTime(time.now, zone)} label={m.inbox_now()} /></li>{/if}
				</ul>
			</section>
		{/if}

		{#each feed.later as day (day.day)}
			<section>
				<InboxHeading label={dayName(day.day, language)} />
				<ul class="flex flex-col border-t border-border">
					{#each day.entries as entry (key(entry))}{@render row(entry)}{/each}
				</ul>
			</section>
		{/each}

		{#if feed.earlier.length || more}
			<section class="flex flex-col gap-2">
				<EarlierToggle label={m.inbox_earlier()} count={feed.earlier.length} bind:expanded />
				{#if expanded}
					{#if feed.earlier.length}
						<ul class="flex flex-col border-t border-border">
							{#each feed.earlier as entry (key(entry))}{@render row(entry)}{/each}
						</ul>
					{/if}
					{#if more}
						<span><Button label={m.inbox_show_older()} variant="ghost" onclick={() => goto(`?shown=${data.shown + 1}`, { noScroll: true, keepFocus: true })} /></span>
					{/if}
				{/if}
			</section>
		{/if}

		{#if nothing}<EmptyState icon={empty.icon} title={empty.title} body={empty.body} />{/if}
	</div>

	<aside class="flex shrink-0 flex-col border-t border-border bg-bg xl:w-85 xl:overflow-y-auto xl:border-t-0 xl:border-l">
		<div class="border-b border-border px-4 pt-4 pb-3.75 xl:pr-5 xl:pl-4.75">
			<QuickReminder id={QUICK_REMINDER} label={m.inbox_quick()} placeholder={m.inbox_quick_placeholder()} bind:value={line} {chips} {hint} error={quickError} busy={setting} onsubmit={remind} />
		</div>
		<div class="border-b border-border px-4 pt-4 pb-3.75 xl:pr-5 xl:pl-4.75">
			<Agenda
				label={m.inbox_next_days()}
				count={coming.reduce((sum, day) => sum + day.entries.length, 0)}
				empty={m.inbox_agenda_empty()}
				days={coming.map((day) => ({
					label: day.day === today ? m.inbox_agenda_today() : dayName(day.day, language, false),
					today: day.day === today,
					items: day.entries.map((entry) => ({ agent: entryCrew(entry), title: entry.title, time: clockTime(entry.at, zone) })),
				}))}
			/>
		</div>
		<section class="flex flex-col gap-3 px-4 py-4 xl:pr-5 xl:pl-4.75">
			<SectionLabel label={m.inbox_delivery()} />
			<p class="text-caption text-text-3">{m.general_notifications_manage()}</p>
			<a href="/settings/notifications" class="self-start rounded-xs text-ui font-medium text-text outline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-focus">{m.settings_notifications()}</a>
		</section>
	</aside>
</div>
{/if}

<style>
	.mi-root {
		position: relative;
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.mi-head {
		position: absolute;
		top: 0;
		inset-inline: 0;
		z-index: 20;
		display: grid;
		grid-template-columns: 1fr auto 1fr;
		align-items: center;
		gap: 8px;
		padding: calc(10px + env(safe-area-inset-top, 0px)) 14px 14px;
		background: linear-gradient(
			to bottom,
			var(--nv-bg) 55%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		pointer-events: none;
	}

	.mi-head > * {
		pointer-events: auto;
	}

	.mi-head > :first-child {
		justify-self: start;
	}

	.mi-title {
		margin: 0;
		justify-self: center;
		font-size: 16px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.mi-head-acts {
		justify-self: end;
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.mi-glass {
		position: relative;
		width: 42px;
		height: 42px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		box-shadow: var(--nv-shadow-sm);
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, opacity var(--nv-dur-fast) ease;
	}

	.mi-glass:disabled {
		opacity: 0.4;
		cursor: default;
	}

	.mi-glass:active:not(:disabled) {
		transform: scale(0.94);
	}

	.mi-glass-accent {
		background: var(--nv-accent);
		border-color: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.mi-dot {
		position: absolute;
		top: 7px;
		right: 7px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 2px var(--nv-surface);
	}

	.mi-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior-y: contain;
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: calc(68px + env(safe-area-inset-top, 0px)) 14px calc(28px + env(safe-area-inset-bottom, 0px));
	}

	.mi-sub {
		margin: 0;
		padding: 0 2px;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.mi-filters {
		display: flex;
		align-items: center;
		gap: 6px;
		overflow-x: auto;
		overscroll-behavior-x: contain;
		scroll-snap-type: x proximity;
		scrollbar-width: none;
		padding-bottom: 2px;
	}

	.mi-filters::-webkit-scrollbar {
		display: none;
	}

	.mi-filter-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
		min-height: 34px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		scroll-snap-align: start;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
	}

	.mi-filter-pill[data-active='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: 600;
	}

	.mi-filter-count {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mi-sec {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.mi-sec-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 2px 4px 0;
	}

	.mi-sec-head {
		margin: 0;
		font-size: 12px;
		font-weight: 600;
		letter-spacing: 0.01em;
		color: var(--nv-text-3);
	}

	.mi-sec-num {
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mi-cards {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mi-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 14px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mi-card[data-unread='true'] {
		border-color: color-mix(in oklab, var(--nv-accent) 36%, var(--nv-border));
	}

	.mi-card-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.mi-card-time {
		font-size: 12px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mi-card-title {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		line-height: 1.35;
		color: var(--nv-text);
	}

	.mi-card-body {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.mi-card-acts {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 2px;
	}

	.mi-tl-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.mi-tl-row {
		display: flex;
		align-items: center;
		gap: 12px;
		min-height: 56px;
		padding: 10px 10px 10px 14px;
	}

	.mi-tl-row + .mi-tl-row {
		border-top: 1px solid var(--nv-border);
	}

	.mi-tl-row[data-muted='true'] {
		opacity: 0.6;
	}

	.mi-tl-time {
		width: 48px;
		flex-shrink: 0;
		font-family: var(--nv-font-mono);
		font-size: 12px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mi-tl-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mi-tl-title {
		font-size: 14.5px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mi-tl-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 5px;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.mi-tl-act {
		width: 40px;
		height: 40px;
		border-radius: 999px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		cursor: pointer;
	}

	.mi-earlier-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		align-self: flex-start;
		min-height: 36px;
		padding: 0 10px;
		border: 1px solid var(--nv-border);
		border-radius: 999px;
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.mi-earlier-ic {
		display: inline-flex;
		transition: transform var(--nv-dur-fast) ease;
	}

	.mi-earlier-ic[data-open='true'] {
		transform: rotate(180deg);
	}

	.mi-more-wrap {
		display: flex;
		justify-content: center;
	}

	.mi-clear-card {
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 14px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mi-clear-mascot {
		display: inline-flex;
		flex-shrink: 0;
		margin-top: 2px;
	}

	.mi-clear-copy {
		display: flex;
		flex-direction: column;
		gap: 3px;
		min-width: 0;
	}

	.mi-clear-card-title {
		margin: 0;
		font-size: 14.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mi-clear-card-body {
		margin: 0;
		font-size: 13px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.mi-clear {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		gap: 8px;
		padding: 40px 20px;
	}

	.mi-clear-title {
		margin: 4px 0 0;
		font-size: 16px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mi-clear-body {
		margin: 0;
		max-width: 280px;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.mi-rem-form {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mi-rem-form :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mi-rem-label {
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.mi-rem-input {
		width: 100%;
		height: 46px;
		padding: 0 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 16px;
	}

	.mi-rem-input:focus {
		border-color: var(--nv-accent);
	}

	.mi-rem-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
	}

	.mi-rem-chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		padding: 4px 9px;
		border-radius: 999px;
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 500;
	}

	.mi-rem-hint {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.mi-rem-err {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-danger);
	}

	.mi-sheet-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.mi-sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 48px;
		padding: 10px 12px;
		border: 0;
		border-radius: 12px;
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
	}

	.mi-sheet-row:active {
		background: var(--nv-surface-2);
	}

	.mi-sheet-row[data-danger='true'] {
		color: var(--nv-danger);
	}

	.mi-sheet-row[data-danger='true'] .mi-sheet-ic,
	.mi-sheet-row[data-danger='true'] .mi-sheet-label {
		color: var(--nv-danger);
	}

	.mi-sheet-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.mi-sheet-label {
		font-size: 15px;
		font-weight: 500;
		color: var(--nv-text);
	}

	@media (max-width: 359px) {
		.mi-glass {
			width: 38px;
			height: 38px;
		}
	}
</style>
