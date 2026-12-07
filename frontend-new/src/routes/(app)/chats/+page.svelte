<script lang="ts">
	import { ChevronDown, FolderCheck, FolderInput, MessageSquare, Pencil, Pin, PinOff, SearchX, SquarePen, Trash2 } from '@lucide/svelte';
	import { goto, invalidate } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { chatList, isWorking, type ChatListFilter, type ChatListRow as Row } from '$lib/chat/chatList';
	import { clock as timeOf } from '$lib/chat/dates';
	import { clock } from '$lib/clock';
	import { callJson } from '$lib/chat/client';
	import { chatHeader } from '$lib/chat/header.svelte';
	import { later } from '$lib/chat/later';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import type { MenuEntry } from '$lib/ds/overlays/MenuPanel.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Search from '$lib/ds/inputs/Search.svelte';
	import Segmented from '$lib/ds/inputs/Segmented.svelte';
	import PhoneSearch from '$lib/ds/inputs/PhoneSearch.svelte';
	import EmptyState from '$lib/ds/lists/EmptyState.svelte';
	import ProjectEmpty from '$lib/ds/projects/ProjectEmpty.svelte';
	import LoadError from '$lib/ds/projects/LoadError.svelte';
	import ChatListRow from '$lib/ds/thread/ChatListRow.svelte';
	import PhoneChatRow from '$lib/ds/thread/PhoneChatRow.svelte';
	import MoveDialog from '$lib/ds/chat/MoveDialog.svelte';
	import LargeTitle from '$lib/ds/chrome/LargeTitle.svelte';
	import Fab from '$lib/ds/chrome/Fab.svelte';
	import ThemePickerButton from '$lib/ds/chrome/ThemePickerButton.svelte';
	import BottomSheet from '$lib/ds/overlays/BottomSheet.svelte';
	import SheetRow from '$lib/ds/mobile/SheetRow.svelte';
	import { phoneView } from '$lib/phone.svelte';

	let { data } = $props();

	const time = clock();
	const header = chatHeader();
	const language = getLocale();
	let query = $state('');
	let filter = $state<ChatListFilter>('all');
	let showEarlier = $state(false);
	let retrying = $state(false);
	let renaming = $state<string | null>(null);
	let moving = $state<Row | null>(null);
	let moveOpen = $state(false);
	let tick = $state(new Date());

	const sessions = $derived(data.sessions ?? []);
	const anyWorking = $derived(sessions.some(isWorking));
	const now = $derived(anyWorking ? tick : time.now);
	const list = $derived(chatList(sessions, { now, timeZone: time.timeZone, language, query, filter, projects: data.projects, gone: new Set(header.leaving) }));
	const none = $derived(data.sessions !== null && chatList(sessions, { now, timeZone: time.timeZone, language, query: '', filter: 'all', projects: [], gone: new Set(header.leaving) }).counts.all === 0);
	const earlier = $derived(list.groups.find((group) => group.key === 'earlier'));
	const shownGroups = $derived(showEarlier || list.groups.length === 1 ? list.groups : list.groups.filter((group) => group.key !== 'earlier'));
	const filters = $derived(
		(
			[
				['all', m.chats_filter_all()],
				['working', m.chats_filter_working()],
				['project', m.chats_filter_project()],
				['pinned', m.chats_filter_pinned()],
			] as const
		).map(([value, label]) => ({ value, label, ...(data.sessions && !retrying && { count: list.counts[value] }) })),
	);
	const reason = $derived(data.failedAt ? m.chats_load_error_reason({ status: data.status, time: timeOf(data.failedAt, time.timeZone) }) : '');

	$effect(() => {
		if (!anyWorking) return;
		const second = setInterval(() => (tick = new Date()), 1000);
		const poll = setInterval(() => void invalidate('app:shell'), 15_000);
		return () => {
			clearInterval(second);
			clearInterval(poll);
		};
	});

	async function retry() {
		retrying = true;
		await invalidate('app:shell');
		retrying = false;
	}

	async function patch(row: Row, body: Record<string, unknown>): Promise<boolean> {
		const result = await callJson(`/chat/${row.id}/api/session`, { method: 'PATCH', body });
		if (!result.ok) toasts.show({ kind: 'error', title: m.chat_change_failed(), detail: result.message || undefined });
		else await invalidate('app:shell');
		return result.ok;
	}

	async function pin(row: Row) {
		if (await patch(row, { pinned: !row.pinned })) toasts.show({ kind: 'success', title: row.pinned ? m.chat_unpinned_toast() : m.chat_pinned_toast() });
	}

	async function rename(row: Row, name: string) {
		renaming = null;
		if (name.trim() && name.trim() !== row.title) await patch(row, { title: name.trim() });
	}

	async function move(projectId: string) {
		const row = moving;
		if (!row) return;
		const before = sessions.find((session) => session.id === row.id)?.in_project_id ?? null;
		const project = data.projects.find((one) => one.id === projectId);
		if (!(await patch(row, { in_project_id: projectId }))) return;
		toasts.show({
			kind: 'success',
			icon: FolderCheck,
			title: m.chat_moved({ project: project?.name ?? '' }),
			detail: m.chat_moved_detail(),
			duration: 10_000,
			action: { label: m.action_undo(), onclick: () => void patch(row, { in_project_id: before }) },
		});
	}

	const guess = () => data.phone;
	const phone = phoneView(guess());
	let sheet = $state<Row | null>(null);

	function remove(row: Row) {
		const id = row.id;
		header.leaving = [...header.leaving, id];
		later.schedule(
			id,
			() => {
				void fetch(`/chat/${id}/api/session`, { method: 'DELETE', keepalive: true })
					.then((response) => {
						if (!response.ok) throw new Error(String(response.status));
						return invalidate('app:shell');
					})
					.catch(() => toasts.show({ kind: 'error', title: m.chat_delete_failed() }))
					.finally(() => (header.leaving = header.leaving.filter((one) => one !== id)));
			},
			10_000,
		);
		toasts.show({
			kind: 'info',
			icon: Trash2,
			title: m.chat_deleted(),
			duration: 10_000,
			action: {
				label: m.action_undo(),
				onclick: () => {
					if (later.undo(id)) header.leaving = header.leaving.filter((one) => one !== id);
				},
			},
		});
	}

	function menuFor(row: Row): MenuEntry[] {
		return [
			{ label: row.pinned ? m.chat_unpin_top() : m.chat_pin_top(), icon: row.pinned ? PinOff : Pin, onselect: () => void pin(row) },
			{ label: m.chat_rename(), icon: Pencil, shortcut: 'F2', onselect: () => (renaming = row.id) },
			...(row.own
				? []
				: ([
						{ label: m.chat_move(), icon: FolderInput, onselect: () => ((moving = row), (moveOpen = true)) },
						'divider',
						{ label: m.chat_delete(), icon: Trash2, danger: true, onselect: () => remove(row) },
					] as MenuEntry[])),
		];
	}
</script>

<svelte:head><title>{m.chats_title()} · {m.app_name()}</title></svelte:head>

{#snippet loading()}
	<div role="status" aria-busy="true" class="flex flex-col">
		{#each [220, 180, 240, 200] as width, index (index)}
			<div class="flex items-center gap-3 border-b border-border px-2 pt-2.5 pb-2.25" aria-hidden="true">
				<span class="size-8 shrink-0 rounded-inner shimmer"></span>
				<span class="flex flex-1 flex-col gap-1.5">
					<span class="h-2.5 rounded-2xs shimmer" style="width: {width}px"></span>
					<span class="h-2 rounded-2xs shimmer" style="width: {width + 200}px"></span>
				</span>
				<span class="h-2 w-8 rounded-2xs shimmer"></span>
			</div>
		{/each}
		<span class="pt-3 font-mono text-label text-text-3">{m.chats_loading()}</span>
	</div>
{/snippet}

{#if phone.current}
	<div class="flex h-full flex-col overflow-hidden">
		<div class="shrink-0 bg-bg">
			<LargeTitle title={m.chats_title()}>
				{#snippet trailing()}
					<ThemePickerButton />
				{/snippet}
			</LargeTitle>
			{#if !none && data.sessions}
				<div class="px-4 pb-2.5"><PhoneSearch placeholder={m.chats_search()} bind:value={query} /></div>
			{/if}
		</div>
		<div class="flex min-h-0 flex-1 flex-col overflow-y-auto pb-20">
			{#if !data.sessions}
				<div class="px-4 pt-4"><LoadError phone reason={reason} title={m.chats_load_error_title()} body={m.chats_load_error_body()} onretry={retry} /></div>
			{:else if none}
				<div class="px-4"><EmptyState icon={MessageSquare} title={m.chats_empty_title()} body={m.chats_empty_body()} action={{ label: m.nav_new_chat(), href: '/chat/new' }} /></div>
			{:else if list.groups.length === 0}
				<div class="px-4"><EmptyState icon={SearchX} title={m.chats_none_title()} body={m.chats_none_body({ query: query.trim() })} /></div>
			{:else}
				{#each list.groups as group (group.key)}
					<section class="flex flex-col" aria-label={group.label}>
						<h2 class="px-5 pt-3.5 pb-1 font-mono text-label tracking-label text-text-3 uppercase">{group.label}</h2>
						{#each group.rows as row (row.id)}
							<PhoneChatRow
								href={row.href}
								title={row.title}
								preview={row.working ?? (row.line || undefined)}
								time={row.time}
								agent={row.agent}
								working={row.working ? m.chats_working() : undefined}
								more={m.chat_more_for({ title: row.title })}
								onmore={() => (sheet = row)}
							/>
						{/each}
					</section>
				{/each}
			{/if}
		</div>
		<div class="fixed right-4 bottom-14"><Fab label={m.nav_new_chat()} icon={SquarePen} iconSize={22} href="/chat/new" /></div>
		<BottomSheet open={sheet !== null} title={sheet?.title ?? ''} subtitle={sheet?.time} onclose={() => (sheet = null)}>
			{#if sheet}
				{@const row = sheet}
				<SheetRow
					icon={row.pinned ? PinOff : Pin}
					label={row.pinned ? m.chat_unpin_top() : m.chat_pin_top()}
					onclick={() => {
						const chosen = row;
						sheet = null;
						void pin(chosen);
					}}
				/>
				{#if !row.own}
					<span class="h-px bg-border"></span>
					<SheetRow
						icon={Trash2}
						label={m.chat_delete()}
						danger
						onclick={() => {
							const chosen = row;
							sheet = null;
							remove(chosen);
						}}
					/>
				{/if}
			{/if}
		</BottomSheet>
	</div>
{:else}
	<div class="mx-auto flex w-full max-w-220 flex-col gap-4">
		<header class="flex flex-col gap-1.5">
			<h1 class="text-display font-medium tracking-display text-text">{m.chats_title()}</h1>
			<p class="text-body text-text-2">{m.chats_intro()}</p>
		</header>
		{#if none && !retrying}
			<ProjectEmpty icon={MessageSquare} title={m.chats_empty_title()} body={m.chats_empty_body()} action={{ label: m.nav_new_chat(), icon: SquarePen, onclick: () => goto('/chat/new') }} />
		{:else}
			<div class="flex items-center gap-3">
				<div class="min-w-0 flex-1"><Search placeholder={m.chats_search()} bind:value={query} /></div>
				<Segmented label={m.chats_filter_label()} options={filters} bind:value={filter} />
			</div>
			{#if retrying}
				{@render loading()}
			{:else if !data.sessions}
				<LoadError {reason} title={m.chats_load_error_title()} body={m.chats_load_error_body()} onretry={retry} />
			{:else if list.groups.length === 0}
				{#if query.trim()}
					<ProjectEmpty icon={SearchX} title={m.chats_none_title()} body={m.chats_none_body({ query: query.trim() })} />
				{:else}
					<ProjectEmpty icon={MessageSquare} title={m.chats_filter_none_title()} body={m.chats_filter_none_body()} action={{ label: m.chats_filter_all(), onclick: () => (filter = 'all') }} />
				{/if}
			{:else}
				{#each shownGroups as group (group.key)}
					<section class="flex flex-col" aria-label={group.label}>
						<h2 class="flex gap-2 pb-1.5 font-mono text-label text-text-2 uppercase">{group.label}<span class="text-text-3">{group.rows.length}</span></h2>
						<div class="flex flex-col">
							{#each group.rows as row (row.id)}
								<ChatListRow
									href={row.href}
									title={row.title}
									line={row.line || undefined}
									time={row.time}
									agent={row.agent}
									working={row.working}
									project={row.project}
									more={m.chat_more_for({ title: row.title })}
									menu={menuFor(row)}
									renaming={renaming === row.id}
									onstartrename={() => (renaming = row.id)}
									onrename={(name) => rename(row, name)}
									oncancelrename={() => (renaming = null)}
								/>
							{/each}
						</div>
					</section>
				{/each}
				{#if earlier && !showEarlier && list.groups.length > 1}
					<button type="button" class="inline-flex items-center gap-2 self-start rounded-xs py-0.5 text-ui text-text-2 hover:text-text" onclick={() => (showEarlier = true)}>
						{m.chats_show_earlier({ count: earlier.rows.length })}
						<span class="inline-flex text-text-3"><Icon icon={ChevronDown} size={12} /></span>
					</button>
				{/if}
			{/if}
		{/if}
	</div>
	<MoveDialog bind:open={moveOpen} projects={data.projects} initialChosen={moving ? (sessions.find((session) => session.id === moving?.id)?.in_project_id ?? undefined) : undefined} onmove={move} />
{/if}
