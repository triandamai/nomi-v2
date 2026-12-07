<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Bookmark, CheckCheck, Hash, Inbox, Lock, MessageSquareText } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { channelDisplayName, messageSnippet } from '$lib/domain/chat';
	import type { ChatMessage } from '$lib/domain/types';
	import { toast } from '$lib/ui/client.svelte';
	import { timeAgo } from '$lib/ui/ws';
	import { chatUi, getPreferredChatHref, refreshChatOverview } from '$lib/ui/chat/chat.svelte';

	let { data } = $props();

	const ws = $derived(data.ws);
	const meId = $derived(data.user.memberId);
	const view = $derived(page.url.searchParams.get('view') as 'threads' | 'unreads' | 'saved' | null);

	let threads = $state<ChatMessage[]>([]);
	let saved = $state<ChatMessage[]>([]);
	let loading = $state(false);

	const channels = $derived(chatUi.overview.channels);
	const unreadChannels = $derived(channels.filter((c) => c.unreadCount > 0));

	$effect(() => {
		if (!view) {
			const dest = getPreferredChatHref();
			if (dest !== '/chat') goto(dest, { replaceState: true });
			return;
		}
		loading = true;
		if (view === 'threads') {
			void fetch('/api/chat/threads')
				.then((r) => (r.ok ? r.json() : { threads: [] }))
				.then((j: { threads: ChatMessage[] }) => (threads = j.threads ?? []))
				.finally(() => (loading = false));
		} else if (view === 'saved') {
			void fetch('/api/chat/saved')
				.then((r) => (r.ok ? r.json() : { messages: [] }))
				.then((j: { messages: ChatMessage[] }) => (saved = j.messages ?? []))
				.finally(() => (loading = false));
		} else {
			loading = false;
		}
	});

	function channelTitle(channelId: number): string {
		const ch = channels.find((c) => c.id === channelId);
		if (!ch) return 'Channel';
		const name = channelDisplayName(ch, ws.members, meId);
		return ch.kind === 'public' || ch.kind === 'private' ? `#${name}` : name;
	}

	function authorLabel(m: ChatMessage): string {
		if (m.botName) return m.botName;
		return ws.members.find((x) => x.id === m.authorId)?.name ?? 'Teammate';
	}

	async function markAllRead() {
		await Promise.all(
			unreadChannels.map((c) =>
				fetch(`/api/chat/channels/${c.id}/prefs`, {
					method: 'POST',
					headers: { 'content-type': 'application/json' },
					body: JSON.stringify({ markRead: true }),
				}),
			),
		);
		await refreshChatOverview();
		toast('Marked all channels as read');
	}
</script>

<svelte:head>
	<title>{view === 'threads' ? 'Threads' : view === 'unreads' ? 'Unreads' : view === 'saved' ? 'Saved' : 'Chat'} · Nomi Portal</title>
</svelte:head>

<div class="flex h-full min-h-0 flex-col overflow-hidden bg-bg">
	<header class="flex h-12 shrink-0 items-center justify-between border-b border-border px-5">
		<div class="flex items-center gap-2">
			{#if view === 'threads'}
				<MessageSquareText size={16} class="text-accent" />
				<h1 class="text-ui font-semibold">Threads</h1>
			{:else if view === 'unreads'}
				<Inbox size={16} class="text-accent" />
				<h1 class="text-ui font-semibold">Unreads</h1>
			{:else if view === 'saved'}
				<Bookmark size={16} class="text-accent" />
				<h1 class="text-ui font-semibold">Saved messages</h1>
			{:else}
				<h1 class="text-ui font-semibold">Nomi Chat</h1>
			{/if}
		</div>

		{#if view === 'unreads' && unreadChannels.length > 0}
			<Button variant="secondary" iconStart={CheckCheck} label="Mark all read" onclick={markAllRead} />
		{/if}
	</header>

	<div class="min-h-0 flex-1 overflow-y-auto px-5 py-5">
		<div class="mx-auto max-w-3xl">
			{#if view === 'threads'}
				{#if loading}
					<p class="py-10 text-center text-caption text-text-3">Loading threads…</p>
				{:else if threads.length === 0}
					<div class="rounded-md border border-border bg-surface p-8 text-center">
						<p class="text-ui font-medium text-text">No active threads yet</p>
						<p class="mt-1 text-caption text-text-3">Reply to any message in a channel to start a focused thread.</p>
					</div>
				{:else}
					<div class="flex flex-col gap-3">
						{#each threads as t (t.id)}
							<a
								href="/chat/{t.channelId}?thread={t.id}"
								class="flex flex-col gap-1.5 rounded-md border border-border bg-surface p-4 transition-colors hover:border-border-strong hover:bg-surface-2/40"
							>
								<div class="flex items-center justify-between gap-2 text-caption">
									<span class="font-medium text-accent">{channelTitle(t.channelId)}</span>
									<span class="font-mono text-label text-text-3">{t.replyCount} {t.replyCount === 1 ? 'reply' : 'replies'} · {timeAgo(t.lastReplyAt ?? t.createdAt)}</span>
								</div>
								<p class="text-ui text-text">
									<span class="font-semibold">{authorLabel(t)}:</span> {messageSnippet(t.body, t.attachments.length)}
								</p>
							</a>
						{/each}
					</div>
				{/if}
			{:else if view === 'unreads'}
				{#if unreadChannels.length === 0}
					<div class="rounded-md border border-border bg-surface p-8 text-center">
						<p class="text-ui font-medium text-text">All caught up</p>
						<p class="mt-1 text-caption text-text-3">You have no unread channels or direct messages.</p>
					</div>
				{:else}
					<div class="divide-y divide-border overflow-hidden rounded-md border border-border bg-surface">
						{#each unreadChannels as ch (ch.id)}
							{@const label = channelDisplayName(ch, ws.members, meId)}
							<a href="/chat/{ch.id}" class="flex items-center gap-3 px-4 py-3 transition-colors hover:bg-surface-2/40">
								<span class="inline-flex size-7 shrink-0 items-center justify-center rounded-sm bg-surface-2 text-text-2">
									{#if ch.kind === 'private'}<Lock size={13} />{:else if ch.kind === 'public'}<Hash size={13} />{:else}{label.slice(0, 1).toUpperCase()}{/if}
								</span>
								<div class="min-w-0 flex-1">
									<p class="truncate text-ui font-semibold text-text">{ch.kind === 'public' || ch.kind === 'private' ? `#${label}` : label}</p>
									{#if ch.lastMessageBody}
										<p class="truncate text-caption text-text-3">{ch.lastMessageBody}</p>
									{/if}
								</div>
								<span class="rounded-full bg-accent px-2 py-0.5 font-mono text-label font-semibold text-accent-ink">{ch.unreadCount}</span>
							</a>
						{/each}
					</div>
				{/if}
			{:else if view === 'saved'}
				{#if loading}
					<p class="py-10 text-center text-caption text-text-3">Loading saved messages…</p>
				{:else if saved.length === 0}
					<div class="rounded-md border border-border bg-surface p-8 text-center">
						<p class="text-ui font-medium text-text">No saved messages</p>
						<p class="mt-1 text-caption text-text-3">Hover any message and click the bookmark icon to keep key decisions handy.</p>
					</div>
				{:else}
					<div class="flex flex-col gap-3">
						{#each saved as m (m.id)}
							<a
								href="/chat/{m.channelId}{m.parentId ? `?thread=${m.parentId}` : ''}"
								class="flex flex-col gap-1.5 rounded-md border border-border bg-surface p-4 transition-colors hover:border-border-strong"
							>
								<div class="flex items-center justify-between text-caption">
									<span class="font-medium text-accent">{channelTitle(m.channelId)}</span>
									<span class="font-mono text-label text-text-3">{timeAgo(m.createdAt)}</span>
								</div>
								<p class="text-ui text-text">
									<span class="font-semibold">{authorLabel(m)}:</span> {messageSnippet(m.body, m.attachments.length)}
								</p>
							</a>
						{/each}
					</div>
				{/if}
			{:else}
				<div class="rounded-md border border-border bg-surface p-8 text-center">
					<p class="text-ui font-medium text-text">Pick a channel from the sidebar to start chatting</p>
				</div>
			{/if}
		</div>
	</div>
</div>
