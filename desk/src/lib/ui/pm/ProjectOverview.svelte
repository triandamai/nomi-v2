<script lang="ts">
	import { Check, Flag, Plus, Trash2, Upload } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate } from '$lib/domain/dates';
	import { projectHealth, STATUS_META, subtaskStats } from '$lib/domain/projects';
	import type { Issue, Member, Project, ProjectMilestone } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, openNewIssue } from '$lib/ui/client.svelte';
	import StatusIcon from './StatusIcon.svelte';

	let {
		project,
		issues,
		milestones,
		members,
		today,
		onSelectEpic,
		onOpenImport,
	}: {
		project: Project;
		issues: Issue[];
		milestones: ProjectMilestone[];
		members: Member[];
		today: string;
		onSelectEpic: (epicId: number) => void;
		onOpenImport: () => void;
	} = $props();

	const health = $derived(projectHealth(issues, project.id, today));
	const epics = $derived(issues.filter((i) => !i.archived && i.type === 'epic').sort((a, b) => a.position - b.position || a.number - b.number));
	const workItems = $derived(issues.filter((i) => !i.archived && i.type !== 'epic'));
	const lead = $derived(members.find((m) => m.id === project.leadId) ?? null);

	const byStatus = $derived(
		(['idea', 'todo', 'in_progress', 'review', 'blocked', 'done'] as const).map((st) => ({
			status: st,
			label: STATUS_META[st].label,
			count: workItems.filter((i) => i.status === st).length,
		})),
	);

	const workload = $derived.by(() => {
		const open = workItems.filter((i) => i.status !== 'done');
		const rows = members
			.filter((m) => m.active)
			.map((m) => ({
				id: m.id,
				name: m.name,
				count: open.filter((i) => i.assigneeId === m.id).length,
			}))
			.filter((r) => r.count > 0)
			.sort((a, b) => b.count - a.count);
		const unassigned = open.filter((i) => i.assigneeId === null).length;
		if (unassigned > 0) rows.push({ id: -1, name: 'Unassigned', count: unassigned });
		return rows;
	});

	let msName = $state('');
	let msDue = $state('');
	let addingMs = $state(false);

	async function addMilestone(e: SubmitEvent) {
		e.preventDefault();
		if (!msName.trim() || !msDue) return;
		await api('POST', `/api/projects/${project.id}/milestones`, { name: msName.trim(), dueDate: msDue, status: 'open' }, 'Milestone added');
		msName = '';
		msDue = '';
		addingMs = false;
	}
</script>

<div class="mx-auto flex w-full max-w-[1200px] flex-col gap-6 p-5 md:p-6">
	<!-- Top Summary & Import -->
	<div class="flex flex-wrap items-start justify-between gap-4 rounded-md border border-border bg-surface p-5">
		<div class="min-w-0 flex-1">
			<p class="font-mono text-label tracking-label text-text-3 uppercase">{project.key} · Project Overview</p>
			<p class="mt-1.5 max-w-2xl text-ui leading-relaxed text-text-2">{project.description || 'No project description yet.'}</p>
			<div class="mt-4 flex flex-wrap items-center gap-4 text-caption text-text-3">
				{#if lead}<span class="inline-flex items-center gap-1.5">Lead: <Person name={lead.name} /></span>{/if}
				{#if project.dueDate}<span>Target: <strong class="font-medium text-text">{fmtDate(project.dueDate)}</strong></span>{/if}
				<span>Epics: <strong class="font-mono text-text">{epics.length}</strong></span>
			</div>
		</div>
		<div class="flex items-center gap-2">
			<Button variant="secondary" iconStart={Upload} label="Import Jira CSV" onclick={onOpenImport} />
		</div>
	</div>

	<!-- KPI Strip -->
	<div class="grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border md:grid-cols-4">
		{#each [
			['Completion', `${health.pct}%`, `${health.done} of ${health.total} tasks done`],
			['Open tasks', String(health.open), `${workItems.filter((i) => i.status === 'in_progress').length} in progress`],
			['Blocked', String(workItems.filter((i) => i.status === 'blocked').length), 'Needs escalation'],
			['Overdue', String(health.overdue), health.overdue ? 'Past due date' : 'On schedule'],
		] as [label, value, sub] (label)}
			<div class="flex min-w-0 flex-col gap-1 bg-surface px-4 py-3.5">
				<span class="font-mono text-label tracking-label text-text-3 uppercase">{label}</span>
				<span class="font-mono text-heading font-semibold text-text">{value}</span>
				<span class="truncate text-caption text-text-3">{sub}</span>
			</div>
		{/each}
	</div>

	<div class="grid gap-6 lg:grid-cols-[minmax(0,1.55fr)_minmax(0,1fr)]">
		<!-- Epics Breakdown -->
		<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
			<div class="flex items-center justify-between">
				<div>
					<h2 class="text-ui font-semibold">Epics & Initiatives</h2>
					<p class="text-caption text-text-3">Click an epic to inspect it, or filter the board by epic.</p>
				</div>
				<Button
					variant="ghost"
					iconStart={Plus}
					label="New epic"
					onclick={() => openNewIssue({ projectId: project.id, type: 'epic', status: 'idea' })}
				/>
			</div>
			<div class="divide-y divide-border rounded-sm border border-border bg-bg">
				{#each epics as ep (ep.id)}
					{@const stats = subtaskStats(issues, ep.id)}
					{@const pct = stats.total ? Math.round((stats.done / stats.total) * 100) : 0}
					<div class="flex items-center gap-3 px-3 py-2.5 hover:bg-surface/70">
						<StatusIcon status={ep.status} size={14} />
						<button type="button" onclick={() => openIssue(ep.id)} class="min-w-0 flex-1 text-left">
							<div class="flex items-center gap-2">
								<span class="shrink-0 font-mono text-caption text-text-3 whitespace-nowrap">{ep.key}</span>
								<span class="truncate text-ui font-medium text-text">{ep.title}</span>
							</div>
							{#if ep.description}
								<p class="mt-0.5 truncate text-caption text-text-3">{ep.description.replace(/\*\*|\*|`/g, '')}</p>
							{/if}
						</button>
						<div class="hidden w-24 shrink-0 flex-col gap-1 sm:flex">
							<div class="flex justify-between font-mono text-[10px] text-text-3">
								<span>{stats.done}/{stats.total}</span>
								<span>{pct}%</span>
							</div>
							<div class="h-1.5 overflow-hidden rounded-full bg-surface-2">
								<div class="h-full rounded-full bg-accent transition-all" style="width: {pct}%"></div>
							</div>
						</div>
						<button
							type="button"
							onclick={() => onSelectEpic(ep.id)}
							class="shrink-0 rounded-xs border border-border px-2 py-1 text-label text-text-2 hover:border-border-strong hover:text-text"
						>
							Filter
						</button>
					</div>
				{:else}
					<p class="px-4 py-8 text-center text-caption text-text-3">No epics yet. Group major deliverables into Epics to track launch readiness.</p>
				{/each}
			</div>
		</section>

		<!-- Right Column: Milestones + Status + Workload -->
		<div class="flex flex-col gap-6">
			<!-- Milestones -->
			<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
				<div class="flex items-center justify-between">
					<h2 class="text-ui font-semibold">Milestones</h2>
					<button type="button" onclick={() => (addingMs = !addingMs)} class="inline-flex items-center gap-1 text-caption text-text-2 hover:text-text">
						<Plus size={13} /> Add
					</button>
				</div>
				{#if addingMs}
					<form onsubmit={addMilestone} class="flex flex-col gap-2 rounded-sm border border-border bg-bg p-3">
						<input bind:value={msName} placeholder="Milestone name" class="h-8 rounded-xs border border-border bg-surface px-2.5 text-caption outline-none focus:border-accent" />
						<div class="flex items-center gap-2">
							<input type="date" bind:value={msDue} class="h-8 flex-1 rounded-xs border border-border bg-surface px-2.5 text-caption outline-none focus:border-accent" />
							<Button type="submit" label="Save" />
						</div>
					</form>
				{/if}
				<ul class="flex flex-col gap-1.5">
					{#each milestones as ms (ms.id)}
						<li class="group flex items-center gap-2.5 rounded-sm border border-border bg-bg px-3 py-2">
							<button
								type="button"
								onclick={() => api('PATCH', `/api/projects/${project.id}/milestones/${ms.id}`, { status: ms.status === 'done' ? 'open' : 'done' })}
								class={[
									'inline-flex size-4 shrink-0 items-center justify-center rounded-xs border transition-colors',
									ms.status === 'done' ? 'border-accent bg-accent text-accent-ink' : 'border-border-strong text-transparent hover:border-accent',
								]}
								aria-label="Toggle milestone"
							>
								<Check size={11} strokeWidth={2.5} />
							</button>
							<Flag size={13} class="shrink-0 text-text-3" />
							<span class={['min-w-0 flex-1 truncate text-caption', ms.status === 'done' ? 'text-text-3 line-through' : 'text-text']}>{ms.name}</span>
							<span class="shrink-0 font-mono text-label text-text-3">{fmtDate(ms.dueDate, { day: 'numeric', month: 'short', year: '2-digit' })}</span>
							<button
								type="button"
								onclick={() => api('DELETE', `/api/projects/${project.id}/milestones/${ms.id}`, undefined, 'Milestone removed')}
								class="opacity-0 text-text-3 hover:text-danger group-hover:opacity-100"
								aria-label="Delete milestone"
							>
								<Trash2 size={12} />
							</button>
						</li>
					{:else}
						<li class="py-4 text-center text-caption text-text-3">No milestones scheduled yet.</li>
					{/each}
				</ul>
			</section>

			<!-- Tasks by Status -->
			<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
				<h2 class="text-ui font-semibold">Tasks by status</h2>
				<div class="flex flex-col gap-2">
					{#each byStatus as row (row.status)}
						{@const pct = workItems.length ? Math.round((row.count / workItems.length) * 100) : 0}
						<div class="flex items-center gap-2.5 text-caption">
							<StatusIcon status={row.status} size={13} />
							<span class="w-22 shrink-0 text-text-2">{row.label}</span>
							<div class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-2">
								<div class="h-full rounded-full bg-text-2/70" style="width: {pct}%"></div>
							</div>
							<span class="w-7 shrink-0 text-right font-mono text-label text-text-3">{row.count}</span>
						</div>
					{/each}
				</div>
			</section>

			<!-- Team Workload -->
			<section class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
				<h2 class="text-ui font-semibold">Open workload</h2>
				<div class="flex flex-col gap-2">
					{#each workload as w (w.id)}
						{@const max = Math.max(1, ...workload.map((x) => x.count))}
						<div class="flex items-center gap-2.5 text-caption">
							<span class="w-24 shrink-0 truncate text-text-2">{w.name}</span>
							<div class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-2">
								<div class="h-full rounded-full bg-accent/80" style="width: {Math.round((w.count / max) * 100)}%"></div>
							</div>
							<span class="w-7 shrink-0 text-right font-mono text-label text-text-3">{w.count}</span>
						</div>
					{:else}
						<p class="py-2 text-caption text-text-3">No open tasks.</p>
					{/each}
				</div>
			</section>
		</div>
	</div>
</div>
