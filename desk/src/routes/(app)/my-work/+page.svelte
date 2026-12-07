<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { addDays, fmtDate, weekStart } from '$lib/domain/dates';
	import { weekNeeds } from '$lib/domain/schedule';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import { api, openIssue, openNewIssue } from '$lib/ui/client.svelte';
	import PriorityIcon from '$lib/ui/pm/PriorityIcon.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import { dmFor } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const meId = $derived(data.user.memberId);
	const me = $derived(ws.members.find((m) => m.id === meId) ?? null);
	const ws0 = $derived(weekStart(ws.today));

	let tab = $state<'upcoming' | 'overdue' | 'completed' | 'all'>('upcoming');

	const myIssues = $derived(pm.issues.filter((i) => !i.archived && i.type !== 'epic' && i.assigneeId === meId));
	const shown = $derived.by(() => {
		if (tab === 'completed') return myIssues.filter((i) => i.status === 'done');
		if (tab === 'overdue') return myIssues.filter((i) => i.status !== 'done' && i.dueDate && i.dueDate < ws.today);
		if (tab === 'upcoming') return myIssues.filter((i) => i.status !== 'done');
		return myIssues;
	});

	const projectById = (id: number) => pm.projects.find((p) => p.id === id);
</script>

<PageHeader title="My Work" sub="Everything assigned to {data.user.name} across projects, plus your weekly founder cadence.">
	{#snippet actions()}
		<Button iconStart={Plus} label="New issue" onclick={() => openNewIssue({ projectId: pm.projects[0]?.id })} />
	{/snippet}
</PageHeader>

{#if me?.isFounder}
	{@const needNow = weekNeeds(ws.posts, me.id, ws0, ws.settings.targets)}
	{@const needNext = weekNeeds(ws.posts, me.id, addDays(ws0, 7), ws.settings.targets)}
	<div class="mb-6 grid gap-3 sm:grid-cols-3">
		<a href="/week" class="flex flex-col gap-1.5 rounded-md border border-border bg-surface p-4 hover:border-border-strong">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">Content this week</span>
			<div><Pill tone={needNow ? 'warn' : 'go'} label={needNow ? `${needNow} to schedule` : 'Week complete'} /></div>
			<span class="text-caption text-text-3">Next week: {needNext ? `${needNext} left` : 'complete'} · Open My Week →</span>
		</a>
		<a href="/week" class="flex flex-col gap-1 rounded-md border border-border bg-surface p-4 hover:border-border-strong">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">Founder DMs today</span>
			<span class="font-mono text-heading font-semibold">{dmFor(ws, me.id, ws.today)}<span class="text-text-3">/{ws.settings.targets.dm}</span></span>
			<span class="text-caption text-text-3">Log today’s outreach</span>
		</a>
		<div class="flex flex-col gap-1 rounded-md border border-border bg-surface p-4">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">Assigned issues</span>
			<span class="font-mono text-heading font-semibold">{myIssues.filter((i) => i.status !== 'done').length}</span>
			<span class="text-caption text-text-3">{myIssues.filter((i) => i.status === 'done').length} completed</span>
		</div>
	</div>
{/if}

<div class="mb-4 flex items-center gap-1">
	{#each [
		['upcoming', `Open (${myIssues.filter((i) => i.status !== 'done').length})`],
		['overdue', `Overdue (${myIssues.filter((i) => i.status !== 'done' && i.dueDate && i.dueDate < ws.today).length})`],
		['completed', `Completed (${myIssues.filter((i) => i.status === 'done').length})`],
		['all', 'All'],
	] as [k, l] (k)}
		<button
			type="button"
			onclick={() => (tab = k as typeof tab)}
			class={[
				'h-7 rounded-sm border px-2.5 text-caption transition-colors',
				tab === k ? 'border-border-strong bg-surface-2 font-medium text-text' : 'border-transparent text-text-3 hover:text-text',
			]}
		>
			{l}
		</button>
	{/each}
</div>

<div class="overflow-hidden rounded-md border border-border bg-surface">
	<div class="divide-y divide-border">
		{#each shown as issue (issue.id)}
			{@const proj = projectById(issue.projectId)}
			{@const late = issue.status !== 'done' && issue.dueDate && issue.dueDate < ws.today}
			<div class="flex items-center gap-3 px-4 py-2.5 hover:bg-surface-2/40">
				<button
					type="button"
					onclick={() => api('PATCH', `/api/issues/${issue.id}`, { status: issue.status === 'done' ? 'todo' : 'done' })}
					aria-label="Toggle {issue.key}"
				>
					<StatusIcon status={issue.status} size={15} />
				</button>
				<span class="w-16 shrink-0 font-mono text-caption whitespace-nowrap text-text-3">{issue.key}</span>
				<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">{issue.title}</button>
				{#if proj}
					<a href="/projects/{proj.key}" class="hidden items-center gap-1.5 rounded-xs border border-border px-2 py-0.5 text-label text-text-2 hover:text-text sm:inline-flex">
						<ProjectIcon icon={proj.icon} color={proj.color} size="xs" />
						<span>{proj.name}</span>
					</a>
				{/if}
				<PriorityIcon priority={issue.priority} size={13} />
				<span class={['w-20 shrink-0 text-right font-mono text-label whitespace-nowrap', late ? 'text-danger' : 'text-text-3']}>
					{issue.dueDate ? fmtDate(issue.dueDate, { day: 'numeric', month: 'short' }) : '—'}
				</span>
			</div>
		{:else}
			<div class="px-6 py-12 text-center">
				<p class="text-ui font-medium text-text">Nothing assigned here yet</p>
				<p class="mt-1 text-caption text-text-3">Assign yourself to issues in <a href="/projects/KAN" class="text-accent hover:underline">KAN · Nomi Build</a> or press <kbd class="font-mono">N</kbd> to create one.</p>
			</div>
		{/each}
	</div>
</div>
