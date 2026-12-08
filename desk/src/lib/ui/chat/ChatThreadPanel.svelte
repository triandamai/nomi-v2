<script lang="ts">
	import { Sparkles, X } from '@lucide/svelte';
	import type { ChatChannelSummary, ChatMessage, GoogleConnectionInfo, Issue, Member } from '$lib/domain/types';
	import ChatComposer from './ChatComposer.svelte';
	import ChatMessageItem from './ChatMessageItem.svelte';
	import { getBotThinking, getTypingMemberIds, onChatEvent } from './chat.svelte';

	let {
		channelId,
		channelLabel,
		parentId,
		defaultProjectId = null,
		members,
		channels,
		issues,
		google,
		meId,
		isAdmin = false,
		onClose,
		onParentChanged,
	}: {
		channelId: number;
		channelLabel: string;
		parentId: number;
		defaultProjectId?: number | null;
		members: Member[];
		channels: ChatChannelSummary[];
		issues: Issue[];
		google: GoogleConnectionInfo;
		meId: number | null;
		isAdmin?: boolean;
		onClose: () => void;
		onParentChanged?: () => void;
	} = $props();

	let messages = $state<ChatMessage[]>([]);
	let loading = $state(true);
	let scroller = $state<HTMLDivElement | null>(null);

	const parentMsg = $derived(messages.find((m) => m.id === parentId) ?? null);
	const replies = $derived(messages.filter((m) => m.id !== parentId));
	const typingNames = $derived(
		getTypingMemberIds(channelId, parentId, meId)
			.map((id) => members.find((m) => m.id === id)?.name)
			.filter(Boolean) as string[],
	);
	const botThinkingName = $derived(getBotThinking(channelId, parentId));

	async function loadThread(scrollBottom = false) {
		const res = await fetch(`/api/chat/channels/${channelId}/messages?parentId=${parentId}&limit=100`);
		if (res.ok) {
			const json = (await res.json()) as { messages: ChatMessage[] };
			messages = json.messages;
			if (scrollBottom) {
				requestAnimationFrame(() => {
					if (scroller) scroller.scrollTop = scroller.scrollHeight;
				});
			}
		}
		loading = false;
	}

	$effect(() => {
		channelId;
		parentId;
		loading = true;
		void loadThread(true);
	});

	$effect(() => {
		const cid = channelId;
		const pid = parentId;
		return onChatEvent((ev) => {
			if (ev.type === 'typing' || ev.type === 'presence' || ev.type === 'channel:update' || ev.type === 'bot:thinking' || ev.type === 'call:update') return;
			if (ev.channelId === cid && (ev.parentId === pid || ev.messageId === pid)) {
				void loadThread(ev.type === 'message:new');
			}
		});
	});
</script>

<aside class="flex h-full w-full shrink-0 flex-col border-l border-border bg-bg md:w-96">
	<div class="flex h-12 shrink-0 items-center justify-between border-b border-border px-4">
		<div class="min-w-0">
			<h3 class="text-ui font-semibold text-text">Thread</h3>
			<p class="truncate text-label text-text-3">{channelLabel}</p>
		</div>
		<button type="button" onclick={onClose} aria-label="Close thread" class="rounded-sm p-1 text-text-3 hover:bg-surface-2 hover:text-text">
			<X size={16} />
		</button>
	</div>

	<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto py-3">
		{#if loading}
			<p class="px-4 py-6 text-center text-caption text-text-3">Loading thread…</p>
		{:else if parentMsg}
			<ChatMessageItem
				message={parentMsg}
				inThread
				{members}
				{issues}
				{meId}
				{isAdmin}
				{defaultProjectId}
				onMutated={() => {
					void loadThread(false);
					onParentChanged?.();
				}}
			/>

			<div class="my-3 flex items-center gap-3 px-4">
				<span class="font-mono text-label text-text-3">
					{replies.length} {replies.length === 1 ? 'reply' : 'replies'}
				</span>
				<span class="h-px flex-1 bg-border"></span>
			</div>

			{#each replies as reply, idx (reply.id)}
				{@const prev = replies[idx - 1]}
				{@const grouped = Boolean(
					prev &&
						prev.authorId === reply.authorId &&
						prev.botName === reply.botName &&
						new Date(reply.createdAt).getTime() - new Date(prev.createdAt).getTime() < 5 * 60_000,
				)}
				<ChatMessageItem
					message={reply}
					{grouped}
					inThread
					{members}
					{issues}
					{meId}
					{isAdmin}
					{defaultProjectId}
					onMutated={() => {
						void loadThread(false);
						onParentChanged?.();
					}}
				/>
			{/each}
		{:else}
			<p class="px-4 py-6 text-center text-caption text-text-3">Thread message was deleted.</p>
		{/if}
	</div>

	<div class="shrink-0 border-t border-border p-3">
		{#if botThinkingName}
			<p class="mb-1.5 flex items-center gap-1.5 text-label text-accent">
				<Sparkles size={11} class="animate-pulse" />
				<span>{botThinkingName} is thinking…</span>
			</p>
		{:else if typingNames.length > 0}
			<p class="mb-1.5 text-label text-text-3">{typingNames.join(', ')} {typingNames.length === 1 ? 'is' : 'are'} typing…</p>
		{/if}
		<ChatComposer
			{channelId}
			{channelLabel}
			{parentId}
			{members}
			{channels}
			{issues}
			{google}
			onSent={() => {
				void loadThread(true);
				onParentChanged?.();
			}}
		/>
	</div>
</aside>
