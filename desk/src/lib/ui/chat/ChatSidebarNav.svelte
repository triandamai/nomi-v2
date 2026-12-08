<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		Bookmark,
		Hash,
		Inbox,
		Lock,
		MessageSquare,
		MessageSquareText,
		Phone,
		Plus,
		Search,
		Star,
		Users,
	} from '@lucide/svelte';
	import { channelDisplayName } from '$lib/domain/chat';
	import type { ChatChannelSummary, Member, Project, Team } from '$lib/domain/types';
	import { ui } from '$lib/ui/client.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import TeamIcon from '$lib/ui/pm/TeamIcon.svelte';
	import { chatUi } from './chat.svelte';

	let {
		collapsed = false,
		members,
		projects,
		teams,
		meId,
	}: {
		collapsed?: boolean;
		members: Member[];
		projects: Project[];
		teams: Team[];
		meId: number | null;
	} = $props();

	const path = $derived(page.url.pathname);
	const viewParam = $derived(page.url.searchParams.get('view'));
	const activeChannelId = $derived.by(() => {
		const m = path.match(/^\/chat\/(\d+)/);
		return m ? Number(m[1]) : null;
	});

	const channels = $derived(chatUi.overview.channels);
	const onlineSet = $derived(new Set(chatUi.overview.onlineMemberIds));
	const callCounts = $derived(new Map((chatUi.overview.calls ?? []).map((c) => [c.channelId, c.participantIds.length])));

	const starred = $derived(channels.filter((c) => c.starred));
	const projectChannels = $derived(channels.filter((c) => c.projectId !== null && (c.kind === 'public' || c.kind === 'private')));
	const teamChannels = $derived(channels.filter((c) => c.teamId !== null && c.projectId === null && (c.kind === 'public' || c.kind === 'private')));
	const generalChannels = $derived(channels.filter((c) => c.projectId === null && c.teamId === null && (c.kind === 'public' || c.kind === 'private')));
	const dmChannels = $derived(channels.filter((c) => c.kind === 'dm' || c.kind === 'group_dm'));

	const totalUnread = $derived(chatUi.overview.totalUnread);
	const projectById = (id: number | null) => (id ? projects.find((p) => p.id === id) : undefined);
	const teamById = (id: number | null) => (id ? teams.find((t) => t.id === id) : undefined);

	function dmOnline(ch: ChatChannelSummary): boolean {
		const others = ch.memberIds.filter((id) => id !== meId);
		return others.some((id) => onlineSet.has(id));
	}

	function initialsFor(name: string): string {
		return name
			.split(/\s+/)
			.slice(0, 2)
			.map((p) => p[0]?.toUpperCase() ?? '')
			.join('') || '?';
	}

	function openDmWith(targetId: number) {
		void (async () => {
			const res = await fetch('/api/chat/dm', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ memberIds: [targetId] }),
			});
			if (res.ok) {
				const json = (await res.json()) as { channel: ChatChannelSummary };
				goto(`/chat/${json.channel.id}`);
			}
		})();
	}

	const rowClass = (isActive: boolean, hasUnread: boolean) =>
		[
			'group flex h-8 items-center gap-2 rounded-sm px-2.5 text-ui transition-colors',
			isActive
				? 'bg-surface-2 font-medium text-text'
				: hasUnread
					? 'font-semibold text-text hover:bg-surface-2/60'
					: 'text-text-2 hover:bg-surface-2/60 hover:text-text',
		].join(' ');
</script>

{#snippet callBadge(channelId: number)}
	{#if callCounts.has(channelId)}
		<span class="inline-flex shrink-0 items-center gap-0.5 rounded-full bg-accent/15 px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent" title="Call in progress · {callCounts.get(channelId)} in call">
			<Phone size={9} strokeWidth={2.25} />{callCounts.get(channelId)}
		</span>
	{/if}
{/snippet}


{#if collapsed}
	<div class="hidden min-h-0 flex-1 overflow-y-auto py-2 md:block">
		<div class="flex flex-col items-center gap-1">
		<a
			href="/chat?view=threads"
			title="Threads"
			class={['flex size-8 items-center justify-center rounded-sm', path === '/chat' && viewParam === 'threads' ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
		>
			<MessageSquareText size={15} strokeWidth={1.75} />
		</a>
		<a
			href="/chat?view=unreads"
			title="Unreads"
			class={['relative flex size-8 items-center justify-center rounded-sm', path === '/chat' && viewParam === 'unreads' ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
		>
			<Inbox size={15} strokeWidth={1.75} />
			{#if totalUnread}<span class="absolute top-1 right-1 size-1.5 rounded-full bg-accent"></span>{/if}
		</a>
		<a
			href="/chat?view=saved"
			title="Saved messages"
			class={['flex size-8 items-center justify-center rounded-sm', path === '/chat' && viewParam === 'saved' ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
		>
			<Bookmark size={15} strokeWidth={1.75} />
		</a>
		<span class="my-1 h-px w-6 bg-border"></span>
		{#each [...projectChannels, ...generalChannels].slice(0, 8) as ch (ch.id)}
			{@const proj = projectById(ch.projectId)}
			<a
				href="/chat/{ch.id}"
				title="#{ch.name}"
				class={['relative flex size-8 items-center justify-center rounded-sm text-caption font-medium', activeChannelId === ch.id ? 'bg-surface-2 text-text ring-1 ring-border-strong' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
			>
				{#if proj}
					<ProjectIcon icon={proj.icon} color={proj.color} size="xs" />
				{:else if ch.kind === 'private'}
					<Lock size={14} strokeWidth={1.75} />
				{:else}
					<Hash size={14} strokeWidth={1.75} />
				{/if}
				{#if ch.unreadCount > 0}
					<span class="absolute top-1 right-1 size-1.5 rounded-full bg-accent"></span>
				{/if}
			</a>
		{/each}
		<button
			type="button"
			onclick={() => (chatUi.newChannelModal = true)}
			title="New channel"
			class="flex size-8 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
		>
			<Plus size={15} strokeWidth={1.75} />
		</button>
		</div>
	</div>
{:else}
	<nav class="min-h-0 flex-1 overflow-y-auto px-2 py-2.5">
		<div class="flex flex-col gap-0.5">
		<!-- Quick Jump / Search -->
		<button
			type="button"
			onclick={() => (ui.palette = true)}
			class="mb-2 flex h-7.5 items-center gap-2 rounded-sm border border-border bg-bg/70 px-2.5 text-caption text-text-3 transition-colors hover:border-border-strong hover:text-text"
		>
			<Search size={13} strokeWidth={1.75} class="shrink-0" />
			<span class="min-w-0 flex-1 truncate text-left">Find a conversation…</span>
		</button>

		<!-- Quick Views -->
		<a href="/chat?view=threads" class={rowClass(path === '/chat' && viewParam === 'threads', false)}>
			<MessageSquareText size={14} strokeWidth={1.75} class="shrink-0 text-text-3 group-hover:text-text-2" />
			<span class="min-w-0 flex-1 truncate">Threads</span>
		</a>
		<a href="/chat?view=unreads" class={rowClass(path === '/chat' && viewParam === 'unreads', totalUnread > 0)}>
			<Inbox size={14} strokeWidth={1.75} class="shrink-0 text-text-3 group-hover:text-text-2" />
			<span class="min-w-0 flex-1 truncate">Unreads</span>
			{#if totalUnread > 0}
				<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{totalUnread}</span>
			{/if}
		</a>
		<a href="/chat?view=saved" class={rowClass(path === '/chat' && viewParam === 'saved', false)}>
			<Bookmark size={14} strokeWidth={1.75} class="shrink-0 text-text-3 group-hover:text-text-2" />
			<span class="min-w-0 flex-1 truncate">Saved</span>
		</a>

		<!-- STARRED -->
		{#if starred.length > 0}
			<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">Starred</span>
			</div>
			{#each starred as ch (ch.id)}
				{@const label = channelDisplayName(ch, members, meId)}
				<a href="/chat/{ch.id}" class={rowClass(activeChannelId === ch.id, ch.unreadCount > 0)}>
					<Star size={12} class="shrink-0 text-warning" fill="currentColor" />
					<span class="min-w-0 flex-1 truncate">{ch.kind === 'public' || ch.kind === 'private' ? `#${label}` : label}</span>
					{@render callBadge(ch.id)}
					{#if ch.mentionCount > 0}
						<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{ch.mentionCount}</span>
					{:else if ch.unreadCount > 0}
						<span class="size-1.5 shrink-0 rounded-full bg-accent"></span>
					{/if}
				</a>
			{/each}
		{/if}

		<!-- PROJECT CHANNELS -->
		{#if projectChannels.length > 0}
			<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">Project channels</span>
			</div>
			{#each projectChannels as ch (ch.id)}
				{@const proj = projectById(ch.projectId)}
				<a href="/chat/{ch.id}" class={rowClass(activeChannelId === ch.id, ch.unreadCount > 0)}>
					{#if proj}
						<ProjectIcon icon={proj.icon} color={proj.color} size="xs" />
					{:else}
						<Hash size={13} strokeWidth={1.75} class="shrink-0 text-text-3" />
					{/if}
					<span class="min-w-0 flex-1 truncate">{ch.name}</span>
					{@render callBadge(ch.id)}
					{#if ch.mentionCount > 0}
						<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{ch.mentionCount}</span>
					{:else if ch.unreadCount > 0}
						<span class="font-mono text-[11px] font-semibold text-text-2">{ch.unreadCount}</span>
					{/if}
				</a>
			{/each}
		{/if}

		<!-- TEAM CHANNELS -->
		{#if teamChannels.length > 0}
			<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">Team channels</span>
			</div>
			{#each teamChannels as ch (ch.id)}
				{@const team = teamById(ch.teamId)}
				<a href="/chat/{ch.id}" class={rowClass(activeChannelId === ch.id, ch.unreadCount > 0)}>
					{#if team}
						<span class="shrink-0 text-text-3"><TeamIcon icon={team.icon} size={14} /></span>
					{:else}
						<Hash size={13} strokeWidth={1.75} class="shrink-0 text-text-3" />
					{/if}
					<span class="min-w-0 flex-1 truncate">{ch.name}</span>
					{@render callBadge(ch.id)}
					{#if ch.mentionCount > 0}
						<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{ch.mentionCount}</span>
					{:else if ch.unreadCount > 0}
						<span class="font-mono text-[11px] font-semibold text-text-2">{ch.unreadCount}</span>
					{/if}
				</a>
			{/each}
		{/if}

		<!-- CHANNELS -->
		<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">Channels</span>
			<button
				type="button"
				onclick={() => (chatUi.newChannelModal = true)}
				title="Add channel"
				class="inline-flex size-5 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
			>
				<Plus size={13} strokeWidth={1.75} />
			</button>
		</div>
		{#each generalChannels as ch (ch.id)}
			<a href="/chat/{ch.id}" class={rowClass(activeChannelId === ch.id, ch.unreadCount > 0)}>
				{#if ch.kind === 'private'}
					<Lock size={13} strokeWidth={1.75} class="shrink-0 text-text-3" />
				{:else}
					<Hash size={13} strokeWidth={1.75} class="shrink-0 text-text-3" />
				{/if}
				<span class="min-w-0 flex-1 truncate">{ch.name}</span>
				{@render callBadge(ch.id)}
				{#if ch.mentionCount > 0}
					<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{ch.mentionCount}</span>
				{:else if ch.unreadCount > 0}
					<span class="font-mono text-[11px] font-semibold text-text-2">{ch.unreadCount}</span>
				{/if}
			</a>
		{/each}
		<button
			type="button"
			onclick={() => (chatUi.newChannelModal = true)}
			class="flex h-7 items-center gap-2 rounded-sm px-2.5 text-caption text-text-3 hover:bg-surface-2/60 hover:text-text"
		>
			<Plus size={13} strokeWidth={1.75} />
			<span>Add channel</span>
		</button>

		<!-- DIRECT MESSAGES -->
		<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">Direct messages</span>
			<button
				type="button"
				onclick={() => (chatUi.newDmModal = true)}
				title="New direct message"
				class="inline-flex size-5 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
			>
				<Plus size={13} strokeWidth={1.75} />
			</button>
		</div>
		{#each dmChannels as ch (ch.id)}
			{@const label = channelDisplayName(ch, members, meId)}
			{@const isOnline = dmOnline(ch)}
			<a href="/chat/{ch.id}" class={rowClass(activeChannelId === ch.id, ch.unreadCount > 0)}>
				<span class="relative inline-flex size-5 shrink-0 items-center justify-center rounded-xs bg-surface-2 font-mono text-[10px] font-semibold text-text-2">
					{#if ch.kind === 'group_dm'}
						<Users size={11} />
					{:else}
						{initialsFor(label)}
					{/if}
					{#if isOnline}
						<span class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full border border-surface bg-accent"></span>
					{/if}
				</span>
				<span class="min-w-0 flex-1 truncate">{label}</span>
				{@render callBadge(ch.id)}
				{#if ch.unreadCount > 0}
					<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{ch.unreadCount}</span>
				{/if}
			</a>
		{:else}
			{#each members.filter((m) => m.active && m.id !== meId).slice(0, 4) as m (m.id)}
				<button
					type="button"
					onclick={() => openDmWith(m.id)}
					class="flex h-8 items-center gap-2 rounded-sm px-2.5 text-left text-ui text-text-3 hover:bg-surface-2/60 hover:text-text"
				>
					<span class="relative inline-flex size-5 shrink-0 items-center justify-center rounded-xs bg-surface-2 font-mono text-[10px] font-semibold text-text-2">
						{#if m.avatarUrl}<img src={m.avatarUrl} alt="" class="size-5 rounded-xs object-cover" />{:else}{initialsFor(m.name)}{/if}
						{#if onlineSet.has(m.id)}
							<span class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full border border-surface bg-accent"></span>
						{/if}
					</span>
					<span class="min-w-0 flex-1 truncate">{m.name}</span>
					<MessageSquare size={11} class="opacity-0 group-hover:opacity-100" />
				</button>
			{/each}
		{/each}
		</div>
	</nav>
{/if}
