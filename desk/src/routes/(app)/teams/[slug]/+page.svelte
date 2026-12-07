<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Pencil, Plus, UserPlus, X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { fmtDate } from '$lib/domain/dates';
	import { PROJECT_COLOR_STYLES, PROJECT_STATUS_META, projectHealth } from '$lib/domain/projects';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, openNewIssue, ui } from '$lib/ui/client.svelte';
	import PrBadge from '$lib/ui/pm/PrBadge.svelte';
	import PriorityIcon from '$lib/ui/pm/PriorityIcon.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import TeamIcon from '$lib/ui/pm/TeamIcon.svelte';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);

	const slug = $derived(page.params.slug ?? '');
	const team = $derived(pm.teams.find((t) => t.slug.toLowerCase() === slug.toLowerCase()) ?? null);

	const teamMembers = $derived(team ? ws.members.filter((m) => m.active && team.memberIds.includes(m.id)) : []);
	const availableToAdd = $derived(team ? ws.members.filter((m) => m.active && !team.memberIds.includes(m.id)) : []);
	const teamProjects = $derived(team ? pm.projects.filter((p) => !p.archived && p.teamId === team.id) : []);
	const teamProjectIds = $derived(new Set(teamProjects.map((p) => p.id)));
	const teamMemberIds = $derived(new Set(team?.memberIds ?? []));

	const openTasks = $derived(
		team
			? pm.issues
					.filter(
						(i) =>
							!i.archived &&
							i.type !== 'epic' &&
							i.status !== 'done' &&
							(teamProjectIds.has(i.projectId) || (i.assigneeId != null && teamMemberIds.has(i.assigneeId))),
					)
					.sort((a, b) => (a.dueDate ?? '9999-99-99').localeCompare(b.dueDate ?? '9999-99-99') || a.number - b.number)
			: [],
	);

	const projectById = (id: number) => pm.projects.find((p) => p.id === id);

	async function addMember(memberId: number) {
		if (!team || !memberId) return;
		await api('PATCH', `/api/teams/${team.id}`, { memberIds: [...team.memberIds, memberId] }, 'Member added to team');
	}

	async function removeMember(memberId: number) {
		if (!team) return;
		await api('PATCH', `/api/teams/${team.id}`, { memberIds: team.memberIds.filter((id) => id !== memberId) }, 'Member removed from team');
	}
</script>

{#if !team}
	<div class="mx-auto max-w-md py-20 text-center">
		<h1 class="text-heading font-semibold">Team not found</h1>
		<p class="mt-1.5 text-caption text-text-3">No team matches “{slug}”.</p>
		<div class="mt-4"><Button label="Go to projects" onclick={() => goto('/projects')} /></div>
	</div>
{:else}
	<!-- Team Header (matches Gr8r Team Page reference) -->
	<div class="mb-6 flex flex-wrap items-start justify-between gap-4">
		<div class="flex items-start gap-3.5">
			<TeamIcon icon={team.icon} boxed size={18} />
			<div>
				<h1 class="text-display font-semibold tracking-tight">{team.name}</h1>
				<p class="mt-0.5 text-ui text-text-3">{team.description || 'Team projects, open tasks, and members.'}</p>
			</div>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<Button variant="secondary" iconStart={Pencil} label="Edit team" onclick={() => (ui.teamModal = { team })} />
			<Button variant="secondary" iconStart={UserPlus} label="Invite to portal" onclick={() => goto('/team')} />
		</div>
	</div>

	<div class="grid gap-6 lg:grid-cols-[minmax(0,1.65fr)_340px]">
		<!-- Left Column: Projects + Open Tasks -->
		<div class="flex min-w-0 flex-col gap-6">
			<!-- Projects Card -->
			<section class="overflow-hidden rounded-md border border-border bg-surface">
				<div class="flex items-center justify-between border-b border-border px-4 py-3">
					<div class="flex items-center gap-2">
						<h2 class="text-ui font-semibold">Projects</h2>
						<span class="font-mono text-label text-text-3">{teamProjects.length}</span>
					</div>
					<button
						type="button"
						onclick={() => (ui.newProject = true)}
						class="inline-flex items-center gap-1 text-caption text-text-3 hover:text-text"
					>
						<Plus size={13} /> New project
					</button>
				</div>

				<div class="divide-y divide-border">
					{#each teamProjects as p (p.id)}
						{@const h = projectHealth(pm.issues, p.id, ws.today)}
						<a href="/projects/{p.key}" class="flex items-center gap-3 px-4 py-3 transition-colors hover:bg-surface-2/40">
							<ProjectIcon icon={p.icon} color={p.color} size="sm" />
							<span class="min-w-0 flex-1 truncate text-ui font-medium text-text">{p.name}</span>
							<span class="inline-flex shrink-0 items-center gap-1.5 rounded-sm border border-border bg-bg px-2 py-0.5 text-label text-text-2">
								<span class={['size-1.5 rounded-full', PROJECT_STATUS_META[p.status].dot]}></span>
								{PROJECT_STATUS_META[p.status].label}
							</span>
							<div class="hidden w-24 shrink-0 items-center gap-2 sm:flex">
								<div class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-2">
									<div class="h-full rounded-full bg-accent" style="width: {h.pct}%"></div>
								</div>
								<span class="font-mono text-[10px] text-text-3">{h.pct}%</span>
							</div>
						</a>
					{:else}
						<div class="px-4 py-8 text-center text-caption text-text-3">
							No projects linked to {team.name} yet. Assign a project to this team from Edit project or create a new one.
						</div>
					{/each}
				</div>
			</section>

			<!-- Open Tasks Card -->
			<section class="overflow-hidden rounded-md border border-border bg-surface">
				<div class="flex items-center justify-between border-b border-border px-4 py-3">
					<div class="flex items-center gap-2">
						<h2 class="text-ui font-semibold">Open tasks</h2>
						<span class="font-mono text-label text-text-3">{openTasks.length}</span>
					</div>
					{#if teamProjects[0]}
						<button
							type="button"
							onclick={() => openNewIssue({ projectId: teamProjects[0].id })}
							class="inline-flex items-center gap-1 text-caption text-text-3 hover:text-text"
						>
							<Plus size={13} /> New issue
						</button>
					{/if}
				</div>

				<div class="divide-y divide-border">
					{#each openTasks.slice(0, 30) as issue (issue.id)}
						{@const proj = projectById(issue.projectId)}
						{@const assignee = ws.members.find((m) => m.id === issue.assigneeId)}
						{@const late = issue.dueDate && issue.dueDate < ws.today}
						{@const isToday = issue.dueDate === ws.today}
						<div class="flex items-center gap-2.5 px-4 py-2.5 hover:bg-surface-2/40">
							<button
								type="button"
								onclick={() => api('PATCH', `/api/issues/${issue.id}`, { status: 'done' }, `Completed ${issue.key}`)}
								aria-label="Complete {issue.key}"
							>
								<StatusIcon status={issue.status} size={14} />
							</button>
							<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">
								<span class="mr-2 font-mono text-label text-text-3 whitespace-nowrap">{issue.key}</span>{issue.title}
							</button>
							<PrBadge {issue} compact />
							{#if proj}
								<a href="/projects/{proj.key}" class="hidden shrink-0 items-center gap-1.5 text-caption text-text-3 hover:text-text sm:inline-flex">
									<span class={['size-1.5 rounded-full', PROJECT_COLOR_STYLES[proj.color].dot]}></span>
									<span class="max-w-28 truncate">{proj.name}</span>
								</a>
							{/if}
							<PriorityIcon priority={issue.priority} size={13} />
							{#if issue.dueDate}
								<span class={['w-16 shrink-0 text-right font-mono text-label whitespace-nowrap', late ? 'text-danger' : isToday ? 'text-warning' : 'text-text-3']}>
									{isToday ? 'Today' : fmtDate(issue.dueDate, { day: 'numeric', month: 'short' })}
								</span>
							{/if}
							{#if assignee}
								<Person name={assignee.name} hideName size="sm" />
							{/if}
						</div>
					{:else}
						<p class="px-4 py-8 text-center text-caption text-text-3">All clear — no open tasks for {team.name}.</p>
					{/each}
				</div>
			</section>
		</div>

		<!-- Right Column: Members Card -->
		<aside class="flex min-w-0 flex-col gap-6">
			<section class="overflow-hidden rounded-md border border-border bg-surface">
				<div class="flex items-center justify-between border-b border-border px-4 py-3">
					<div class="flex items-center gap-2">
						<h2 class="text-ui font-semibold">Members</h2>
						<span class="font-mono text-label text-text-3">{teamMembers.length}</span>
					</div>
				</div>

				<div class="divide-y divide-border">
					{#each teamMembers as m (m.id)}
						<div class="group flex items-center gap-3 px-4 py-3">
							<Person name={m.name} hideName size="md" />
							<div class="min-w-0 flex-1">
								<p class="truncate text-ui font-medium text-text">{m.name}</p>
								<p class="truncate text-label text-text-3">{m.email ?? (m.isFounder ? 'Co-founder' : 'Team member')}</p>
							</div>
							<span class="shrink-0 rounded-xs border border-border bg-bg px-2 py-0.5 text-[11px] text-text-2">
								{m.isFounder ? 'Founder' : 'Member'}
							</span>
							<button
								type="button"
								onclick={() => removeMember(m.id)}
								title="Remove {m.name} from {team.name}"
								class="text-text-3 opacity-0 hover:text-danger group-hover:opacity-100"
							>
								<X size={13} />
							</button>
						</div>
					{:else}
						<p class="px-4 py-6 text-center text-caption text-text-3">No members assigned yet.</p>
					{/each}
				</div>

				{#if availableToAdd.length}
					<div class="border-t border-border bg-bg/50 px-3 py-2.5">
						<select
							aria-label="Add member to {team.name}"
							onchange={(e) => {
								const v = Number((e.currentTarget as HTMLSelectElement).value);
								if (v) addMember(v);
								(e.currentTarget as HTMLSelectElement).value = '';
							}}
							class="h-8 w-full rounded-sm border border-border bg-surface px-2.5 text-caption text-text-2 outline-none focus:border-accent"
						>
							<option value="">+ Add team member…</option>
							{#each availableToAdd as m (m.id)}
								<option value={m.id}>{m.name}</option>
							{/each}
						</select>
					</div>
				{/if}
			</section>
		</aside>
	</div>
{/if}
