<script lang="ts">
	import { Check, Play, Plus, Trash2 } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate } from '$lib/domain/dates';
	import type { Issue, Member, Project, ProjectSprint } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, openNewIssue } from '$lib/ui/client.svelte';
	import PriorityIcon from './PriorityIcon.svelte';
	import StatusIcon from './StatusIcon.svelte';

	let {
		project,
		sprints,
		issues,
		members,
	}: {
		project: Project;
		sprints: ProjectSprint[];
		issues: Issue[];
		members: Member[];
	} = $props();

	let showCreate = $state(false);
	let name = $state('');
	let goal = $state('');
	let startDate = $state('');
	let endDate = $state('');

	const workItems = $derived(issues.filter((i) => !i.archived && i.type !== 'epic'));
	const backlog = $derived(workItems.filter((i) => i.sprintId === null));

	async function createSprint(e: SubmitEvent) {
		e.preventDefault();
		if (!name.trim()) return;
		await api(
			'POST',
			`/api/projects/${project.id}/sprints`,
			{ name: name.trim(), goal: goal.trim(), status: 'planned', startDate: startDate || null, endDate: endDate || null },
			'Sprint created',
		);
		name = '';
		goal = '';
		startDate = '';
		endDate = '';
		showCreate = false;
	}
</script>

<div class="mx-auto flex w-full max-w-[1160px] flex-col gap-6 p-5 md:p-6">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div>
			<h2 class="text-ui font-semibold">Sprints & Backlog</h2>
			<p class="text-caption text-text-3">Plan focused execution cycles and pull tasks from your {project.key} backlog.</p>
		</div>
		<Button iconStart={Plus} label="New sprint" onclick={() => (showCreate = !showCreate)} />
	</div>

	{#if showCreate}
		<form onsubmit={createSprint} class="grid gap-3 rounded-md border border-border-strong bg-surface p-4 sm:grid-cols-2">
			<input bind:value={name} placeholder="Sprint name (e.g. Sprint 1 · Waitlist & Foundations)" class="h-9 rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
			<input bind:value={goal} placeholder="Sprint goal (optional)" class="h-9 rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent" />
			<label class="flex flex-col gap-1 text-caption text-text-3">
				Start date
				<input type="date" bind:value={startDate} class="h-8 rounded-sm border border-border bg-bg px-2.5 text-ui text-text outline-none focus:border-accent" />
			</label>
			<label class="flex flex-col gap-1 text-caption text-text-3">
				End date
				<input type="date" bind:value={endDate} class="h-8 rounded-sm border border-border bg-bg px-2.5 text-ui text-text outline-none focus:border-accent" />
			</label>
			<div class="flex justify-end gap-2 sm:col-span-2">
				<Button variant="ghost" label="Cancel" onclick={() => (showCreate = false)} />
				<Button type="submit" label="Create sprint" />
			</div>
		</form>
	{/if}

	<!-- Sprints -->
	{#each sprints as sp (sp.id)}
		{@const spIssues = workItems.filter((i) => i.sprintId === sp.id)}
		{@const done = spIssues.filter((i) => i.status === 'done').length}
		{@const pct = spIssues.length ? Math.round((done / spIssues.length) * 100) : 0}
		<section class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex flex-wrap items-center gap-3 border-b border-border bg-bg/60 px-4 py-3">
				<span
					class={[
						'rounded-xs px-2 py-0.5 font-mono text-[10px] uppercase',
						sp.status === 'active'
							? 'bg-accent-bg text-accent'
							: sp.status === 'completed'
								? 'bg-surface-2 text-text-3'
								: 'border border-border text-text-2',
					]}
				>
					{sp.status}
				</span>
				<h3 class="text-ui font-semibold">{sp.name}</h3>
				{#if sp.startDate || sp.endDate}
					<span class="font-mono text-label text-text-3">
						{sp.startDate ? fmtDate(sp.startDate, { day: 'numeric', month: 'short' }) : '?'} → {sp.endDate ? fmtDate(sp.endDate, { day: 'numeric', month: 'short' }) : '?'}
					</span>
				{/if}
				<span class="flex-1"></span>
				<span class="font-mono text-label text-text-3">{done}/{spIssues.length} done ({pct}%)</span>
				{#if sp.status === 'planned'}
					<Button variant="secondary" iconStart={Play} label="Start" onclick={() => api('PATCH', `/api/projects/${project.id}/sprints/${sp.id}`, { status: 'active' }, 'Sprint started')} />
				{:else if sp.status === 'active'}
					<Button variant="secondary" iconStart={Check} label="Complete" onclick={() => api('PATCH', `/api/projects/${project.id}/sprints/${sp.id}`, { status: 'completed' }, 'Sprint completed')} />
				{/if}
				<button
					type="button"
					onclick={() => openNewIssue({ projectId: project.id, sprintId: sp.id, status: 'todo' })}
					class="inline-flex h-7 items-center gap-1 rounded-xs border border-border px-2 text-caption text-text-2 hover:text-text"
				>
					<Plus size={12} /> Add
				</button>
				<button
					type="button"
					onclick={() => api('DELETE', `/api/projects/${project.id}/sprints/${sp.id}`, undefined, 'Sprint deleted')}
					class="inline-flex size-7 items-center justify-center rounded-xs text-text-3 hover:text-danger"
					aria-label="Delete sprint"
				>
					<Trash2 size={13} />
				</button>
			</div>
			{#if sp.goal}
				<p class="border-b border-border bg-bg/30 px-4 py-2 text-caption text-text-2">{sp.goal}</p>
			{/if}
			<div class="divide-y divide-border">
				{#each spIssues as issue (issue.id)}
					{@const assignee = members.find((m) => m.id === issue.assigneeId)}
					<div class="flex items-center gap-2.5 px-4 py-2 hover:bg-surface-2/40">
						<StatusIcon status={issue.status} size={14} />
						<span class="w-16 shrink-0 font-mono text-caption whitespace-nowrap text-text-3">{issue.key}</span>
						<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">{issue.title}</button>
						<PriorityIcon priority={issue.priority} size={13} />
						{#if assignee}<Person name={assignee.name} hideName size="sm" />{/if}
						<button
							type="button"
							onclick={() => api('PATCH', `/api/issues/${issue.id}`, { sprintId: null }, `Moved ${issue.key} to backlog`)}
							class="rounded-xs px-2 py-0.5 text-label text-text-3 hover:bg-surface-2 hover:text-text"
						>
							Backlog
						</button>
					</div>
				{:else}
					<p class="px-4 py-6 text-center text-caption text-text-3">No issues in this sprint yet. Pull items from Backlog below.</p>
				{/each}
			</div>
		</section>
	{:else}
		<div class="rounded-md border border-dashed border-border-strong px-6 py-8 text-center">
			<p class="text-ui font-medium text-text">No sprints created yet</p>
			<p class="mt-1 text-caption text-text-3">Create your first sprint (for example, Sprint 1 · Waitlist & Sora Foundations) to organize your {backlog.length} backlog items.</p>
		</div>
	{/each}

	<!-- Backlog -->
	<section class="overflow-hidden rounded-md border border-border bg-surface">
		<div class="flex items-center justify-between border-b border-border bg-bg/60 px-4 py-2.5">
			<div class="flex items-center gap-2">
				<h3 class="text-ui font-semibold">Backlog</h3>
				<span class="font-mono text-label text-text-3">{backlog.length}</span>
			</div>
			<Button variant="ghost" iconStart={Plus} label="Add to backlog" onclick={() => openNewIssue({ projectId: project.id, status: 'idea' })} />
		</div>
		<div class="divide-y divide-border">
			{#each backlog as issue (issue.id)}
				{@const assignee = members.find((m) => m.id === issue.assigneeId)}
				<div class="flex items-center gap-2.5 px-4 py-2 hover:bg-surface-2/40">
					<StatusIcon status={issue.status} size={14} />
					<span class="w-16 shrink-0 font-mono text-caption whitespace-nowrap text-text-3">{issue.key}</span>
					<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">{issue.title}</button>
					<PriorityIcon priority={issue.priority} size={13} />
					{#if assignee}<Person name={assignee.name} hideName size="sm" />{/if}
					{#if sprints.length}
						<select
							aria-label="Move {issue.key} to sprint"
							onchange={(e) => {
								const v = (e.currentTarget as HTMLSelectElement).value;
								if (v) api('PATCH', `/api/issues/${issue.id}`, { sprintId: Number(v) }, `Moved ${issue.key} to sprint`);
								(e.currentTarget as HTMLSelectElement).value = '';
							}}
							class="h-7 rounded-xs border border-border bg-bg px-2 text-label text-text-2 outline-none focus:border-accent"
						>
							<option value="">Move to sprint…</option>
							{#each sprints.filter((s) => s.status !== 'completed') as sp (sp.id)}
								<option value={sp.id}>{sp.name}</option>
							{/each}
						</select>
					{/if}
				</div>
			{/each}
		</div>
	</section>
</div>
