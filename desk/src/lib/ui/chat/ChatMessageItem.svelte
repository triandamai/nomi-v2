<script lang="ts">
	import {
		Bookmark,
		ExternalLink,
		ListPlus,
		MessageSquareText,
		Pencil,
		Pin,
		SmilePlus,
		Sparkles,
		Trash2,
	} from '@lucide/svelte';
	import { formatChatTime, QUICK_REACTIONS } from '$lib/domain/chat';
	import type { ChatMessage, Issue, Member } from '$lib/domain/types';
	import { openIssue, toast } from '$lib/ui/client.svelte';
	import FileKindIcon from '$lib/ui/pm/FileKindIcon.svelte';
	import PriorityIcon from '$lib/ui/pm/PriorityIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import { timeAgo } from '$lib/ui/ws';
	import CallCard from './CallCard.svelte';
	import { chatUi } from './chat.svelte';
	import { formatBytes } from './image-compress';

	let {
		message,
		grouped = false,
		inThread = false,
		members,
		issues,
		meId,
		isAdmin = false,
		defaultProjectId = null,
		onOpenThread,
		onMutated,
	}: {
		message: ChatMessage;
		grouped?: boolean;
		inThread?: boolean;
		members: Member[];
		issues: Issue[];
		meId: number | null;
		isAdmin?: boolean;
		defaultProjectId?: number | null;
		onOpenThread?: (parent: ChatMessage) => void;
		onMutated?: () => void;
	} = $props();

	let editing = $state(false);
	let editBody = $state('');
	let emojiOpen = $state(false);
	let saving = $state(false);

	const author = $derived(message.authorId ? members.find((m) => m.id === message.authorId) ?? null : null);
	const authorName = $derived(message.botName ?? author?.name ?? 'Teammate');
	const onlineSet = $derived(new Set(chatUi.overview.onlineMemberIds));
	const isOnline = $derived(Boolean(message.authorId && onlineSet.has(message.authorId)));
	const canModify = $derived(Boolean((message.authorId && message.authorId === meId) || isAdmin));

	const issueByKey = $derived.by(() => {
		const m = new Map<string, Issue>();
		for (const i of issues) m.set(i.key.toUpperCase(), i);
		return m;
	});

	const referencedIssues = $derived.by(() => {
		const keys = message.metadata.issueKeys ?? [];
		const out: Issue[] = [];
		const seen = new Set<number>();
		for (const k of keys) {
			const found = issueByKey.get(k.toUpperCase());
			if (found && !seen.has(found.id)) {
				seen.add(found.id);
				out.push(found);
			}
		}
		return out;
	});

	const imageAttachments = $derived(message.attachments.filter((a) => a.fileKind === 'image' || a.mimeType.startsWith('image/')));
	const fileAttachments = $derived(message.attachments.filter((a) => a.fileKind !== 'image' && !a.mimeType.startsWith('image/')));

	function initials(name: string): string {
		return name
			.split(/\s+/)
			.slice(0, 2)
			.map((p) => p[0]?.toUpperCase() ?? '')
			.join('') || '?';
	}

	type Token =
		| { type: 'text'; value: string }
		| { type: 'bold'; value: string }
		| { type: 'italic'; value: string }
		| { type: 'strike'; value: string }
		| { type: 'code'; value: string }
		| { type: 'link'; label: string; href: string }
		| { type: 'issue'; key: string; issue: Issue | null }
		| { type: 'mention'; value: string };

	type Block =
		| { type: 'codeblock'; lang: string; content: string }
		| { type: 'quote'; lines: string[] }
		| { type: 'paragraph'; lines: string[] };

	function parseBlocks(raw: string): Block[] {
		const blocks: Block[] = [];
		const lines = raw.split('\n');
		let i = 0;
		while (i < lines.length) {
			const line = lines[i];
			if (line.trim().startsWith('```')) {
				const lang = line.trim().slice(3).trim();
				const codeLines: string[] = [];
				i++;
				while (i < lines.length && !lines[i].trim().startsWith('```')) {
					codeLines.push(lines[i]);
					i++;
				}
				i++;
				blocks.push({ type: 'codeblock', lang, content: codeLines.join('\n') });
				continue;
			}
			if (line.startsWith('>')) {
				const q: string[] = [];
				while (i < lines.length && lines[i].startsWith('>')) {
					q.push(lines[i].replace(/^>\s?/, ''));
					i++;
				}
				blocks.push({ type: 'quote', lines: q });
				continue;
			}
			const p: string[] = [];
			while (i < lines.length && !lines[i].trim().startsWith('```') && !lines[i].startsWith('>')) {
				p.push(lines[i]);
				i++;
			}
			blocks.push({ type: 'paragraph', lines: p });
		}
		return blocks;
	}

	const INLINE_RE =
		/(`[^`\n]+`|\*\*[^*\n]+\*\*|~~[^~\n]+~~|\*[^*\n]+\*|\[([^\]]+)\]\((https?:\/\/[^)\s]+|\/[^)\s]+)\)|https?:\/\/[^\s<>()]+|\b[A-Z]{2,8}-\d{1,5}\b|@[A-Za-z0-9_.-]+)/g;

	function tokenizeInline(line: string): Token[] {
		const out: Token[] = [];
		let last = 0;
		for (const m of line.matchAll(INLINE_RE)) {
			const idx = m.index ?? 0;
			if (idx > last) out.push({ type: 'text', value: line.slice(last, idx) });
			const full = m[0];
			if (full.startsWith('`') && full.endsWith('`')) {
				out.push({ type: 'code', value: full.slice(1, -1) });
			} else if (full.startsWith('**') && full.endsWith('**')) {
				out.push({ type: 'bold', value: full.slice(2, -2) });
			} else if (full.startsWith('~~') && full.endsWith('~~')) {
				out.push({ type: 'strike', value: full.slice(2, -2) });
			} else if (full.startsWith('*') && full.endsWith('*')) {
				out.push({ type: 'italic', value: full.slice(1, -1) });
			} else if (m[2] && m[3]) {
				out.push({ type: 'link', label: m[2], href: m[3] });
			} else if (/^https?:\/\//i.test(full)) {
				const clean = full.replace(/[.,;:!?)]+$/, '');
				out.push({ type: 'link', label: clean, href: clean });
				const trail = full.slice(clean.length);
				if (trail) out.push({ type: 'text', value: trail });
			} else if (/^[A-Z]{2,8}-\d{1,5}$/.test(full)) {
				const found = issueByKey.get(full.toUpperCase()) ?? null;
				if (found) out.push({ type: 'issue', key: found.key, issue: found });
				else out.push({ type: 'text', value: full });
			} else if (full.startsWith('@')) {
				out.push({ type: 'mention', value: full });
			} else {
				out.push({ type: 'text', value: full });
			}
			last = idx + full.length;
		}
		if (last < line.length) out.push({ type: 'text', value: line.slice(last) });
		return out;
	}

	const blocks = $derived(parseBlocks(message.body));

	async function react(emoji: string) {
		emojiOpen = false;
		await fetch(`/api/chat/messages/${message.id}/reactions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ emoji }),
		});
		onMutated?.();
	}

	async function togglePin() {
		await fetch(`/api/chat/messages/${message.id}`, {
			method: 'PATCH',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ pinned: !message.pinnedAt }),
		});
		toast(message.pinnedAt ? 'Unpinned message' : 'Pinned to channel');
		onMutated?.();
	}

	async function toggleSave() {
		const res = await fetch(`/api/chat/messages/${message.id}/save`, { method: 'POST' });
		if (res.ok) {
			const j = (await res.json()) as { saved: boolean };
			toast(j.saved ? 'Saved message' : 'Removed from saved');
			onMutated?.();
		}
	}

	function startEdit() {
		editBody = message.body;
		editing = true;
	}

	async function saveEdit() {
		if (!editBody.trim()) return;
		saving = true;
		try {
			const res = await fetch(`/api/chat/messages/${message.id}`, {
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ body: editBody.trim() }),
			});
			if (res.ok) {
				editing = false;
				onMutated?.();
			}
		} finally {
			saving = false;
		}
	}

	async function removeMessage() {
		if (!confirm('Delete this message?')) return;
		const res = await fetch(`/api/chat/messages/${message.id}`, { method: 'DELETE' });
		if (res.ok) onMutated?.();
	}
</script>

<div
	class={[
		'group relative flex gap-3 px-4 transition-colors hover:bg-surface/70',
		grouped ? 'py-0.5' : 'pt-2.5 pb-1',
		message.pinnedAt && 'bg-warning-bg/15',
	]}
>
	<!-- Left Gutter: Avatar or Hover Timestamp -->
	{#if grouped}
		<div class="w-9 shrink-0 pt-0.5 text-right font-mono text-[10px] text-text-3 opacity-0 select-none group-hover:opacity-100">
			{formatChatTime(message.createdAt).replace(/\s?[AP]M$/, '')}
		</div>
	{:else}
		<div class="relative mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-sm bg-surface-2 font-mono text-caption font-semibold text-text-2">
			{#if message.botName}
				<Sparkles size={15} class="text-accent" />
			{:else}
				{#if author?.avatarUrl}
					<img src={author.avatarUrl} alt="" class="size-9 rounded-sm object-cover" />
				{:else}
					{initials(authorName)}
				{/if}
				{#if isOnline}
					<span class="absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full border-2 border-bg bg-accent"></span>
				{/if}
			{/if}
		</div>
	{/if}

	<!-- Main Message Body -->
	<div class="min-w-0 flex-1">
		{#if !grouped}
			<div class="mb-0.5 flex flex-wrap items-baseline gap-2">
				<span class="text-ui font-semibold text-text">{authorName}</span>
				{#if message.botName}
					<span class="rounded-xs bg-accent-bg/40 px-1.5 py-0.5 font-mono text-[10px] font-medium text-accent uppercase">Portal</span>
				{/if}
				<span class="font-mono text-label text-text-3">{formatChatTime(message.createdAt)}</span>
				{#if message.editedAt}
					<span class="text-label text-text-3">(edited)</span>
				{/if}
				{#if message.pinnedAt}
					<span class="inline-flex items-center gap-1 rounded-xs bg-warning-bg/40 px-1.5 py-0.5 text-[10px] font-medium text-warning">
						<Pin size={10} /> Pinned
					</span>
				{/if}
			</div>
		{/if}

		{#if editing}
			<div class="my-1 flex flex-col gap-2 rounded-sm border border-accent bg-bg p-2">
				<textarea
					bind:value={editBody}
					rows="3"
					onkeydown={(e) => {
						if (e.key === 'Enter' && !e.shiftKey) {
							e.preventDefault();
							void saveEdit();
						} else if (e.key === 'Escape') {
							editing = false;
						}
					}}
					class="w-full resize-none bg-transparent text-ui outline-none"
				></textarea>
				<div class="flex items-center justify-end gap-2 text-caption">
					<button type="button" onclick={() => (editing = false)} class="rounded-xs px-2 py-1 text-text-3 hover:bg-surface-2 hover:text-text">Cancel</button>
					<button type="button" disabled={saving} onclick={saveEdit} class="rounded-xs bg-accent px-2.5 py-1 font-medium text-accent-ink">
						{saving ? 'Saving…' : 'Save'}
					</button>
				</div>
			</div>
		{:else if message.metadata.call}
			<CallCard channelId={message.channelId} record={message.metadata.call} {members} />
		{:else if message.body}
			<div class="space-y-1.5 text-ui leading-relaxed text-text break-words">
				{#each blocks as blk, bi (bi)}
					{#if blk.type === 'codeblock'}
						<pre class="overflow-x-auto rounded-sm border border-border bg-surface p-2.5 font-mono text-caption text-text"><code>{blk.content}</code></pre>
					{:else if blk.type === 'quote'}
						<blockquote class="border-l-2 border-border-strong pl-3 text-text-2">
							{#each blk.lines as line, li (li)}
								<p>{line}</p>
							{/each}
						</blockquote>
					{:else}
						{#each blk.lines as line, li (li)}
							{#if line.trim() === ''}
								<div class="h-1"></div>
							{:else}
								<p>
									{#each tokenizeInline(line) as tok, ti (ti)}
										{#if tok.type === 'bold'}
											<strong class="font-semibold">{tok.value}</strong>
										{:else if tok.type === 'italic'}
											<em>{tok.value}</em>
										{:else if tok.type === 'strike'}
											<del class="text-text-3">{tok.value}</del>
										{:else if tok.type === 'code'}
											<code class="rounded-xs border border-border bg-surface-2 px-1 py-0.5 font-mono text-caption text-text">{tok.value}</code>
										{:else if tok.type === 'link'}
											<a
												href={tok.href}
												target={tok.href.startsWith('/') ? undefined : '_blank'}
												rel={tok.href.startsWith('/') ? undefined : 'noopener noreferrer'}
												class="text-accent underline decoration-accent/40 hover:decoration-accent"
											>
												{tok.label}
											</a>
										{:else if tok.type === 'mention'}
											<span class="rounded-xs bg-accent-bg/35 px-1 py-0.5 font-medium text-accent">{tok.value}</span>
										{:else if tok.type === 'issue' && tok.issue}
											{@const iss = tok.issue}
											<button
												type="button"
												onclick={() => openIssue(iss.id)}
												class="mx-0.5 inline-flex max-w-full items-center gap-1 rounded-xs border border-border-strong bg-surface px-1.5 py-0.5 align-baseline text-caption font-medium text-text transition-colors hover:border-accent"
											>
												<StatusIcon status={iss.status} size={11} />
												<span class="shrink-0 font-mono text-label text-text-2">{iss.key}</span>
												<span class="min-w-0 truncate">{iss.title}</span>
											</button>
										{:else if tok.type === 'text'}
											{tok.value}
										{:else}
											{tok.key}
										{/if}
									{/each}
								</p>
							{/if}
						{/each}
					{/if}
				{/each}
			</div>
		{/if}

		<!-- Live Issue Cards (when message references or created tracked issues) -->
		{#if referencedIssues.length > 0}
			<div class="mt-2 flex min-w-0 max-w-full flex-col gap-1.5">
				{#each referencedIssues.slice(0, 3) as iss (iss.id)}
					<button
						type="button"
						onclick={() => openIssue(iss.id)}
						class={[
							'flex min-w-0 max-w-full items-center gap-2 rounded-sm border border-border bg-surface px-2.5 py-1.5 text-left transition-colors hover:border-border-strong hover:bg-surface-2/60',
							inThread ? 'w-full' : 'w-full sm:w-auto sm:max-w-md',
						]}
					>
						<StatusIcon status={iss.status} size={13} />
						<span class="shrink-0 font-mono text-label font-medium text-text-3">{iss.key}</span>
						<span class="min-w-0 flex-1 truncate text-caption font-medium text-text">{iss.title}</span>
						<PriorityIcon priority={iss.priority} size={12} />
					</button>
				{/each}
			</div>
		{/if}

		<!-- Inline WhatsApp-Style Compressed Image Grid -->
		{#if imageAttachments.length > 0}
			<div class={['mt-2 grid max-w-xl gap-2', imageAttachments.length === 1 ? 'grid-cols-1' : 'grid-cols-2']}>
				{#each imageAttachments as att (att.id)}
					<button
						type="button"
						onclick={() => (chatUi.lightbox = { url: att.url, title: att.title })}
						class="group/img relative overflow-hidden rounded-md border border-border bg-surface text-left transition-colors hover:border-border-strong"
					>
						<img
							src={att.url}
							alt={att.title}
							loading="lazy"
							class={['w-full object-cover', imageAttachments.length === 1 ? 'max-h-80' : 'h-44']}
						/>
						<span class="absolute right-1.5 bottom-1.5 rounded-xs bg-black/70 px-1.5 py-0.5 font-mono text-[10px] text-white opacity-0 transition-opacity group-hover/img:opacity-100">
							{att.title}{#if att.sizeBytes} · {formatBytes(att.sizeBytes)}{/if}
						</span>
					</button>
				{/each}
			</div>
		{/if}

		<!-- Google Drive & Non-Image Attachments -->
		{#if fileAttachments.length > 0}
			<div class="mt-2 flex flex-wrap gap-2">
				{#each fileAttachments as att (att.id)}
					<a
						href={att.url}
						target="_blank"
						rel="noopener noreferrer"
						class="flex max-w-xs items-center gap-2.5 rounded-sm border border-border bg-surface px-3 py-2 transition-colors hover:border-border-strong hover:bg-surface-2/50"
					>
						<FileKindIcon kind={att.fileKind} size="sm" />
						<span class="min-w-0 flex-1">
							<span class="block truncate text-caption font-medium text-text">{att.title}</span>
							<span class="block font-mono text-[10px] text-text-3">
								{att.driveFileId ? 'Google Drive' : att.fileKind.toUpperCase()}{#if att.sizeBytes} · {formatBytes(att.sizeBytes)}{/if}
							</span>
						</span>
						<ExternalLink size={12} class="shrink-0 text-text-3" />
					</a>
				{/each}
			</div>
		{/if}

		<!-- Emoji Reactions Row -->
		{#if Object.keys(message.reactions).length > 0}
			<div class="mt-1.5 flex flex-wrap items-center gap-1">
				{#each Object.entries(message.reactions) as [emoji, who] (emoji)}
					{@const mine = meId != null && who.includes(meId)}
					<button
						type="button"
						onclick={() => react(emoji)}
						title={who.map((id) => members.find((m) => m.id === id)?.name ?? 'Member').join(', ')}
						class={[
							'inline-flex h-6 items-center gap-1 rounded-full border px-2 text-caption transition-colors',
							mine ? 'border-accent bg-accent-bg/30 text-text' : 'border-border bg-surface text-text-2 hover:border-border-strong',
						]}
					>
						<span>{emoji}</span>
						<span class="font-mono text-[11px]">{who.length}</span>
					</button>
				{/each}
			</div>
		{/if}

		<!-- Thread Reply Bar (main stream only) -->
		{#if !inThread && message.replyCount > 0 && onOpenThread}
			<button
				type="button"
				onclick={() => onOpenThread(message)}
				class="mt-1.5 inline-flex items-center gap-2 rounded-sm border border-transparent px-2 py-1 text-caption transition-colors hover:border-border hover:bg-surface"
			>
				<span class="flex -space-x-1">
					{#each message.replyAuthorIds.slice(0, 3) as rid (rid)}
						{@const rm = members.find((m) => m.id === rid)}
						{#if rm?.avatarUrl}
							<img src={rm.avatarUrl} alt="" class="size-5 rounded-xs border border-bg object-cover" />
						{:else}
							<span class="inline-flex size-5 items-center justify-center rounded-xs border border-bg bg-surface-2 font-mono text-[9px] font-semibold text-text-2">
								{initials(rm?.name ?? '?')}
							</span>
						{/if}
					{/each}
				</span>
				<span class="font-medium text-accent hover:underline">
					{message.replyCount} {message.replyCount === 1 ? 'reply' : 'replies'}
				</span>
				{#if message.lastReplyAt}
					<span class="text-label text-text-3">Last reply {timeAgo(message.lastReplyAt)}</span>
				{/if}
			</button>
		{/if}
	</div>

	<!-- Slack-Style Floating Hover Action Bar -->
	{#if !editing}
		<div class="pointer-events-none absolute -top-3 right-3 z-10 flex items-center gap-0.5 rounded-sm border border-border-strong bg-surface p-0.5 opacity-0 shadow-sm transition-opacity group-hover:pointer-events-auto group-hover:opacity-100">
			{#each QUICK_REACTIONS.slice(0, 3) as e (e)}
				<button
					type="button"
					onclick={() => react(e)}
					title="React with {e}"
					class="inline-flex size-6.5 items-center justify-center rounded-xs text-caption hover:bg-surface-2"
				>
					{e}
				</button>
			{/each}
			<div class="relative">
				<button
					type="button"
					onclick={() => (emojiOpen = !emojiOpen)}
					title="More reactions"
					class="inline-flex size-6.5 items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-text"
				>
					<SmilePlus size={13} />
				</button>
				{#if emojiOpen}
					<div class="absolute right-0 z-20 mt-1 flex items-center gap-0.5 rounded-sm border border-border-strong bg-surface p-1 shadow-float">
						{#each QUICK_REACTIONS as e (e)}
							<button type="button" onclick={() => react(e)} class="inline-flex size-7 items-center justify-center rounded-xs hover:bg-surface-2">{e}</button>
						{/each}
					</div>
				{/if}
			</div>

			{#if !inThread && onOpenThread}
				<button
					type="button"
					onclick={() => onOpenThread(message)}
					title="Reply in thread"
					class="inline-flex size-6.5 items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-text"
				>
					<MessageSquareText size={13} />
				</button>
			{/if}

			<button
				type="button"
				onclick={() => (chatUi.issueFromMessage = { message, defaultProjectId })}
				title="Turn into Portal issue"
				class="inline-flex size-6.5 items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-accent"
			>
				<ListPlus size={13} />
			</button>

			<button
				type="button"
				onclick={toggleSave}
				title={message.saved ? 'Remove from saved' : 'Save message'}
				class={['inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2', message.saved ? 'text-accent' : 'text-text-2 hover:text-text']}
			>
				<Bookmark size={13} fill={message.saved ? 'currentColor' : 'none'} />
			</button>

			<button
				type="button"
				onclick={togglePin}
				title={message.pinnedAt ? 'Unpin' : 'Pin to channel'}
				class={['inline-flex size-6.5 items-center justify-center rounded-xs hover:bg-surface-2', message.pinnedAt ? 'text-warning' : 'text-text-2 hover:text-text']}
			>
				<Pin size={13} />
			</button>

			{#if canModify}
				<button
					type="button"
					onclick={startEdit}
					title="Edit message"
					class="inline-flex size-6.5 items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-text"
				>
					<Pencil size={13} />
				</button>
				<button
					type="button"
					onclick={removeMessage}
					title="Delete message"
					class="inline-flex size-6.5 items-center justify-center rounded-xs text-text-2 hover:bg-surface-2 hover:text-danger"
				>
					<Trash2 size={13} />
				</button>
			{/if}
		</div>
	{/if}
</div>
