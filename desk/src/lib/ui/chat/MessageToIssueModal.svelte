<script lang="ts">
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';
	import { X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import type { Issue, IssuePriority, IssueType, Member, Project } from '$lib/domain/types';
	import { openIssue, toast } from '$lib/ui/client.svelte';
	import { chatUi } from './chat.svelte';

	const projects = $derived(((page.data.pm?.projects ?? []) as Project[]).filter((p) => !p.archived));
	const members = $derived((page.data.ws?.members ?? []) as Member[]);

	let projectId = $state<number>(0);
	let title = $state('');
	let description = $state('');
	let priority = $state<IssuePriority>('medium');
	let type = $state<IssueType>('task');
	let assigneeId = $state<string>('');
	let saving = $state(false);
	let err = $state('');

	$effect(() => {
		const ctx = chatUi.issueFromMessage;
		if (!ctx) return;
		const firstLine = ctx.message.body.split('\n').map((l) => l.trim()).find(Boolean) ?? 'Follow-up from chat';
		title = firstLine.replace(/[*_`#]/g, '').slice(0, 120);
		description = ctx.message.body;
		projectId = ctx.defaultProjectId ?? projects[0]?.id ?? 0;
		priority = 'medium';
		type = 'task';
		assigneeId = ctx.message.authorId ? String(ctx.message.authorId) : '';
		err = '';
	});

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		const ctx = chatUi.issueFromMessage;
		if (!ctx) return;
		if (!projectId) return (err = 'Choose a project.');
		if (!title.trim()) return (err = 'Title is required.');

		saving = true;
		err = '';
		try {
			const res = await fetch(`/api/chat/messages/${ctx.message.id}/to-issue`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					projectId,
					title: title.trim(),
					description: description.trim(),
					priority,
					type,
					assigneeId: assigneeId ? Number(assigneeId) : null,
				}),
			});
			const json = (await res.json().catch(() => ({}))) as { issue?: Issue; message?: string };
			if (!res.ok || !json.issue) {
				err = json.message ?? 'Could not create issue.';
				return;
			}
			chatUi.issueFromMessage = null;
			await invalidateAll();
			toast(`Created ${json.issue.key}`);
			openIssue(json.issue.id);
		} finally {
			saving = false;
		}
	}
</script>

{#if chatUi.issueFromMessage}
	<div class="fixed inset-0 z-50 flex items-center justify-center bg-overlay p-4">
		<div role="dialog" aria-label="Create issue from message" class="w-full max-w-lg overflow-hidden rounded-md border border-border-strong bg-surface shadow-float">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<div>
					<h2 class="text-ui font-semibold">Turn message into issue</h2>
					<p class="text-caption text-text-3">Links back to this chat thread and copies any attachments.</p>
				</div>
				<button type="button" onclick={() => (chatUi.issueFromMessage = null)} class="rounded-sm p-1 text-text-3 hover:bg-surface-2 hover:text-text" aria-label="Close">
					<X size={15} />
				</button>
			</div>

			<form onsubmit={submit} class="flex flex-col gap-3.5 p-4">
				<div class="grid grid-cols-2 gap-3">
					<div>
						<label for="m2i-proj" class="mb-1 block text-caption font-medium text-text-2">Project</label>
						<select id="m2i-proj" bind:value={projectId} class="w-full rounded-sm border border-border bg-bg px-2.5 py-1.5 text-ui outline-none focus:border-accent">
							{#each projects as p (p.id)}
								<option value={p.id}>{p.key} · {p.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="m2i-priority" class="mb-1 block text-caption font-medium text-text-2">Priority</label>
						<select id="m2i-priority" bind:value={priority} class="w-full rounded-sm border border-border bg-bg px-2.5 py-1.5 text-ui outline-none focus:border-accent">
							<option value="urgent">Urgent</option>
							<option value="high">High</option>
							<option value="medium">Medium</option>
							<option value="low">Low</option>
						</select>
					</div>
				</div>

				<div>
					<label for="m2i-title" class="mb-1 block text-caption font-medium text-text-2">Title</label>
					<input id="m2i-title" bind:value={title} class="w-full rounded-sm border border-border bg-bg px-2.5 py-2 text-ui outline-none focus:border-accent" />
				</div>

				<div>
					<label for="m2i-desc" class="mb-1 block text-caption font-medium text-text-2">Description</label>
					<textarea id="m2i-desc" bind:value={description} rows="4" class="w-full rounded-sm border border-border bg-bg px-2.5 py-2 text-ui outline-none focus:border-accent"></textarea>
				</div>

				<div class="grid grid-cols-2 gap-3">
					<div>
						<label for="m2i-assignee" class="mb-1 block text-caption font-medium text-text-2">Assignee</label>
						<select id="m2i-assignee" bind:value={assigneeId} class="w-full rounded-sm border border-border bg-bg px-2.5 py-1.5 text-ui outline-none focus:border-accent">
							<option value="">Unassigned</option>
							{#each members.filter((m) => m.active) as m (m.id)}
								<option value={String(m.id)}>{m.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="m2i-type" class="mb-1 block text-caption font-medium text-text-2">Type</label>
						<select id="m2i-type" bind:value={type} class="w-full rounded-sm border border-border bg-bg px-2.5 py-1.5 text-ui outline-none focus:border-accent">
							<option value="task">Task</option>
							<option value="subtask">Subtask</option>
							<option value="epic">Epic</option>
						</select>
					</div>
				</div>

				{#if err}<p class="text-caption text-danger">{err}</p>{/if}

				<div class="flex items-center justify-end gap-2 border-t border-border pt-3">
					<Button type="button" variant="ghost" label="Cancel" onclick={() => (chatUi.issueFromMessage = null)} />
					<Button type="submit" label={saving ? 'Creating…' : 'Create issue'} disabled={saving} />
				</div>
			</form>
		</div>
	</div>
{/if}
