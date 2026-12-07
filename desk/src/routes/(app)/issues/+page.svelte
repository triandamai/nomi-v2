<script lang="ts">
	import { Plus, Search } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { DEFAULT_LABELS, filterIssues, PRIORITY_META, sortIssues, STATUS_META } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES, type IssuePriority, type IssueStatus } from '$lib/domain/types';
	import { openNewIssue } from '$lib/ui/client.svelte';
	import ProjectList from '$lib/ui/pm/ProjectList.svelte';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);

	let q = $state('');
	let projectId = $state<string>('');
	let status = $state<IssueStatus | ''>('');
	let priority = $state<IssuePriority | ''>('');
	let assignee = $state<string>('');
	let label = $state<string>('');
	let groupBy = $state<'status' | 'priority' | 'assignee' | 'none'>('status');
	let sortBy = $state<'manual' | 'key' | 'priority' | 'due' | 'updated'>('updated');

	const availableLabels = $derived([...new Set([...DEFAULT_LABELS, ...pm.issues.flatMap((i) => i.labels)])]);
	const pool = $derived(
		pm.issues.filter((i) => !i.archived && i.type !== 'epic' && (!projectId || i.projectId === Number(projectId))),
	);
	const filtered = $derived(
		sortIssues(
			filterIssues(
				pool,
				{
					q,
					status: status ? [status] : undefined,
					priority: priority ? [priority] : undefined,
					assigneeId: assignee === 'unassigned' ? ['unassigned'] : assignee ? [Number(assignee)] : undefined,
					label: label ? [label] : undefined,
				},
				ws.today,
			),
			sortBy,
		),
	);
</script>

<div class="flex h-full min-h-0 flex-col">
	<div class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-border bg-bg px-5 py-4 md:px-6">
		<div>
			<h1 class="text-heading font-semibold">All Issues</h1>
			<p class="text-caption text-text-3">Cross-project backlog across {pm.projects.filter((p) => !p.archived).length} active projects.</p>
		</div>
		<Button iconStart={Plus} label="New issue" onclick={() => openNewIssue({ projectId: pm.projects[0]?.id })} />
	</div>

	<div class="flex shrink-0 flex-wrap items-center gap-2 border-b border-border bg-bg/70 px-5 py-2 md:px-6">
		<div class="relative flex items-center">
			<Search size={13} class="pointer-events-none absolute left-2.5 text-text-3" />
			<input bind:value={q} placeholder="Search all issues…" class="h-7.5 w-52 rounded-sm border border-border bg-surface pr-2 pl-7.5 text-caption outline-none focus:border-accent" />
		</div>
		<select bind:value={projectId} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="">All projects</option>
			{#each pm.projects.filter((p) => !p.archived) as p (p.id)}<option value={String(p.id)}>{p.key} · {p.name}</option>{/each}
		</select>
		<select bind:value={status} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="">All statuses</option>
			{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
		</select>
		<select bind:value={priority} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="">All priorities</option>
			{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
		</select>
		<select bind:value={assignee} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="">Everyone</option>
			<option value="unassigned">Unassigned</option>
			{#each ws.members.filter((m) => m.active) as m (m.id)}<option value={String(m.id)}>{m.name}</option>{/each}
		</select>
		<select bind:value={label} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="">All labels</option>
			{#each availableLabels as l (l)}<option value={l}>{l}</option>{/each}
		</select>
		<select bind:value={groupBy} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="status">Group: Status</option>
			<option value="priority">Group: Priority</option>
			<option value="assignee">Group: Assignee</option>
			<option value="none">Group: None</option>
		</select>
		<select bind:value={sortBy} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2">
			<option value="updated">Sort: Updated</option>
			<option value="priority">Sort: Priority</option>
			<option value="due">Sort: Due date</option>
			<option value="key">Sort: Key</option>
		</select>
	</div>

	<div class="min-h-0 flex-1 overflow-y-auto">
		<ProjectList project={null} issues={filtered} allProjectIssues={pm.issues} members={ws.members} sprints={pm.sprints} {groupBy} today={ws.today} />
	</div>
</div>
