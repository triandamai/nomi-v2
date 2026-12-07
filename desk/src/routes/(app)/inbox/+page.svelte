<script lang="ts">
	import { CheckCheck, ExternalLink, Inbox as InboxIcon, MailOpen } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { PRIORITY_META, STATUS_META } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue } from '$lib/ui/client.svelte';
	import PriorityIcon from '$lib/ui/pm/PriorityIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import { memberName, timeAgo } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);

	let filter = $state<'all' | 'chat' | 'mention' | 'assign' | 'comment' | 'status'>('all');
	let unreadOnly = $state(false);
	let selectedId = $state<number | null>(null);

	const list = $derived(
		pm.notifications.filter((n) => {
			if (unreadOnly && n.readAt) return false;
			if (filter === 'chat') return n.kind === 'chat_mention' || n.kind === 'chat_dm' || n.kind === 'chat_reply';
			if (filter === 'mention') return n.kind === 'mention' || n.kind === 'chat_mention';
			if (filter !== 'all' && n.kind !== filter) return false;
			return true;
		}),
	);

	const selected = $derived(list.find((n) => n.id === selectedId) ?? list[0] ?? null);
	const selectedIssue = $derived(selected?.issueId ? pm.issues.find((i) => i.id === selected.issueId) ?? null : null);
	const selectedProject = $derived(selectedIssue ? pm.projects.find((p) => p.id === selectedIssue.projectId) ?? null : null);

	async function selectNotification(id: number, isUnread: boolean) {
		selectedId = id;
		if (isUnread) await api('PATCH', `/api/inbox/${id}`, { read: true });
	}
</script>

<div class="flex h-full min-h-0 flex-col md:flex-row">
	<!-- Left List Pane -->
	<div class="flex min-h-0 w-full flex-col border-b border-border bg-bg md:w-96 md:shrink-0 md:border-r md:border-b-0">
		<div class="flex items-center justify-between border-b border-border px-4 py-3">
			<div class="flex items-center gap-2">
				<h1 class="text-ui font-semibold">Inbox</h1>
				<span class="font-mono text-label text-text-3">{pm.notifications.filter((n) => !n.readAt).length} unread</span>
			</div>
			<div class="flex items-center gap-2">
				<label class="inline-flex cursor-pointer items-center gap-1.5 text-caption text-text-2">
					<input type="checkbox" bind:checked={unreadOnly} class="accent-accent" />
					<span>Unread</span>
				</label>
				<button
					type="button"
					onclick={() => api('PATCH', '/api/inbox', undefined, 'Marked all read')}
					title="Mark all as read"
					class="inline-flex size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
				>
					<CheckCheck size={15} />
				</button>
			</div>
		</div>

		<div class="flex items-center gap-1 overflow-x-auto border-b border-border px-3 py-1.5">
			{#each [
				['all', 'All'],
				['chat', 'Chat'],
				['mention', 'Mentions'],
				['assign', 'Assigned'],
				['comment', 'Comments'],
				['status', 'Updates'],
			] as [k, l] (k)}
				<button
					type="button"
					onclick={() => (filter = k as typeof filter)}
					class={[
						'h-6.5 shrink-0 rounded-xs px-2 text-caption',
						filter === k ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text',
					]}
				>
					{l}
				</button>
			{/each}
		</div>

		<div class="min-h-0 flex-1 overflow-y-auto divide-y divide-border">
			{#each list as n (n.id)}
				<button
					type="button"
					onclick={() => selectNotification(n.id, !n.readAt)}
					class={[
						'flex w-full items-start gap-2.5 px-4 py-3 text-left transition-colors',
						selected?.id === n.id ? 'bg-surface-2' : 'hover:bg-surface-2/50',
					]}
				>
					<span class={['mt-1.5 size-1.5 shrink-0 rounded-full', n.readAt ? 'bg-transparent' : 'bg-accent']}></span>
					<div class="min-w-0 flex-1">
						<div class="flex items-center justify-between gap-2">
							<span class="truncate text-caption font-medium text-text">{n.title}</span>
							<span class="shrink-0 font-mono text-[10px] text-text-3">{timeAgo(n.createdAt)}</span>
						</div>
						{#if n.body}<p class="mt-0.5 line-clamp-2 text-caption text-text-3">{n.body}</p>{/if}
					</div>
				</button>
			{:else}
				<div class="flex flex-col items-center gap-2 px-6 py-16 text-center">
					<InboxIcon size={24} class="text-text-3" />
					<p class="text-ui font-medium">Inbox zero</p>
					<p class="text-caption text-text-3">Mentions, issue assignments, and status updates show up here.</p>
				</div>
			{/each}
		</div>
	</div>

	<!-- Right Triage Pane -->
	<div class="min-h-0 flex-1 overflow-y-auto bg-bg p-6">
		{#if selected && selectedIssue && selectedProject}
			<div class="mx-auto flex max-w-2xl flex-col gap-5">
				<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
					<div class="flex items-center gap-2 text-caption text-text-3">
						<span>{selectedProject.name}</span>
						<span>/</span>
						<span class="font-mono text-text">{selectedIssue.key}</span>
					</div>
					<div class="flex items-center gap-2">
						<button
							type="button"
							onclick={() => api('PATCH', `/api/inbox/${selected.id}`, { read: !selected.readAt })}
							class="inline-flex h-7 items-center gap-1 rounded-sm border border-border px-2.5 text-caption text-text-2 hover:text-text"
						>
							<MailOpen size={13} /> {selected.readAt ? 'Mark unread' : 'Mark read'}
						</button>
						<Button variant="secondary" iconStart={ExternalLink} label="Open issue" onclick={() => openIssue(selectedIssue.id)} />
					</div>
				</div>

				<h2 class="text-heading font-semibold">{selectedIssue.title}</h2>

				<!-- Quick Triage Strip -->
				<div class="grid gap-3 rounded-md border border-border bg-surface p-3.5 sm:grid-cols-3">
					<label class="flex flex-col gap-1 text-label text-text-3">
						Status
						<div class="flex items-center gap-1.5">
							<StatusIcon status={selectedIssue.status} size={13} />
							<select
								value={selectedIssue.status}
								onchange={(e) => api('PATCH', `/api/issues/${selectedIssue.id}`, { status: (e.currentTarget as HTMLSelectElement).value })}
								class="h-7 flex-1 bg-transparent text-caption text-text outline-none"
							>
								{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
							</select>
						</div>
					</label>
					<label class="flex flex-col gap-1 text-label text-text-3">
						Priority
						<div class="flex items-center gap-1.5">
							<PriorityIcon priority={selectedIssue.priority} size={13} />
							<select
								value={selectedIssue.priority}
								onchange={(e) => api('PATCH', `/api/issues/${selectedIssue.id}`, { priority: (e.currentTarget as HTMLSelectElement).value })}
								class="h-7 flex-1 bg-transparent text-caption text-text outline-none"
							>
								{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
							</select>
						</div>
					</label>
					<label class="flex flex-col gap-1 text-label text-text-3">
						Assignee
						<select
							value={selectedIssue.assigneeId ?? ''}
							onchange={(e) => {
								const v = (e.currentTarget as HTMLSelectElement).value;
								api('PATCH', `/api/issues/${selectedIssue.id}`, { assigneeId: v ? Number(v) : null });
							}}
							class="h-7 bg-transparent text-caption text-text outline-none"
						>
							<option value="">Unassigned</option>
							{#each ws.members.filter((m) => m.active) as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
						</select>
					</label>
				</div>

				<div class="rounded-md border border-border bg-surface p-4">
					<div class="mb-2 flex items-center gap-2 text-caption text-text-3">
						<Person name={memberName(ws, selected.actorId) ?? 'Portal'} />
						<span>· {timeAgo(selected.createdAt)}</span>
					</div>
					<p class="text-ui text-text">{selected.body || selected.title}</p>
				</div>
			</div>
		{:else if selected}
			<div class="mx-auto max-w-xl rounded-md border border-border bg-surface p-6">
				<h2 class="text-ui font-semibold">{selected.title}</h2>
				<p class="mt-2 text-ui text-text-2">{selected.body}</p>
				{#if selected.href}
					<a href={selected.href} class="mt-4 inline-flex text-caption text-accent hover:underline">Open item →</a>
				{/if}
			</div>
		{:else}
			<div class="flex h-full items-center justify-center text-caption text-text-3">
				Select a notification to triage it right here.
			</div>
		{/if}
	</div>
</div>
