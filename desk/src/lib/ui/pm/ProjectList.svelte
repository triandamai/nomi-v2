<script lang="ts">
	import { Calendar, ChevronDown, ChevronRight, MessageSquare, Paperclip, Plus } from '@lucide/svelte';
	import { fmtDate } from '$lib/domain/dates';
	import { childIssues, labelDotClass, PRIORITY_META, STATUS_META, subtaskStats } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES, type Issue, type IssuePriority, type IssueStatus, type Member, type Project, type ProjectSprint } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, ui } from '$lib/ui/client.svelte';
	import AgentPill from './AgentPill.svelte';
	import PrBadge from './PrBadge.svelte';
	import PriorityIcon from './PriorityIcon.svelte';
	import StatusIcon from './StatusIcon.svelte';

	let {
		project,
		issues,
		allProjectIssues,
		members,
		sprints,
		groupBy = 'status',
		today,
		onContextMenu,
	}: {
		project: Project | null;
		issues: Issue[];
		allProjectIssues: Issue[];
		members: Member[];
		sprints: ProjectSprint[];
		groupBy: string;
		today: string;
		onContextMenu?: (e: MouseEvent, issue: Issue) => void;
	} = $props();

	let collapsed = $state<Record<string, boolean>>({});
	let expandedRows = $state<Record<number, boolean>>({});
	let selected = $state<Set<number>>(new Set());
	let addingGroup = $state<string | null>(null);
	let quickTitle = $state('');

	type Group = { key: string; label: string; status?: IssueStatus; priority?: IssuePriority; epicId?: number | null; items: Issue[] };

	const groups = $derived.by((): Group[] => {
		if (groupBy === 'none') return [{ key: 'all', label: 'All issues', items: issues }];

		if (groupBy === 'epic') {
			const epics = allProjectIssues.filter((i) => !i.archived && i.type === 'epic').sort((a, b) => a.position - b.position || a.number - b.number);
			const out: Group[] = epics.map((ep) => ({
				key: `epic-${ep.id}`,
				label: `${ep.key} · ${ep.title}`,
				epicId: ep.id,
				items: issues.filter((i) => i.parentId === ep.id),
			}));
			const noEpic = issues.filter((i) => i.type !== 'epic' && !epics.some((e) => e.id === i.parentId));
			if (noEpic.length) out.push({ key: 'epic-none', label: 'No epic', epicId: null, items: noEpic });
			return out.filter((g) => g.items.length > 0 || g.epicId != null);
		}

		if (groupBy === 'priority') {
			return ISSUE_PRIORITIES.map((pr) => ({
				key: pr,
				label: PRIORITY_META[pr].label,
				priority: pr,
				items: issues.filter((i) => i.priority === pr),
			})).filter((g) => g.items.length > 0);
		}

		if (groupBy === 'assignee') {
			const out: Group[] = members
				.filter((m) => m.active)
				.map((m) => ({
					key: `m-${m.id}`,
					label: m.name,
					items: issues.filter((i) => i.assigneeId === m.id),
				}))
				.filter((g) => g.items.length > 0);
			const un = issues.filter((i) => i.assigneeId === null);
			if (un.length) out.push({ key: 'm-none', label: 'Unassigned', items: un });
			return out;
		}

		return ISSUE_STATUSES.map((st) => ({
			key: st,
			label: STATUS_META[st].label,
			status: st,
			items: issues.filter((i) => i.status === st),
		}));
	});

	function toggleSelect(id: number) {
		const next = new Set(selected);
		if (next.has(id)) next.delete(id);
		else next.add(id);
		selected = next;
	}

	async function bulkApply(patch: Record<string, unknown>, label: string) {
		if (!selected.size) return;
		await api('POST', '/api/issues/bulk', { ids: [...selected], ...patch }, label);
		selected = new Set();
	}

	async function quickAdd(g: Group) {
		const title = quickTitle.trim();
		if (!title || !project) {
			addingGroup = null;
			return;
		}
		quickTitle = '';
		addingGroup = null;
		await api(
			'POST',
			'/api/issues',
			{
				projectId: project.id,
				title,
				type: 'task',
				status: g.status ?? 'todo',
				priority: g.priority ?? 'medium',
				parentId: g.epicId ?? null,
			},
			'Issue added',
		);
	}

	const focusEl = (node: HTMLInputElement) => {
		node.focus();
	};
	const rowHeight = $derived(ui.density === 'compact' ? 'py-1.5' : 'py-2.5');
</script>

<div class="flex h-full min-h-0 flex-col overflow-y-auto px-5 py-4 md:px-6">
	<div class="flex flex-col gap-5 pb-16">
		{#each groups as g (g.key)}
			{@const isCollapsed = Boolean(collapsed[g.key])}
			<section class="overflow-hidden rounded-md border border-border bg-surface">
				<!-- Group Header -->
				<div class="flex items-center gap-2 border-b border-border bg-bg/60 px-3 py-2">
					<button
						type="button"
						onclick={() => (collapsed = { ...collapsed, [g.key]: !isCollapsed })}
						class="inline-flex items-center gap-2 text-ui font-medium text-text"
					>
						{#if isCollapsed}<ChevronRight size={14} class="text-text-3" />{:else}<ChevronDown size={14} class="text-text-3" />{/if}
						{#if g.status}<StatusIcon status={g.status} size={14} />{/if}
						{#if g.priority}<PriorityIcon priority={g.priority} size={14} />{/if}
						<span class="truncate">{g.label}</span>
					</button>
					<span class="font-mono text-label text-text-3">{g.items.length}</span>
					<span class="flex-1"></span>
					{#if project}
						<button
							type="button"
							onclick={() => {
								collapsed = { ...collapsed, [g.key]: false };
								addingGroup = g.key;
								quickTitle = '';
							}}
							class="inline-flex size-6 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
							title="Add issue to {g.label}"
						>
							<Plus size={14} />
						</button>
					{/if}
				</div>

				{#if !isCollapsed}
					<div class="divide-y divide-border">
						{#each g.items as issue (issue.id)}
							{@const kids = childIssues(allProjectIssues, issue.id)}
							{@const kStats = subtaskStats(allProjectIssues, issue.id)}
							{@const late = issue.status !== 'done' && issue.dueDate && issue.dueDate < today}
							{@const isChecked = selected.has(issue.id)}
							<div
								role="row"
								tabindex="-1"
								oncontextmenu={(e) => onContextMenu?.(e, issue)}
								class={['group flex items-center gap-2.5 px-3 transition-colors hover:bg-surface-2/50', rowHeight, isChecked && 'bg-accent-bg/20']}
							>
								<input
									type="checkbox"
									checked={isChecked}
									onchange={() => toggleSelect(issue.id)}
									aria-label="Select {issue.key}"
									class="size-3.5 shrink-0 accent-accent"
								/>

								{#if kids.length > 0}
									<button
										type="button"
										onclick={() => (expandedRows = { ...expandedRows, [issue.id]: !expandedRows[issue.id] })}
										class="inline-flex size-4 shrink-0 items-center justify-center text-text-3 hover:text-text"
										aria-label="Toggle subtasks"
									>
										{#if expandedRows[issue.id]}<ChevronDown size={12} />{:else}<ChevronRight size={12} />{/if}
									</button>
								{:else}
									<span class="w-4 shrink-0"></span>
								{/if}

								<!-- Inline Status Select -->
								<div class="relative flex shrink-0 items-center">
									<StatusIcon status={issue.status} size={14} />
									<select
										aria-label="Status for {issue.key}"
										value={issue.status}
										onchange={(e) => api('PATCH', `/api/issues/${issue.id}`, { status: (e.currentTarget as HTMLSelectElement).value })}
										class="absolute inset-0 cursor-pointer opacity-0"
									>
										{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
									</select>
								</div>

								<span class="w-16 shrink-0 font-mono text-caption whitespace-nowrap text-text-3">{issue.key}</span>

								<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">
									{issue.title}
								</button>

								<PrBadge {issue} compact />
								<AgentPill {issue} />

								<!-- Labels -->
								<div class="hidden shrink-0 items-center gap-1 lg:flex">
									{#each issue.labels.slice(0, 2) as lbl (lbl)}
										<span class="inline-flex items-center gap-1 rounded-xs bg-surface-2 px-1.5 py-0.5 text-[11px] text-text-2">
											<span class={['size-1.5 rounded-full', labelDotClass(lbl)]}></span>
											{lbl}
										</span>
									{/each}
								</div>

								{#if kStats.total > 0}
									<span class="hidden shrink-0 font-mono text-label text-text-3 sm:inline">{kStats.done}/{kStats.total}</span>
								{/if}

								{#if issue.commentCount > 0}
									<span class="hidden shrink-0 items-center gap-0.5 text-label text-text-3 sm:inline-flex"><MessageSquare size={11} />{issue.commentCount}</span>
								{/if}
								{#if issue.fileCount > 0}
									<span class="hidden shrink-0 items-center gap-0.5 text-label text-text-3 sm:inline-flex"><Paperclip size={11} />{issue.fileCount}</span>
								{/if}

								<!-- Priority inline -->
								<div class="relative flex shrink-0 items-center" title="Priority: {PRIORITY_META[issue.priority].label}">
									<PriorityIcon priority={issue.priority} size={13} />
									<select
										aria-label="Priority for {issue.key}"
										value={issue.priority}
										onchange={(e) => api('PATCH', `/api/issues/${issue.id}`, { priority: (e.currentTarget as HTMLSelectElement).value })}
										class="absolute inset-0 cursor-pointer opacity-0"
									>
										{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
									</select>
								</div>

								<!-- Due date -->
								<span class={['hidden w-20 shrink-0 text-right font-mono text-label whitespace-nowrap md:inline', late ? 'text-danger' : 'text-text-3']}>
									{#if issue.dueDate}
										{fmtDate(issue.dueDate, { day: 'numeric', month: 'short' })}
									{:else}
										—
									{/if}
								</span>

								<!-- Assignee inline -->
								<select
									aria-label="Assignee for {issue.key}"
									value={issue.assigneeId ?? ''}
									onchange={(e) => {
										const v = (e.currentTarget as HTMLSelectElement).value;
										api('PATCH', `/api/issues/${issue.id}`, { assigneeId: v ? Number(v) : null });
									}}
									class="hidden h-7 w-29 shrink-0 truncate rounded-xs border border-transparent bg-transparent px-1.5 text-caption whitespace-nowrap text-text-2 outline-none hover:border-border focus:border-accent sm:block"
								>
									<option value="">Unassigned</option>
									{#each members.filter((m) => m.active) as m (m.id)}
										<option value={m.id}>{m.name}</option>
									{/each}
								</select>
							</div>

							<!-- Expanded nested subtasks -->
							{#if expandedRows[issue.id] && kids.length > 0}
								{#each kids as kid (kid.id)}
									<div class="flex items-center gap-2.5 bg-bg/50 py-1.5 pr-3 pl-12 hover:bg-surface-2/40">
										<StatusIcon status={kid.status} size={13} />
										<span class="w-16 shrink-0 font-mono text-label whitespace-nowrap text-text-3">{kid.key}</span>
										<button type="button" onclick={() => openIssue(kid.id)} class="min-w-0 flex-1 truncate text-left text-caption text-text-2 hover:text-text hover:underline">
											{kid.title}
										</button>
										{#if kid.assigneeId}
											{@const km = members.find((m) => m.id === kid.assigneeId)}
											{#if km}<Person name={km.name} hideName size="sm" />{/if}
										{/if}
									</div>
								{/each}
							{/if}
						{:else}
							<p class="px-4 py-3 text-caption text-text-3">No issues in {g.label}.</p>
						{/each}

						{#if addingGroup === g.key && project}
							<form
								onsubmit={(e) => {
									e.preventDefault();
									quickAdd(g);
								}}
								class="flex items-center gap-2 bg-bg px-3 py-2"
							>
								<Plus size={14} class="text-accent" />
								<input
									use:focusEl
									bind:value={quickTitle}
									placeholder="Type issue title and press Enter…"
									onkeydown={(e) => e.key === 'Escape' && (addingGroup = null)}
									class="min-w-0 flex-1 bg-transparent text-ui outline-none placeholder:text-text-3"
								/>
								<button type="button" onclick={() => (addingGroup = null)} class="text-caption text-text-3 hover:text-text">Cancel</button>
								<button type="submit" class="rounded-xs bg-accent px-2.5 py-1 text-caption font-medium text-accent-ink">Add</button>
							</form>
						{/if}
					</div>
				{/if}
			</section>
		{/each}
	</div>

	<!-- Floating Bulk Actions Bar -->
	{#if selected.size > 0}
		<div class="fixed bottom-16 left-1/2 z-40 flex -translate-x-1/2 flex-wrap items-center gap-2 rounded-md border border-border-strong bg-surface px-3.5 py-2 shadow-float md:bottom-5">
			<span class="font-mono text-caption font-medium text-text">{selected.size} selected</span>
			<span class="h-4 w-px bg-border"></span>
			<select
				aria-label="Bulk status"
				onchange={(e) => {
					const v = (e.currentTarget as HTMLSelectElement).value;
					if (v) bulkApply({ status: v }, 'Updated status');
					(e.currentTarget as HTMLSelectElement).value = '';
				}}
				class="h-7 rounded-xs border border-border bg-bg px-2 text-caption text-text-2"
			>
				<option value="">Set status…</option>
				{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
			</select>
			<select
				aria-label="Bulk priority"
				onchange={(e) => {
					const v = (e.currentTarget as HTMLSelectElement).value;
					if (v) bulkApply({ priority: v }, 'Updated priority');
					(e.currentTarget as HTMLSelectElement).value = '';
				}}
				class="h-7 rounded-xs border border-border bg-bg px-2 text-caption text-text-2"
			>
				<option value="">Set priority…</option>
				{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
			</select>
			<select
				aria-label="Bulk assignee"
				onchange={(e) => {
					const v = (e.currentTarget as HTMLSelectElement).value;
					if (v === '__none') bulkApply({ assigneeId: null }, 'Unassigned');
					else if (v) bulkApply({ assigneeId: Number(v) }, 'Assigned');
					(e.currentTarget as HTMLSelectElement).value = '';
				}}
				class="h-7 rounded-xs border border-border bg-bg px-2 text-caption text-text-2"
			>
				<option value="">Assign…</option>
				<option value="__none">Unassigned</option>
				{#each members.filter((m) => m.active) as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
			</select>
			{#if sprints.length}
				<select
					aria-label="Bulk sprint"
					onchange={(e) => {
						const v = (e.currentTarget as HTMLSelectElement).value;
						if (v === '__backlog') bulkApply({ sprintId: null }, 'Moved to backlog');
						else if (v) bulkApply({ sprintId: Number(v) }, 'Moved to sprint');
						(e.currentTarget as HTMLSelectElement).value = '';
					}}
					class="h-7 rounded-xs border border-border bg-bg px-2 text-caption text-text-2"
				>
					<option value="">Sprint…</option>
					<option value="__backlog">Backlog</option>
					{#each sprints as sp (sp.id)}<option value={sp.id}>{sp.name}</option>{/each}
				</select>
			{/if}
			<button type="button" onclick={() => bulkApply({ archived: true }, 'Archived issues')} class="h-7 rounded-xs border border-border px-2 text-caption text-text-2 hover:text-danger">
				Archive
			</button>
			<button type="button" onclick={() => (selected = new Set())} class="text-caption text-text-3 hover:text-text">Clear</button>
		</div>
	{/if}
</div>
