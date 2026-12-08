<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		Bell,
		BellOff,
		ExternalLink,
		FolderKanban,
		Hash,
		Info,
		Link2,
		Lock,
		MessageSquare,
		Paperclip,
		Pin,
		Plus,
		Search,
		Sparkles,
		Star,
		Users,
		X,
	} from '@lucide/svelte';
	import {
		channelDisplayName,
		formatChatDateKey,
		formatChatDateLabel,
		messageSnippet,
	} from '$lib/domain/chat';
	import type { ChatAttachment, ChatMessage, ChatNotifyLevel } from '$lib/domain/types';
	import { openIssue, openNewIssue, toast } from '$lib/ui/client.svelte';
	import ChatComposer from '$lib/ui/chat/ChatComposer.svelte';
	import ChatMessageItem from '$lib/ui/chat/ChatMessageItem.svelte';
	import ChatThreadPanel from '$lib/ui/chat/ChatThreadPanel.svelte';
	import CallButton from '$lib/ui/chat/CallButton.svelte';
	import {
		chatUi,
		getBotThinking,
		getTypingMemberIds,
		onChatEvent,
		refreshChatOverview,
		rememberLastChannel,
	} from '$lib/ui/chat/chat.svelte';
	import { enableBrowserAndPushNotifications, getNotificationPermission } from '$lib/ui/chat/push-client';
	import { playNotificationSound } from '$lib/ui/chat/notify-sound';
	import { formatBytes } from '$lib/ui/chat/image-compress';
	import FileKindIcon from '$lib/ui/pm/FileKindIcon.svelte';
	import PriorityIcon from '$lib/ui/pm/PriorityIcon.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import TeamIcon from '$lib/ui/pm/TeamIcon.svelte';
	import { memberName, timeAgo } from '$lib/ui/ws';

	let { data } = $props();

	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const meId = $derived(data.user.memberId);
	const isAdmin = $derived(data.user.role === 'admin');
	const channelId = $derived(Number(page.params.id));

	const channel = $derived(chatUi.overview.channels.find((c) => c.id === channelId) ?? null);
	const linkedProject = $derived(channel?.projectId ? pm.projects.find((p) => p.id === channel.projectId) ?? null : null);
	const linkedTeam = $derived(channel?.teamId ? pm.teams.find((t) => t.id === channel.teamId) ?? null : null);
	const displayName = $derived(channel ? channelDisplayName(channel, ws.members, meId) : 'Channel');
	const channelLabel = $derived(channel && (channel.kind === 'public' || channel.kind === 'private') ? `#${displayName}` : displayName);

	const linkedIssues = $derived.by(() => {
		if (linkedProject) {
			return pm.issues.filter((i) => !i.archived && i.projectId === linkedProject.id && i.type !== 'epic');
		}
		if (linkedTeam) {
			const teamProjIds = new Set(pm.projects.filter((p) => p.teamId === linkedTeam.id && !p.archived).map((p) => p.id));
			const teamMemberIds = new Set(linkedTeam.memberIds);
			return pm.issues.filter(
				(i) => !i.archived && i.type !== 'epic' && (teamProjIds.has(i.projectId) || (i.assigneeId != null && teamMemberIds.has(i.assigneeId))),
			);
		}
		return [];
	});

	let activeTab = $state<'messages' | 'issues' | 'files' | 'pins'>('messages');
	let messages = $state<ChatMessage[]>([]);
	let hasMore = $state(false);
	let loadingMsgs = $state(true);
	let loadingOlder = $state(false);
	let pinnedMsgs = $state<ChatMessage[]>([]);
	let filesData = $state<{
		attachments: ChatAttachment[];
		links: { url: string; messageId: number; authorId: number | null; createdAt: string; snippet: string }[];
	}>({ attachments: [], links: [] });

	let rightPanel = $state<null | { kind: 'thread'; parentId: number } | { kind: 'search' } | { kind: 'info' }>(null);
	let searchQuery = $state('');
	let searchResults = $state<ChatMessage[]>([]);
	let searching = $state(false);
	let editingTopic = $state(false);
	let topicDraft = $state('');
	let initialUnreadWatermark = $state(0);

	let scroller = $state<HTMLDivElement | null>(null);

	const typingNames = $derived(
		getTypingMemberIds(channelId, null, meId)
			.map((id) => ws.members.find((m) => m.id === id)?.name)
			.filter(Boolean) as string[],
	);
	const botThinkingName = $derived(getBotThinking(channelId, null));

	let showNotifBanner = $state(false);
	let enablingNotif = $state(false);

	onMount(() => {
		try {
			const dismissed = localStorage.getItem('nomi-chat-notif-banner-dismissed') === '1';
			if (!dismissed && getNotificationPermission() === 'default') {
				showNotifBanner = true;
			}
		} catch {}
	});

	async function enableNotifsFromBanner() {
		enablingNotif = true;
		try {
			const cfg = await fetch('/api/push/config')
				.then((r) => (r.ok ? r.json() : { vapidPublicKey: null }))
				.catch(() => ({ vapidPublicKey: null }));
			const res = await enableBrowserAndPushNotifications(cfg.vapidPublicKey ?? null);
			if (res.permission === 'granted') {
				showNotifBanner = false;
				playNotificationSound(chatUi.notifyPrefs.soundPreset, { force: true });
				toast(res.subscribed ? 'Push notifications & sound enabled' : 'Desktop notifications & sound enabled');
			} else if (res.error) {
				toast(res.error);
			}
		} finally {
			enablingNotif = false;
		}
	}

	function dismissNotifBanner() {
		showNotifBanner = false;
		try {
			localStorage.setItem('nomi-chat-notif-banner-dismissed', '1');
		} catch {}
	}

	// Respect ?thread=<id> URL param
	$effect(() => {
		const t = Number(page.url.searchParams.get('thread'));
		if (Number.isInteger(t) && t > 0) {
			rightPanel = { kind: 'thread', parentId: t };
		}
	});

	async function markRead(maxId?: number) {
		if (!channelId) return;
		await fetch(`/api/chat/channels/${channelId}/prefs`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ markRead: true, ...(maxId ? { lastReadMessageId: maxId } : {}) }),
		}).catch(() => {});
		await refreshChatOverview();
	}

	async function loadMessages(opts: { scrollBottom?: boolean } = {}) {
		if (!channelId) return;
		const res = await fetch(`/api/chat/channels/${channelId}/messages?limit=50`);
		if (res.ok) {
			const json = (await res.json()) as { messages: ChatMessage[]; hasMore: boolean };
			messages = json.messages;
			hasMore = json.hasMore;
			if (opts.scrollBottom) {
				requestAnimationFrame(() => {
					if (scroller) scroller.scrollTop = scroller.scrollHeight;
				});
			}
			const latestId = json.messages.at(-1)?.id;
			if (latestId && (channel?.unreadCount ?? 0) > 0) {
				void markRead(latestId);
			}
		}
		loadingMsgs = false;
	}

	async function loadOlder() {
		if (!hasMore || loadingOlder || !messages.length) return;
		loadingOlder = true;
		const oldestId = messages[0].id;
		const prevHeight = scroller?.scrollHeight ?? 0;
		try {
			const res = await fetch(`/api/chat/channels/${channelId}/messages?before=${oldestId}&limit=50`);
			if (res.ok) {
				const json = (await res.json()) as { messages: ChatMessage[]; hasMore: boolean };
				messages = [...json.messages, ...messages];
				hasMore = json.hasMore;
				requestAnimationFrame(() => {
					if (scroller) scroller.scrollTop = scroller.scrollHeight - prevHeight;
				});
			}
		} finally {
			loadingOlder = false;
		}
	}

	async function loadPins() {
		const res = await fetch(`/api/chat/channels/${channelId}/messages?pinned=1&limit=50`);
		if (res.ok) {
			const json = (await res.json()) as { messages: ChatMessage[] };
			pinnedMsgs = json.messages;
		}
	}

	async function loadFiles() {
		const res = await fetch(`/api/chat/channels/${channelId}/files`);
		if (res.ok) {
			filesData = await res.json();
		}
	}

	// Reload ONLY when switching to a different channel ID
	let loadedChannelId = 0;
	$effect(() => {
		const cid = channelId;
		if (!cid || cid === loadedChannelId) return;
		loadedChannelId = cid;
		rememberLastChannel(cid);
		activeTab = 'messages';
		if (!untrack(() => page.url.searchParams.get('thread'))) rightPanel = null;
		loadingMsgs = true;
		initialUnreadWatermark = untrack(() => channel?.lastReadMessageId ?? 0);
		void loadMessages({ scrollBottom: true });
	});

	$effect(() => {
		if (activeTab === 'pins') void loadPins();
		if (activeTab === 'files') void loadFiles();
	});

	// Live SSE updates for the active channel
	$effect(() => {
		const cid = channelId;
		return onChatEvent((ev) => {
			if (ev.type === 'typing' || ev.type === 'presence' || ev.type === 'channel:update' || ev.type === 'bot:thinking' || ev.type === 'call:update') return;
			if (ev.channelId !== cid) return;
			const nearBottom = scroller ? scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 140 : true;
			void loadMessages({ scrollBottom: ev.type === 'message:new' && nearBottom });
			if (activeTab === 'pins') void loadPins();
			if (activeTab === 'files') void loadFiles();
		});
	});

	async function toggleStar() {
		if (!channel) return;
		await fetch(`/api/chat/channels/${channel.id}/prefs`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ starred: !channel.starred }),
		});
		await refreshChatOverview();
	}

	async function cycleNotify() {
		if (!channel) return;
		const order: ChatNotifyLevel[] = ['all', 'mentions', 'muted'];
		const next = order[(order.indexOf(channel.notifyLevel) + 1) % order.length];
		await fetch(`/api/chat/channels/${channel.id}/prefs`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ notifyLevel: next }),
		});
		await refreshChatOverview();
		toast(next === 'all' ? 'Notifications: All messages' : next === 'mentions' ? 'Notifications: Mentions only' : 'Channel muted');
	}

	async function saveTopic() {
		if (!channel) return;
		await fetch(`/api/chat/channels/${channel.id}`, {
			method: 'PATCH',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ topic: topicDraft.trim() }),
		});
		editingTopic = false;
		await refreshChatOverview();
	}

	async function addMemberToChannel(mid: number) {
		if (!channel) return;
		await fetch(`/api/chat/channels/${channel.id}/members`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ memberIds: [mid] }),
		});
		await refreshChatOverview();
	}

	async function runSearch(e?: SubmitEvent) {
		e?.preventDefault();
		if (!searchQuery.trim()) return (searchResults = []);
		searching = true;
		try {
			const scoped = channel?.slug && !searchQuery.includes('in:') ? `in:${channel.slug} ${searchQuery.trim()}` : searchQuery.trim();
			const res = await fetch(`/api/chat/search?q=${encodeURIComponent(scoped)}`);
			if (res.ok) {
				const j = (await res.json()) as { messages: ChatMessage[] };
				searchResults = j.messages;
			}
		} finally {
			searching = false;
		}
	}

	function openThread(msg: ChatMessage) {
		const rootId = msg.parentId ?? msg.id;
		rightPanel = { kind: 'thread', parentId: rootId };
	}

	const onlineSet = $derived(new Set(chatUi.overview.onlineMemberIds));
</script>

<svelte:head>
	<title>{channelLabel} · Nomi Portal</title>
</svelte:head>

{#if !channel}
	<div class="flex h-full items-center justify-center p-8 text-center">
		<div>
			<p class="text-ui font-medium text-text">Channel not found or you don't have access.</p>
			<a href="/chat" class="mt-2 inline-block text-caption text-accent hover:underline">Back to Chat →</a>
		</div>
	</div>
{:else}
	<div class="flex h-full min-h-0 overflow-hidden bg-bg">
		<!-- Center Column -->
		<div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
			<!-- Channel Header -->
			<header class="shrink-0 border-b border-border bg-bg">
				<div class="flex h-12 items-center gap-2 px-4">
					<button
						type="button"
						onclick={toggleStar}
						title={channel.starred ? 'Unstar conversation' : 'Star conversation'}
						class={['inline-flex size-7 shrink-0 items-center justify-center rounded-sm hover:bg-surface-2', channel.starred ? 'text-warning' : 'text-text-3 hover:text-text']}
					>
						<Star size={14} fill={channel.starred ? 'currentColor' : 'none'} />
					</button>

					<div class="flex min-w-0 items-center gap-2">
						{#if linkedProject}
							<ProjectIcon icon={linkedProject.icon} color={linkedProject.color} size="xs" />
						{:else if linkedTeam}
							<span class="shrink-0 text-text-2"><TeamIcon icon={linkedTeam.icon} size={15} /></span>
						{:else if channel.kind === 'private'}
							<Lock size={14} class="shrink-0 text-text-3" />
						{:else if channel.kind === 'public'}
							<Hash size={15} class="shrink-0 text-text-3" />
						{/if}
						<h1 class="truncate text-ui font-semibold text-text">{displayName}</h1>
					</div>

					{#if linkedProject}
						<a
							href="/projects/{linkedProject.key}"
							class="hidden items-center gap-1 rounded-full border border-border bg-surface px-2 py-0.5 text-label text-text-2 hover:border-border-strong hover:text-text sm:inline-flex"
						>
							<FolderKanban size={11} />
							<span>{linkedProject.key}</span>
						</a>
					{:else if linkedTeam}
						<a
							href="/teams/{linkedTeam.slug}"
							class="hidden items-center gap-1 rounded-full border border-border bg-surface px-2 py-0.5 text-label text-text-2 hover:border-border-strong hover:text-text sm:inline-flex"
						>
							<span>{linkedTeam.name} team</span>
						</a>
					{/if}

					{#if channel.topic && !editingTopic}
						<button
							type="button"
							onclick={() => {
								if (channel.kind === 'public' || channel.kind === 'private') {
									topicDraft = channel.topic;
									editingTopic = true;
								}
							}}
							class="hidden min-w-0 truncate text-caption text-text-3 hover:text-text lg:inline"
							title={channel.topic}
						>
							· {channel.topic}
						</button>
					{/if}

					<span class="flex-1"></span>

					<CallButton channelId={channel.id} members={ws.members} />
					<button
						type="button"
						onclick={() => (rightPanel = rightPanel?.kind === 'info' ? null : { kind: 'info' })}
						title="Members & channel info"
						class="inline-flex h-7 items-center gap-1.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 hover:border-border-strong hover:text-text"
					>
						<Users size={13} />
						<span class="font-mono text-label">{channel.memberIds.length}</span>
					</button>

					<button
						type="button"
						onclick={cycleNotify}
						title="Notifications: {channel.notifyLevel}"
						class={['inline-flex size-7 items-center justify-center rounded-sm hover:bg-surface-2', channel.notifyLevel === 'muted' ? 'text-text-3' : 'text-text-2 hover:text-text']}
					>
						{#if channel.notifyLevel === 'muted'}<BellOff size={14} />{:else}<Bell size={14} />{/if}
					</button>

					<button
						type="button"
						onclick={() => (rightPanel = rightPanel?.kind === 'search' ? null : { kind: 'search' })}
						title="Search messages"
						class={['inline-flex size-7 items-center justify-center rounded-sm hover:bg-surface-2', rightPanel?.kind === 'search' ? 'bg-surface-2 text-text' : 'text-text-2 hover:text-text']}
					>
						<Search size={14} />
					</button>

					<button
						type="button"
						onclick={() => (rightPanel = rightPanel?.kind === 'info' ? null : { kind: 'info' })}
						title="Channel details"
						class={['inline-flex size-7 items-center justify-center rounded-sm hover:bg-surface-2', rightPanel?.kind === 'info' ? 'bg-surface-2 text-text' : 'text-text-2 hover:text-text']}
					>
						<Info size={14} />
					</button>
				</div>

				<!-- Channel Sub-Tabs (Messages | Issues | Files & Links | Pins) -->
				<div class="flex items-center gap-1 px-4 pb-1.5 text-caption">
					<button
						type="button"
						onclick={() => (activeTab = 'messages')}
						class={['inline-flex items-center gap-1.5 rounded-sm px-2.5 py-1 transition-colors', activeTab === 'messages' ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
					>
						<MessageSquare size={12} /> Messages
					</button>
					{#if linkedProject || linkedTeam}
						<button
							type="button"
							onclick={() => (activeTab = 'issues')}
							class={['inline-flex items-center gap-1.5 rounded-sm px-2.5 py-1 transition-colors', activeTab === 'issues' ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
						>
							<FolderKanban size={12} /> Issues
							<span class="font-mono text-label text-text-3">{linkedIssues.filter((i) => i.status !== 'done').length}</span>
						</button>
					{/if}
					<button
						type="button"
						onclick={() => (activeTab = 'files')}
						class={['inline-flex items-center gap-1.5 rounded-sm px-2.5 py-1 transition-colors', activeTab === 'files' ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
					>
						<Paperclip size={12} /> Files & links
					</button>
					<button
						type="button"
						onclick={() => (activeTab = 'pins')}
						class={['inline-flex items-center gap-1.5 rounded-sm px-2.5 py-1 transition-colors', activeTab === 'pins' ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
					>
						<Pin size={12} /> Pins
					</button>
				</div>
			</header>

			{#if showNotifBanner}
				<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-accent-bg/20 px-4 py-2 text-caption">
					<div class="flex items-center gap-2 text-text">
						<Bell size={13} class="shrink-0 text-accent" />
						<span>Turn on Slack-style sound &amp; push notifications so you never miss DMs or <span class="font-mono">@mentions</span>.</span>
					</div>
					<div class="flex items-center gap-2">
						<button
							type="button"
							disabled={enablingNotif}
							onclick={enableNotifsFromBanner}
							class="rounded-xs bg-accent px-2.5 py-1 font-medium text-accent-ink hover:opacity-90"
						>
							{enablingNotif ? 'Enabling…' : 'Enable'}
						</button>
						<button type="button" onclick={dismissNotifBanner} class="text-text-3 hover:text-text">Not now</button>
					</div>
				</div>
			{/if}

			{#if editingTopic}
				<form
					onsubmit={(e) => {
						e.preventDefault();
						void saveTopic();
					}}
					class="flex items-center gap-2 border-b border-border bg-surface px-4 py-2"
				>
					<input bind:value={topicDraft} placeholder="Set channel topic…" class="min-w-0 flex-1 rounded-xs border border-border bg-bg px-2.5 py-1 text-caption outline-none focus:border-accent" />
					<button type="submit" class="rounded-xs bg-accent px-2.5 py-1 text-caption font-medium text-accent-ink">Save</button>
					<button type="button" onclick={() => (editingTopic = false)} class="text-caption text-text-3 hover:text-text">Cancel</button>
				</form>
			{/if}

			<!-- TAB 1: MESSAGES -->
			{#if activeTab === 'messages'}
				<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto py-4">
					{#if hasMore}
						<div class="mb-4 flex justify-center">
							<button
								type="button"
								disabled={loadingOlder}
								onclick={loadOlder}
								class="rounded-full border border-border bg-surface px-3 py-1 text-caption text-text-2 hover:border-border-strong hover:text-text"
							>
								{loadingOlder ? 'Loading older messages…' : 'Load older messages'}
							</button>
						</div>
					{:else if !loadingMsgs}
						<!-- Channel Welcome Hero -->
						<div class="mb-6 px-5 pt-2">
							<div class="mb-2 inline-flex size-11 items-center justify-center rounded-md border border-border bg-surface text-text">
								{#if linkedProject}
									<ProjectIcon icon={linkedProject.icon} color={linkedProject.color} size="md" />
								{:else if linkedTeam}
									<TeamIcon icon={linkedTeam.icon} size={20} />
								{:else if channel.kind === 'private'}
									<Lock size={20} />
								{:else if channel.kind === 'public'}
									<Hash size={20} />
								{:else}
									<span class="font-mono text-ui font-semibold">{displayName.slice(0, 2).toUpperCase()}</span>
								{/if}
							</div>
							<h2 class="text-heading font-semibold text-text">{channelLabel}</h2>
							<p class="mt-0.5 max-w-xl text-caption text-text-3">
								{channel.description || channel.topic || (channel.kind === 'dm' ? `Direct conversation with ${displayName}.` : `This is the beginning of ${channelLabel}.`)}
							</p>
						</div>
					{/if}

					{#if loadingMsgs}
						<p class="px-5 py-8 text-center text-caption text-text-3">Loading conversation…</p>
					{:else}
						{#each messages as msg, idx (msg.id)}
							{@const prev = messages[idx - 1]}
							{@const dateKey = formatChatDateKey(msg.createdAt)}
							{@const prevDateKey = prev ? formatChatDateKey(prev.createdAt) : ''}
							{@const showDateDivider = dateKey !== prevDateKey}
							{@const showUnreadDivider =
								initialUnreadWatermark > 0 &&
								msg.id > initialUnreadWatermark &&
								msg.authorId !== meId &&
								(!prev || prev.id <= initialUnreadWatermark)}
							{@const grouped = Boolean(
								!showDateDivider &&
									!showUnreadDivider &&
									prev &&
									prev.authorId === msg.authorId &&
									prev.botName === msg.botName &&
									new Date(msg.createdAt).getTime() - new Date(prev.createdAt).getTime() < 5 * 60_000,
							)}

							{#if showDateDivider}
								<div class="my-3 flex items-center gap-3 px-4">
									<span class="h-px flex-1 bg-border"></span>
									<span class="rounded-full border border-border bg-surface px-3 py-0.5 text-label font-medium text-text-2">
										{formatChatDateLabel(dateKey, ws.today)}
									</span>
									<span class="h-px flex-1 bg-border"></span>
								</div>
							{/if}

							{#if showUnreadDivider}
								<div class="my-2 flex items-center gap-3 px-4">
									<span class="h-px flex-1 bg-accent/60"></span>
									<span class="font-mono text-[10px] font-semibold text-accent uppercase">New messages</span>
									<span class="h-px flex-1 bg-accent/60"></span>
								</div>
							{/if}

							<ChatMessageItem
								message={msg}
								{grouped}
								members={ws.members}
								issues={pm.issues}
								{meId}
								{isAdmin}
								defaultProjectId={linkedProject?.id ?? pm.projects[0]?.id ?? null}
								onOpenThread={openThread}
								onMutated={() => void loadMessages({ scrollBottom: false })}
							/>
						{/each}
					{/if}
				</div>

				<!-- Typing Indicator + Composer -->
				<div class="shrink-0 px-4 pt-1 pb-3">
					<div class="h-4 pb-0.5 text-label text-text-3">
						{#if botThinkingName}
							<span class="inline-flex items-center gap-1.5 text-accent">
								<Sparkles size={11} class="animate-pulse" />
								<span>{botThinkingName} is thinking…</span>
							</span>
						{:else if typingNames.length > 0}
							<span>{typingNames.join(', ')} {typingNames.length === 1 ? 'is' : 'are'} typing…</span>
						{/if}
					</div>
					<ChatComposer
						{channelId}
						{channelLabel}
						members={ws.members}
						channels={chatUi.overview.channels}
						issues={pm.issues}
						google={pm.google}
						onSent={() => {
							initialUnreadWatermark = 0;
							void loadMessages({ scrollBottom: true });
							void refreshChatOverview();
						}}
					/>
				</div>

			<!-- TAB 2: LINKED ISSUES (Project & Team Channels) -->
			{:else if activeTab === 'issues'}
				<div class="min-h-0 flex-1 overflow-y-auto p-5">
					<div class="mb-4 flex items-center justify-between gap-2">
						<div>
							<h2 class="text-ui font-semibold text-text">
								{linkedProject ? `${linkedProject.key} · ${linkedProject.name} issues` : `${linkedTeam?.name} team issues`}
							</h2>
							<p class="text-caption text-text-3">Click any issue to inspect or update without leaving Chat.</p>
						</div>
						<button
							type="button"
							onclick={() => openNewIssue({ projectId: linkedProject?.id ?? pm.projects[0]?.id })}
							class="inline-flex h-8 items-center gap-1.5 rounded-sm bg-accent px-3 text-caption font-medium text-accent-ink"
						>
							<Plus size={13} /> New issue
						</button>
					</div>

					<div class="divide-y divide-border overflow-hidden rounded-md border border-border bg-surface">
						{#each linkedIssues as iss (iss.id)}
							<button
								type="button"
								onclick={() => openIssue(iss.id)}
								class="flex w-full items-center gap-2.5 px-4 py-2.5 text-left transition-colors hover:bg-surface-2/50"
							>
								<StatusIcon status={iss.status} size={14} />
								<span class="shrink-0 font-mono text-label text-text-3">{iss.key}</span>
								<span class="min-w-0 flex-1 truncate text-ui text-text">{iss.title}</span>
								<PriorityIcon priority={iss.priority} size={13} />
								<span class="hidden shrink-0 text-caption text-text-3 sm:inline">
									{iss.assigneeId ? memberName(ws, iss.assigneeId) : 'Unassigned'}
								</span>
							</button>
						{:else}
							<p class="px-4 py-8 text-center text-caption text-text-3">No issues linked here yet.</p>
						{/each}
					</div>
				</div>

			<!-- TAB 3: FILES & LINKS -->
			{:else if activeTab === 'files'}
				<div class="min-h-0 flex-1 overflow-y-auto p-5">
					<div class="mx-auto flex max-w-4xl flex-col gap-6">
						<section>
							<h2 class="mb-3 text-ui font-semibold text-text">Images & attachments ({filesData.attachments.length})</h2>
							{#if filesData.attachments.length === 0}
								<p class="rounded-md border border-border bg-surface px-4 py-6 text-center text-caption text-text-3">
									Screenshots and Google Drive files shared in {channelLabel} automatically show up here.
								</p>
							{:else}
								<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
									{#each filesData.attachments as att (att.id)}
										{#if att.fileKind === 'image' || att.mimeType.startsWith('image/')}
											<button
												type="button"
												onclick={() => (chatUi.lightbox = { url: att.url, title: att.title })}
												class="overflow-hidden rounded-md border border-border bg-surface text-left hover:border-border-strong"
											>
												<img src={att.url} alt={att.title} class="h-36 w-full object-cover" />
												<div class="px-3 py-2">
													<p class="truncate text-caption font-medium text-text">{att.title}</p>
													<p class="font-mono text-[10px] text-text-3">{formatBytes(att.sizeBytes)} · {timeAgo(att.createdAt)}</p>
												</div>
											</button>
										{:else}
											<a
												href={att.url}
												target="_blank"
												rel="noopener noreferrer"
												class="flex items-center gap-3 rounded-md border border-border bg-surface p-3 hover:border-border-strong"
											>
												<FileKindIcon kind={att.fileKind} size="md" />
												<div class="min-w-0 flex-1">
													<p class="truncate text-caption font-medium text-text">{att.title}</p>
													<p class="font-mono text-[10px] text-text-3">{att.driveFileId ? 'Google Drive' : att.fileKind.toUpperCase()} · {timeAgo(att.createdAt)}</p>
												</div>
												<ExternalLink size={13} class="shrink-0 text-text-3" />
											</a>
										{/if}
									{/each}
								</div>
							{/if}
						</section>

						<section>
							<h2 class="mb-3 text-ui font-semibold text-text">Shared links ({filesData.links.length})</h2>
							{#if filesData.links.length === 0}
								<p class="rounded-md border border-border bg-surface px-4 py-6 text-center text-caption text-text-3">No links shared yet.</p>
							{:else}
								<div class="divide-y divide-border overflow-hidden rounded-md border border-border bg-surface">
									{#each filesData.links as lk (lk.url + lk.messageId)}
										<a
											href={lk.url}
											target="_blank"
											rel="noopener noreferrer"
											class="flex items-start gap-3 px-4 py-3 hover:bg-surface-2/40"
										>
											<Link2 size={14} class="mt-0.5 shrink-0 text-accent" />
											<div class="min-w-0 flex-1">
												<p class="truncate text-caption font-medium text-accent">{lk.url}</p>
												<p class="truncate text-label text-text-3">{lk.snippet}</p>
											</div>
											<span class="shrink-0 font-mono text-label text-text-3">{timeAgo(lk.createdAt)}</span>
										</a>
									{/each}
								</div>
							{/if}
						</section>
					</div>
				</div>

			<!-- TAB 4: PINS -->
			{:else if activeTab === 'pins'}
				<div class="min-h-0 flex-1 overflow-y-auto py-4">
					{#if pinnedMsgs.length === 0}
						<p class="px-5 py-8 text-center text-caption text-text-3">No pinned messages yet. Hover any decision and click the pin icon.</p>
					{:else}
						{#each pinnedMsgs as pmMsg (pmMsg.id)}
							<ChatMessageItem
								message={pmMsg}
								members={ws.members}
								issues={pm.issues}
								{meId}
								{isAdmin}
								defaultProjectId={linkedProject?.id ?? pm.projects[0]?.id ?? null}
								onOpenThread={openThread}
								onMutated={() => void loadPins()}
							/>
						{/each}
					{/if}
				</div>
			{/if}
		</div>

		<!-- Right Contextual Panel: Thread / Search / Channel Info -->
		{#if rightPanel?.kind === 'thread'}
			<ChatThreadPanel
				{channelId}
				{channelLabel}
				parentId={rightPanel.parentId}
				defaultProjectId={linkedProject?.id ?? pm.projects[0]?.id ?? null}
				members={ws.members}
				channels={chatUi.overview.channels}
				issues={pm.issues}
				google={pm.google}
				{meId}
				{isAdmin}
				onClose={() => {
					rightPanel = null;
					if (page.url.searchParams.has('thread')) goto(`/chat/${channelId}`, { replaceState: true });
				}}
				onParentChanged={() => void loadMessages({ scrollBottom: false })}
			/>
		{:else if rightPanel?.kind === 'search'}
			<aside class="flex h-full w-full shrink-0 flex-col border-l border-border bg-bg md:w-96">
				<div class="flex h-12 shrink-0 items-center justify-between border-b border-border px-4">
					<h3 class="text-ui font-semibold text-text">Search messages</h3>
					<button type="button" onclick={() => (rightPanel = null)} class="rounded-sm p-1 text-text-3 hover:bg-surface-2 hover:text-text"><X size={16} /></button>
				</div>
				<form onsubmit={runSearch} class="border-b border-border p-3">
					<input
						bind:value={searchQuery}
						placeholder="Search… (supports from:@name has:file has:link)"
						class="w-full rounded-sm border border-border bg-surface px-2.5 py-1.5 text-caption outline-none focus:border-accent"
					/>
					<p class="mt-1 text-label text-text-3">Tip: add <code class="font-mono">in:general</code> to search another channel.</p>
				</form>
				<div class="min-h-0 flex-1 overflow-y-auto divide-y divide-border">
					{#if searching}
						<p class="px-4 py-6 text-center text-caption text-text-3">Searching…</p>
					{:else if searchResults.length === 0}
						<p class="px-4 py-6 text-center text-caption text-text-3">
							{searchQuery.trim() ? 'No matching messages.' : 'Type a keyword, issue key (KAN-44), or filter and press Enter.'}
						</p>
					{:else}
						{#each searchResults as sr (sr.id)}
							{@const srAuthor = sr.botName ?? (sr.authorId ? memberName(ws, sr.authorId) : 'Teammate')}
							<button
								type="button"
								onclick={() => {
									if (sr.channelId !== channelId) goto(`/chat/${sr.channelId}${sr.parentId ? `?thread=${sr.parentId}` : ''}`);
									else if (sr.parentId) rightPanel = { kind: 'thread', parentId: sr.parentId };
								}}
								class="flex w-full flex-col gap-1 px-4 py-3 text-left hover:bg-surface-2/50"
							>
								<div class="flex items-center justify-between text-label text-text-3">
									<span class="font-semibold text-text">{srAuthor}</span>
									<span class="font-mono">{timeAgo(sr.createdAt)}</span>
								</div>
								<p class="line-clamp-3 text-caption text-text-2">{messageSnippet(sr.body, sr.attachments.length)}</p>
							</button>
						{/each}
					{/if}
				</div>
			</aside>
		{:else if rightPanel?.kind === 'info'}
			<aside class="flex h-full w-full shrink-0 flex-col border-l border-border bg-bg md:w-84">
				<div class="flex h-12 shrink-0 items-center justify-between border-b border-border px-4">
					<h3 class="text-ui font-semibold text-text">Channel details</h3>
					<button type="button" onclick={() => (rightPanel = null)} class="rounded-sm p-1 text-text-3 hover:bg-surface-2 hover:text-text"><X size={16} /></button>
				</div>
				<div class="min-h-0 flex-1 space-y-5 overflow-y-auto p-4">
					<div>
						<span class="font-mono text-label text-text-3 uppercase">About</span>
						<p class="mt-1 text-caption text-text-2">{channel.topic || channel.description || 'No topic set yet.'}</p>
						{#if channel.kind === 'public' || channel.kind === 'private'}
							<button
								type="button"
								onclick={() => {
									topicDraft = channel.topic;
									editingTopic = true;
								}}
								class="mt-1.5 text-caption text-accent hover:underline"
							>
								Edit topic
							</button>
						{/if}
					</div>

					<div>
						<span class="font-mono text-label text-text-3 uppercase">Members ({channel.memberIds.length})</span>
						<div class="mt-2 flex flex-col gap-1">
							{#each channel.memberIds as mid (mid)}
								{@const m = ws.members.find((x) => x.id === mid)}
								{#if m}
									<div class="flex items-center gap-2 rounded-sm px-2 py-1.5 text-caption">
										<span class="relative inline-flex size-6 items-center justify-center rounded-xs bg-surface-2 font-mono text-[10px] font-semibold">
											{m.name.slice(0, 1).toUpperCase()}
											{#if onlineSet.has(m.id)}
												<span class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full border border-bg bg-accent"></span>
											{/if}
										</span>
										<span class="min-w-0 flex-1 truncate text-text">{m.name}</span>
										{#if onlineSet.has(m.id)}<span class="text-[10px] text-accent">Online</span>{/if}
									</div>
								{/if}
							{/each}
						</div>

						{#if channel.kind === 'public' || channel.kind === 'private'}
							{@const missing = ws.members.filter((m) => m.active && !channel.memberIds.includes(m.id))}
							{#if missing.length > 0}
								<div class="mt-3 border-t border-border pt-3">
									<span class="font-mono text-label text-text-3 uppercase">Add member</span>
									<div class="mt-1.5 flex flex-wrap gap-1.5">
										{#each missing as m (m.id)}
											<button
												type="button"
												onclick={() => addMemberToChannel(m.id)}
												class="rounded-full border border-border bg-surface px-2.5 py-0.5 text-caption text-text-2 hover:border-accent hover:text-text"
											>
												+ {m.name}
											</button>
										{/each}
									</div>
								</div>
							{/if}
						{/if}
					</div>
				</div>
			</aside>
		{/if}
	</div>
{/if}
