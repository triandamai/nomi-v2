<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		Activity,
		Archive,
		Bookmark,
		Columns3,
		GanttChart,
		GitPullRequest,
		Layers,
		LayoutGrid,
		List,
		Lock,
		Paperclip,
		Pencil,
		Plus,
		Search,
		Star,
		Table2,
		Trash2,
		Upload,
		X,
	} from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { DEFAULT_LABELS, filterIssues, PRIORITY_META, PROJECT_STATUS_META, sortIssues, STATUS_META } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES, PROJECT_STATUSES, type Issue, type IssueFilters, type IssuePriority, type IssueStatus, type ProjectViewType } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, openNewIssue, toast, ui } from '$lib/ui/client.svelte';
	import JiraImportModal from '$lib/ui/pm/JiraImportModal.svelte';
	import ProjectBoard from '$lib/ui/pm/ProjectBoard.svelte';
	import ProjectFiles from '$lib/ui/pm/ProjectFiles.svelte';
	import ProjectList from '$lib/ui/pm/ProjectList.svelte';
	import ProjectOverview from '$lib/ui/pm/ProjectOverview.svelte';
	import ProjectSprints from '$lib/ui/pm/ProjectSprints.svelte';
	import ProjectTable from '$lib/ui/pm/ProjectTable.svelte';
	import ProjectTimeline from '$lib/ui/pm/ProjectTimeline.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import { memberName, timeAgo } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const meId = $derived(data.user.memberId);

	const projectKey = $derived(page.params.key ?? '');
	const project = $derived(pm.projects.find((p) => p.key.toLowerCase() === projectKey.toLowerCase()) ?? null);

	type TabKey = 'overview' | 'board' | 'list' | 'table' | 'timeline' | 'sprints' | 'files' | 'activity';
	const PROJECT_TABS: { key: TabKey; label: string; icon: any }[] = [
		{ key: 'overview', label: 'Overview', icon: LayoutGrid },
		{ key: 'board', label: 'Board', icon: Columns3 },
		{ key: 'list', label: 'List', icon: List },
		{ key: 'table', label: 'Table', icon: Table2 },
		{ key: 'timeline', label: 'Timeline', icon: GanttChart },
		{ key: 'sprints', label: 'Sprints', icon: Layers },
		{ key: 'files', label: 'Files', icon: Paperclip },
		{ key: 'activity', label: 'Activity', icon: Activity },
	];
	const VALID_TABS = new Set<TabKey>(PROJECT_TABS.map((t) => t.key));
	const tab = $derived.by((): TabKey => {
		const raw = (page.url.searchParams.get('tab') || 'board') as TabKey;
		return VALID_TABS.has(raw) ? raw : 'board';
	});

	let q = $state('');
	let filterStatus = $state<IssueStatus | ''>('');
	let filterPriority = $state<IssuePriority | ''>('');
	let filterAssignee = $state<string>('');
	let filterLabel = $state<string>('');
	let filterEpic = $state<number | null>(null);
	let showEpics = $state(false);
	let groupBy = $state<'status' | 'epic' | 'priority' | 'assignee' | 'none'>('status');
	let sortBy = $state<'manual' | 'key' | 'priority' | 'due' | 'updated'>('manual');
	let activeSavedViewId = $state<number | null>(null);
	let showSaveView = $state(false);
	let saveViewName = $state('');
	let showImport = $state(false);
	let syncingPrs = $state(false);

	async function syncGitHubPrs() {
		if (syncingPrs) return;
		syncingPrs = true;
		try {
			const res = await api<{ scanned: number; matched: number; updated: number }>('POST', '/api/github/sync');
			toast(res.updated ? `Synced ${res.updated} issue${res.updated === 1 ? '' : 's'} from ${res.scanned} PRs` : `Scanned ${res.scanned} PRs · all issues up to date`);
		} finally {
			syncingPrs = false;
		}
	}

	let ctx = $state<null | { x: number; y: number; issue: Issue }>(null);

	const allProjectIssues = $derived(project ? pm.issues.filter((i) => i.projectId === project.id && !i.archived) : []);
	const availableLabels = $derived([...new Set([...DEFAULT_LABELS, ...pm.issues.flatMap((i) => i.labels)])]);
	const projectEpics = $derived(allProjectIssues.filter((i) => i.type === 'epic'));
	const projectMilestones = $derived(project ? pm.milestones.filter((m) => m.projectId === project.id) : []);
	const projectSprints = $derived(project ? pm.sprints.filter((s) => s.projectId === project.id) : []);
	const projectFiles = $derived(project ? pm.files.filter((f) => f.projectId === project.id) : []);
	const projectViews = $derived(project ? pm.views.filter((v) => v.projectId === project.id) : []);
	const projectActivity = $derived(
		project ? ws.activity.filter((a) => a.href?.includes(`/projects/${project.key}`) || a.summary.includes(`${project.key}-`)) : [],
	);

	const filters = $derived.by((): IssueFilters => ({
		q,
		status: filterStatus ? [filterStatus] : undefined,
		priority: filterPriority ? [filterPriority] : undefined,
		assigneeId: filterAssignee === 'unassigned' ? ['unassigned'] : filterAssignee ? [Number(filterAssignee)] : undefined,
		label: filterLabel ? [filterLabel] : undefined,
		epicId: filterEpic,
		type: showEpics || tab === 'table' || tab === 'timeline' ? undefined : ['task', 'bug', 'subtask'],
	}));

	const filteredIssues = $derived(sortIssues(filterIssues(allProjectIssues, filters, ws.today), sortBy));
	const hasActiveFilters = $derived(Boolean(q || filterStatus || filterPriority || filterAssignee || filterLabel || filterEpic != null));

	function setTab(next: TabKey) {
		if (!project) return;
		activeSavedViewId = null;
		goto(`/projects/${project.key}?tab=${next}`, { keepFocus: true, noScroll: true });
	}

	function resetFilters() {
		q = '';
		filterStatus = '';
		filterPriority = '';
		filterAssignee = '';
		filterLabel = '';
		filterEpic = null;
		activeSavedViewId = null;
	}

	function applySavedView(v: (typeof projectViews)[number]) {
		activeSavedViewId = v.id;
		q = v.filters.q ?? '';
		filterStatus = v.filters.status?.[0] ?? '';
		filterPriority = v.filters.priority?.[0] ?? '';
		filterLabel = v.filters.label?.[0] ?? '';
		filterEpic = v.filters.epicId ?? null;
		const a0 = v.filters.assigneeId?.[0];
		filterAssignee = a0 === 'unassigned' ? 'unassigned' : a0 ? String(a0) : '';
		groupBy = (v.groupBy as typeof groupBy) || 'status';
		sortBy = (v.sortBy as typeof sortBy) || 'manual';
		if (project) goto(`/projects/${project.key}?tab=${v.viewType}`, { keepFocus: true, noScroll: true });
	}

	async function saveCurrentView(e: SubmitEvent) {
		e.preventDefault();
		if (!project || !saveViewName.trim()) return;
		const vt: ProjectViewType = tab === 'board' || tab === 'list' || tab === 'table' || tab === 'timeline' ? tab : 'list';
		await api(
			'POST',
			'/api/views',
			{
				projectId: project.id,
				name: saveViewName.trim(),
				viewType: vt,
				filters,
				groupBy,
				sortBy,
				isShared: true,
			},
			'Saved view created',
		);
		saveViewName = '';
		showSaveView = false;
	}

	function openContextMenu(e: MouseEvent, issue: Issue) {
		e.preventDefault();
		ctx = { x: Math.min(e.clientX, window.innerWidth - 210), y: Math.min(e.clientY, window.innerHeight - 230), issue };
	}

	$effect(() => {
		const googleState = page.url.searchParams.get('google');
		if (googleState === 'connected') toast('Google Drive connected');
		else if (googleState === 'unconfigured') toast('Set GOOGLE_CLIENT_ID & GOOGLE_CLIENT_SECRET on the server to enable Google OAuth');
		else if (googleState === 'denied') toast('Google sign-in was cancelled');
		else if (googleState === 'error' || googleState === 'invalid') toast('Could not connect Google account. Try again.');
	});
</script>

<svelte:window onclick={() => (ctx = null)} />

{#if !project}
	<div class="mx-auto max-w-lg px-6 py-20 text-center">
		<h1 class="text-heading font-semibold">Project not found</h1>
		<p class="mt-2 text-caption text-text-3">No project matches key <span class="font-mono">{projectKey}</span>, or you don’t have access.</p>
		<div class="mt-5">
			<Button label="Back to projects" onclick={() => goto('/projects')} />
		</div>
	</div>
{:else}
	{@const isFav = meId != null && project.favoritedBy.includes(meId)}
	<div class="flex h-full min-h-0 flex-col">
		<!-- Project Header -->
		<div class="shrink-0 border-b border-border bg-bg px-5 pt-4 md:px-6">
			<div class="flex flex-wrap items-center gap-3 pb-3">
				<ProjectIcon icon={project.icon} color={project.color} size="md" />
				<div class="flex min-w-0 items-center gap-2">
					<button
						type="button"
						onclick={() => (ui.editProject = project)}
						title="Click to rename or edit project"
						class="group inline-flex min-w-0 items-center gap-1.5 rounded-sm px-1 -ml-1 text-left hover:bg-surface-2"
					>
						<h1 class="truncate text-heading font-semibold">{project.name}</h1>
						<Pencil size={13} class="shrink-0 text-text-3 opacity-0 transition-opacity group-hover:opacity-100" />
					</button>
					{#if project.isPrivate}<Lock size={14} class="shrink-0 text-text-3" />{/if}
					<button
						type="button"
						onclick={() => api('PATCH', `/api/projects/${project.id}`, { favorite: !isFav })}
						aria-label={isFav ? 'Unstar project' : 'Star project'}
						class={['shrink-0 text-text-3 hover:text-warning', isFav && 'text-warning']}
					>
						<Star size={15} fill={isFav ? 'currentColor' : 'none'} />
					</button>
					<div class="inline-flex items-center gap-1.5 rounded-sm border border-border bg-surface px-2 py-1 text-caption">
						<span class={['size-1.5 rounded-full', PROJECT_STATUS_META[project.status].dot]}></span>
						<select
							aria-label="Project status"
							value={project.status}
							onchange={(e) => api('PATCH', `/api/projects/${project.id}`, { status: (e.currentTarget as HTMLSelectElement).value }, 'Updated project status')}
							class="bg-transparent text-caption text-text outline-none"
						>
							{#each PROJECT_STATUSES as st (st)}<option value={st}>{PROJECT_STATUS_META[st].label}</option>{/each}
						</select>
					</div>
				</div>

				<span class="flex-1"></span>

				<!-- Right Controls -->
				<div class="flex flex-wrap items-center gap-2">
					<div class="hidden -space-x-1.5 sm:flex">
						{#each project.memberIds.slice(0, 5) as mid (mid)}
							{@const nm = memberName(ws, mid)}
							{#if nm}<span class="rounded-full ring-2 ring-bg"><Person name={nm} hideName size="sm" /></span>{/if}
						{/each}
					</div>
					<button
						type="button"
						onclick={syncGitHubPrs}
						disabled={syncingPrs}
						title="Auto-match GitHub PRs by branch name or title (e.g. KAN-44)"
						class="inline-flex h-7.5 items-center gap-1.5 rounded-sm border border-border bg-surface px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text disabled:opacity-50"
					>
						<GitPullRequest size={13} /> <span class="hidden sm:inline">{syncingPrs ? 'Syncing…' : 'Sync PRs'}</span>
					</button>
					<button
						type="button"
						onclick={() => (showImport = true)}
						title="Import Jira CSV"
						class="inline-flex h-7.5 items-center gap-1.5 rounded-sm border border-border bg-surface px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text"
					>
						<Upload size={13} /> <span class="hidden sm:inline">Import CSV</span>
					</button>
					<button
						type="button"
						onclick={() => api('PATCH', `/api/projects/${project.id}`, { archived: !project.archived }, project.archived ? 'Restored project' : 'Archived project')}
						title={project.archived ? 'Restore project' : 'Archive project'}
						class="inline-flex size-7.5 items-center justify-center rounded-sm border border-border bg-surface text-text-3 hover:border-border-strong hover:text-text"
					>
						<Archive size={13} />
					</button>
					<Button iconStart={Plus} label="New issue" onclick={() => openNewIssue({ projectId: project.id })} />
				</div>
			</div>

			<!-- View Tabs + Saved Views -->
			<div class="-mb-px flex items-center gap-1 overflow-x-auto">
				{#each PROJECT_TABS as tItem (tItem.key)}
					{@const TabIcon = tItem.icon}
					<button
						type="button"
						onclick={() => setTab(tItem.key)}
						class={[
							'inline-flex h-9 shrink-0 items-center gap-1.5 border-b-2 px-2.5 text-caption whitespace-nowrap transition-colors',
							tab === tItem.key && activeSavedViewId === null
								? 'border-accent font-medium text-text'
								: 'border-transparent text-text-3 hover:text-text',
						]}
					>
						<TabIcon size={13} strokeWidth={1.75} />
						<span>{tItem.label}</span>
						{#if tItem.key === 'files' && projectFiles.length}
							<span class="font-mono text-[10px] text-text-3">{projectFiles.length}</span>
						{/if}
					</button>
				{/each}

				{#if projectViews.length}
					<span class="mx-1.5 h-4 w-px shrink-0 bg-border"></span>
					{#each projectViews as v (v.id)}
						<div class="group inline-flex shrink-0 items-center">
							<button
								type="button"
								onclick={() => applySavedView(v)}
								class={[
									'inline-flex h-9 items-center gap-1.5 border-b-2 px-2.5 text-caption whitespace-nowrap transition-colors',
									activeSavedViewId === v.id ? 'border-accent font-medium text-text' : 'border-transparent text-text-3 hover:text-text',
								]}
							>
								<Bookmark size={12} />
								<span>{v.name}</span>
							</button>
							<button
								type="button"
								onclick={() => api('DELETE', `/api/views/${v.id}`, undefined, 'Saved view removed')}
								aria-label="Delete saved view {v.name}"
								class="hidden text-text-3 hover:text-danger group-hover:inline-flex"
							>
								<X size={11} />
							</button>
						</div>
					{/each}
				{/if}

				<button
					type="button"
					onclick={() => (showSaveView = !showSaveView)}
					title="Save current filter & view"
					class="ml-1 inline-flex h-7 shrink-0 items-center gap-1 rounded-xs px-2 text-label text-text-3 hover:bg-surface-2 hover:text-text"
				>
					<Plus size={12} /> Save view
				</button>
			</div>
		</div>

		<!-- Save View Pop-down -->
		{#if showSaveView}
			<form onsubmit={saveCurrentView} class="flex flex-wrap items-center gap-2 border-b border-border bg-surface px-5 py-2.5 md:px-6">
				<Bookmark size={14} class="text-accent" />
				<input bind:value={saveViewName} placeholder="Name this view (e.g. High Priority, Launch Blockers)…" class="h-7.5 w-64 rounded-xs border border-border bg-bg px-2.5 text-caption outline-none focus:border-accent" />
				<Button type="submit" label="Save" />
				<Button variant="ghost" label="Cancel" onclick={() => (showSaveView = false)} />
			</form>
		{/if}

		<!-- Filter & Sort Bar (for Board, List, Table, Timeline) -->
		{#if tab === 'board' || tab === 'list' || tab === 'table' || tab === 'timeline'}
			<div class="flex shrink-0 flex-wrap items-center gap-2 border-b border-border bg-bg/70 px-5 py-2 md:px-6">
				<div class="relative flex items-center">
					<Search size={13} class="pointer-events-none absolute left-2.5 text-text-3" />
					<input
						bind:value={q}
						placeholder="Search {project.key}…"
						class="h-7.5 w-44 rounded-sm border border-border bg-surface pr-2 pl-7.5 text-caption outline-none focus:border-accent sm:w-52"
					/>
				</div>

				<select aria-label="Filter status" bind:value={filterStatus} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
					<option value="">All statuses</option>
					{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
				</select>

				<select aria-label="Filter priority" bind:value={filterPriority} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
					<option value="">All priorities</option>
					{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
				</select>

				<select aria-label="Filter assignee" bind:value={filterAssignee} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
					<option value="">Everyone</option>
					<option value="unassigned">Unassigned</option>
					{#each ws.members.filter((m) => m.active) as m (m.id)}<option value={String(m.id)}>{m.name}</option>{/each}
				</select>

				<select aria-label="Filter label" bind:value={filterLabel} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
					<option value="">All labels</option>
					{#each availableLabels as lbl (lbl)}<option value={lbl}>{lbl}</option>{/each}
				</select>

				{#if projectEpics.length}
					<select aria-label="Filter epic" bind:value={filterEpic} class="h-7.5 max-w-44 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
						<option value={null}>All epics</option>
						{#each projectEpics as ep (ep.id)}<option value={ep.id}>{ep.key} · {ep.title.slice(0, 26)}</option>{/each}
					</select>
				{/if}

				{#if tab === 'list'}
					<select aria-label="Group by" bind:value={groupBy} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
						<option value="status">Group: Status</option>
						<option value="epic">Group: Epic</option>
						<option value="priority">Group: Priority</option>
						<option value="assignee">Group: Assignee</option>
						<option value="none">Group: None</option>
					</select>
				{/if}

				<select aria-label="Sort by" bind:value={sortBy} class="h-7.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 outline-none focus:border-accent">
					<option value="manual">Sort: Manual</option>
					<option value="key">Sort: Key</option>
					<option value="priority">Sort: Priority</option>
					<option value="due">Sort: Due date</option>
					<option value="updated">Sort: Updated</option>
				</select>

				{#if tab === 'board' || tab === 'list'}
					<label class="inline-flex cursor-pointer items-center gap-1.5 text-caption text-text-3">
						<input type="checkbox" bind:checked={showEpics} class="accent-accent" />
						<span>Epics</span>
					</label>
				{/if}

				{#if hasActiveFilters}
					<button type="button" onclick={resetFilters} class="text-caption text-accent hover:underline">Reset</button>
				{/if}
			</div>
		{/if}

		<!-- Active View Content -->
		<div class="min-h-0 flex-1 overflow-y-auto">
			{#if tab === 'overview'}
				<ProjectOverview
					{project}
					issues={allProjectIssues}
					milestones={projectMilestones}
					members={ws.members}
					today={ws.today}
					onSelectEpic={(epicId) => {
						filterEpic = epicId;
						setTab('list');
					}}
					onOpenImport={() => (showImport = true)}
				/>
			{:else if tab === 'board'}
				<ProjectBoard
					{project}
					issues={filteredIssues}
					{allProjectIssues}
					members={ws.members}
					today={ws.today}
					onContextMenu={openContextMenu}
				/>
			{:else if tab === 'list'}
				<ProjectList
					{project}
					issues={filteredIssues}
					{allProjectIssues}
					members={ws.members}
					sprints={projectSprints}
					{groupBy}
					today={ws.today}
					onContextMenu={openContextMenu}
				/>
			{:else if tab === 'table'}
				<ProjectTable
					issues={filteredIssues}
					{allProjectIssues}
					members={ws.members}
					sprints={projectSprints}
					today={ws.today}
				/>
			{:else if tab === 'timeline'}
				<ProjectTimeline
					{project}
					issues={filteredIssues}
					milestones={projectMilestones}
					members={ws.members}
					today={ws.today}
				/>
			{:else if tab === 'sprints'}
				<ProjectSprints
					{project}
					sprints={projectSprints}
					issues={allProjectIssues}
					members={ws.members}
				/>
			{:else if tab === 'files'}
				<ProjectFiles
					{project}
					files={projectFiles}
					issues={allProjectIssues}
					members={ws.members}
					google={pm.google}
					currentUserId={data.user.id}
				/>
			{:else if tab === 'activity'}
				<div class="mx-auto max-w-3xl p-5 md:p-6">
					<h2 class="mb-4 text-ui font-semibold">Project Activity</h2>
					<ul class="divide-y divide-border rounded-md border border-border bg-surface">
						{#each projectActivity as act (act.id)}
							<li class="flex items-center gap-3 px-4 py-3 text-caption">
								<Person name={memberName(ws, act.actorId) ?? '·'} hideName size="sm" />
								<span class="min-w-0 flex-1 text-text-2">{act.summary}</span>
								<span class="shrink-0 font-mono text-label text-text-3">{timeAgo(act.at)}</span>
							</li>
						{:else}
							<li class="px-4 py-8 text-center text-caption text-text-3">No recent activity for {project.key} yet.</li>
						{/each}
					</ul>
				</div>
			{/if}
		</div>
	</div>

	<JiraImportModal open={showImport} {project} onclose={() => (showImport = false)} />

	<!-- Right-Click Issue Context Menu -->
	{#if ctx}
		{@const issue = ctx.issue}
		<div
			style="left: {ctx.x}px; top: {ctx.y}px"
			class="fixed z-50 w-48 overflow-hidden rounded-md border border-border-strong bg-surface p-1 text-caption shadow-float"
		>
			<button type="button" onclick={() => openIssue(issue.id)} class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text hover:bg-surface-2">Open {issue.key}</button>
			<button
				type="button"
				onclick={() => api('PATCH', `/api/issues/${issue.id}`, { status: issue.status === 'done' ? 'todo' : 'done' }, issue.status === 'done' ? 'Reopened' : 'Marked done')}
				class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text hover:bg-surface-2"
			>
				{issue.status === 'done' ? 'Reopen issue' : 'Mark complete'}
			</button>
			<button
				type="button"
				onclick={() => {
					navigator.clipboard?.writeText(`${location.origin}/projects/${project.key}?issue=${issue.key}`);
					toast(`Copied ${issue.key} link`);
				}}
				class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text hover:bg-surface-2"
			>
				Copy issue link
			</button>
			<div class="my-1 h-px bg-border"></div>
			<button
				type="button"
				onclick={() => api('PATCH', `/api/issues/${issue.id}`, { archived: true }, `Archived ${issue.key}`)}
				class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text-2 hover:bg-surface-2"
			>
				Archive
			</button>
			<button
				type="button"
				onclick={() => api('DELETE', `/api/issues/${issue.id}`, undefined, `Deleted ${issue.key}`)}
				class="flex w-full items-center gap-1.5 rounded-xs px-2.5 py-1.5 text-left text-danger hover:bg-danger-bg"
			>
				<Trash2 size={12} /> Delete
			</button>
		</div>
	{/if}
{/if}
