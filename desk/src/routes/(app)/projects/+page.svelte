<script lang="ts">
	import { Grid2x2, List, Lock, Pencil, Plus, Star } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate } from '$lib/domain/dates';
	import { PROJECT_STATUS_META, projectHealth } from '$lib/domain/projects';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import { api, ui } from '$lib/ui/client.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const meId = $derived(data.user.memberId);

	let view = $state<'grid' | 'list'>('grid');
	let filter = $state<'all' | 'starred' | 'in_progress' | 'at_risk'>('all');

	const projects = $derived(
		pm.projects
			.filter((p) => !p.archived)
			.filter((p) => {
				if (filter === 'starred') return meId != null && p.favoritedBy.includes(meId);
				if (filter === 'in_progress') return p.status === 'in_progress';
				if (filter === 'at_risk') return p.status === 'at_risk';
				return true;
			}),
	);

	const memberName = (id: number | null) => ws.members.find((m) => m.id === id)?.name ?? 'Unassigned';
</script>

<PageHeader title="Projects" sub="All Nomi initiatives in one place. Click a project to open its Board, List, Timeline, Sprints, and Google Drive Files.">
	{#snippet actions()}
		<Button iconStart={Plus} label="New project" onclick={() => (ui.newProject = true)} />
	{/snippet}
</PageHeader>

<div class="mb-5 flex flex-wrap items-center justify-between gap-2">
	<div class="flex flex-wrap items-center gap-1">
		{#each [
			['all', 'All projects'],
			['starred', 'Starred'],
			['in_progress', 'In Progress'],
			['at_risk', 'At Risk'],
		] as [k, l] (k)}
			<button
				type="button"
				onclick={() => (filter = k as typeof filter)}
				class={[
					'h-7 rounded-sm border px-2.5 text-caption transition-colors',
					filter === k ? 'border-border-strong bg-surface-2 font-medium text-text' : 'border-transparent text-text-3 hover:text-text',
				]}
			>
				{l}
			</button>
		{/each}
	</div>
	<div class="inline-flex rounded-sm border border-border bg-surface p-0.5">
		<button type="button" onclick={() => (view = 'grid')} aria-label="Grid view" class={['rounded-xs p-1.5', view === 'grid' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text']}>
			<Grid2x2 size={14} />
		</button>
		<button type="button" onclick={() => (view = 'list')} aria-label="List view" class={['rounded-xs p-1.5', view === 'list' ? 'bg-surface-2 text-text' : 'text-text-3 hover:text-text']}>
			<List size={14} />
		</button>
	</div>
</div>

{#if view === 'grid'}
	<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
		{#each projects as p (p.id)}
			{@const h = projectHealth(pm.issues, p.id, ws.today)}
			{@const isFav = meId != null && p.favoritedBy.includes(meId)}
			{@const epics = pm.issues.filter((i) => !i.archived && i.projectId === p.id && i.type === 'epic').length}
			<div class="group flex flex-col gap-4 rounded-md border border-border bg-surface p-5 transition-colors hover:border-border-strong">
				<div class="flex items-start justify-between gap-2">
					<a href="/projects/{p.key}" class="flex min-w-0 items-center gap-2.5">
						<ProjectIcon icon={p.icon} color={p.color} size="md" />
						<div class="min-w-0">
							<div class="flex items-center gap-1.5">
								<span class="truncate text-ui font-semibold text-text group-hover:underline">{p.name}</span>
								{#if p.isPrivate}<Lock size={12} class="shrink-0 text-text-3" />{/if}
							</div>
							<span class="font-mono text-label text-text-3">{p.key} · {epics} epics · {h.total} tasks</span>
						</div>
					</a>
					<div class="flex shrink-0 items-center gap-1">
						<button
							type="button"
							onclick={() => (ui.editProject = p)}
							aria-label="Edit {p.name}"
							title="Rename & edit project"
							class="text-text-3 opacity-0 hover:text-text group-hover:opacity-100"
						>
							<Pencil size={13} />
						</button>
						<button
							type="button"
							onclick={() => api('PATCH', `/api/projects/${p.id}`, { favorite: !isFav })}
							aria-label={isFav ? 'Unstar project' : 'Star project'}
							class={['text-text-3 hover:text-warning', isFav && 'text-warning']}
						>
							<Star size={14} fill={isFav ? 'currentColor' : 'none'} />
						</button>
					</div>
				</div>

				<p class="line-clamp-2 text-caption leading-relaxed text-text-2">{p.description || 'No description yet.'}</p>

				<div class="flex flex-col gap-1.5">
					<div class="flex items-center justify-between text-label">
						<span class="inline-flex items-center gap-1.5 text-text-2">
							<span class={['size-1.5 rounded-full', PROJECT_STATUS_META[p.status].dot]}></span>
							{PROJECT_STATUS_META[p.status].label}
						</span>
						<span class="font-mono text-text-3">{h.done}/{h.total} ({h.pct}%)</span>
					</div>
					<div class="h-1.5 overflow-hidden rounded-full bg-surface-2">
						<div class="h-full rounded-full bg-accent transition-all" style="width: {h.pct}%"></div>
					</div>
				</div>

				<div class="mt-auto flex items-center justify-between border-t border-border pt-3 text-caption text-text-3">
					<Person name={memberName(p.leadId)} />
					<div class="flex items-center gap-2">
						{#if p.dueDate}
							<span class="font-mono text-label">{fmtDate(p.dueDate, { day: 'numeric', month: 'short', year: '2-digit' })}</span>
						{/if}
					</div>
				</div>
			</div>
		{:else}
			<div class="col-span-full rounded-md border border-dashed border-border-strong px-6 py-12 text-center">
				<p class="text-ui font-medium">No matching projects</p>
				<p class="mt-1 text-caption text-text-3">Create a new project to start tracking work.</p>
			</div>
		{/each}
	</div>
{:else}
	<div class="overflow-hidden rounded-md border border-border bg-surface">
		<table class="w-full border-collapse text-left text-caption">
			<thead class="border-b border-border bg-bg font-mono text-label tracking-label text-text-3 uppercase">
				<tr>
					<th class="px-4 py-2.5 font-normal">Project</th>
					<th class="px-4 py-2.5 font-normal">Status</th>
					<th class="px-4 py-2.5 font-normal">Progress</th>
					<th class="px-4 py-2.5 font-normal">Lead</th>
					<th class="px-4 py-2.5 font-normal">Target</th>
				</tr>
			</thead>
			<tbody class="divide-y divide-border">
				{#each projects as p (p.id)}
					{@const h = projectHealth(pm.issues, p.id, ws.today)}
					<tr class="hover:bg-surface-2/40">
						<td class="px-4 py-3">
							<a href="/projects/{p.key}" class="flex items-center gap-2.5 font-medium text-text hover:underline">
								<ProjectIcon icon={p.icon} color={p.color} size="sm" />
								<span>{p.name}</span>
								<span class="font-mono text-label text-text-3">{p.key}</span>
							</a>
						</td>
						<td class="px-4 py-3">
							<span class="inline-flex items-center gap-1.5 text-text-2">
								<span class={['size-1.5 rounded-full', PROJECT_STATUS_META[p.status].dot]}></span>
								{PROJECT_STATUS_META[p.status].label}
							</span>
						</td>
						<td class="px-4 py-3">
							<div class="flex w-36 items-center gap-2">
								<div class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-2">
									<div class="h-full rounded-full bg-accent" style="width: {h.pct}%"></div>
								</div>
								<span class="font-mono text-label text-text-3">{h.pct}%</span>
							</div>
						</td>
						<td class="px-4 py-3"><Person name={memberName(p.leadId)} /></td>
						<td class="px-4 py-3 font-mono text-label text-text-3">{p.dueDate ? fmtDate(p.dueDate, { day: 'numeric', month: 'short', year: '2-digit' }) : '—'}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
{/if}
