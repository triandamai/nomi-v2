<script lang="ts">
	import { Calendar, ChevronRight, MessageSquare, Paperclip, Plus } from '@lucide/svelte';
	import { fmtDate } from '$lib/domain/dates';
	import { labelDotClass, STATUS_META, subtaskStats } from '$lib/domain/projects';
	import { ISSUE_STATUSES, type Issue, type IssueStatus, type Member, type Project } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, openNewIssue } from '$lib/ui/client.svelte';
	import AgentPill from './AgentPill.svelte';
	import PrBadge from './PrBadge.svelte';
	import PriorityIcon from './PriorityIcon.svelte';
	import StatusIcon from './StatusIcon.svelte';

	let {
		project,
		issues,
		allProjectIssues,
		members,
		today,
		onContextMenu,
	}: {
		project: Project;
		issues: Issue[];
		allProjectIssues: Issue[];
		members: Member[];
		today: string;
		onContextMenu?: (e: MouseEvent, issue: Issue) => void;
	} = $props();

	let dragId = $state<number | null>(null);
	let dropCol = $state<IssueStatus | null>(null);
	let collapsedCols = $state<Record<string, boolean>>({});
	let addingCol = $state<IssueStatus | null>(null);
	let quickTitle = $state('');

	const focusEl = (node: HTMLInputElement) => {
		node.focus();
	};
	const memberById = (id: number | null) => (id ? members.find((m) => m.id === id) ?? null : null);
	const epicById = (id: number | null) => (id ? allProjectIssues.find((i) => i.id === id) ?? null : null);

	async function dropOnColumn(status: IssueStatus) {
		const id = dragId;
		dragId = null;
		dropCol = null;
		if (!id) return;
		const existing = allProjectIssues.find((i) => i.id === id);
		if (!existing || existing.status === status) return;
		await api('PATCH', `/api/issues/${id}`, { status }, `Moved ${existing.key} to ${STATUS_META[status].label}`);
	}

	async function quickAdd(status: IssueStatus) {
		const title = quickTitle.trim();
		if (!title) {
			addingCol = null;
			return;
		}
		quickTitle = '';
		addingCol = null;
		await api('POST', '/api/issues', { projectId: project.id, title, status, type: 'task' }, 'Issue added');
	}
</script>

<div class="flex h-full min-h-0 gap-3.5 overflow-x-auto px-5 py-4 md:px-6">
	{#each ISSUE_STATUSES as status (status)}
		{@const colIssues = issues.filter((i) => i.status === status)}
		{@const collapsed = Boolean(collapsedCols[status])}
		<div
			role="region"
			aria-label="{STATUS_META[status].label} column"
			ondragover={(e) => {
				e.preventDefault();
				dropCol = status;
			}}
			ondragleave={() => {
				if (dropCol === status) dropCol = null;
			}}
			ondrop={(e) => {
				e.preventDefault();
				dropOnColumn(status);
			}}
			class={[
				'flex shrink-0 flex-col rounded-md border transition-colors',
				collapsed ? 'w-11 items-center py-2.5' : 'w-74',
				dropCol === status ? 'border-accent bg-accent-bg/15' : 'border-border/70 bg-surface/40',
			]}
		>
			{#if collapsed}
				<button
					type="button"
					onclick={() => (collapsedCols = { ...collapsedCols, [status]: false })}
					class="flex flex-col items-center gap-3 text-text-2 hover:text-text"
					title="Expand {STATUS_META[status].label}"
				>
					<StatusIcon {status} size={14} />
					<span class="font-mono text-label text-text-3">{colIssues.length}</span>
					<span class="text-caption font-medium [writing-mode:vertical-rl]">{STATUS_META[status].label}</span>
				</button>
			{:else}
				<!-- Column Header -->
				<div class="flex items-center gap-2 px-3 py-2.5">
					<StatusIcon {status} size={14} />
					<button
						type="button"
						onclick={() => (collapsedCols = { ...collapsedCols, [status]: true })}
						class="flex items-center gap-1.5 text-ui font-medium text-text hover:opacity-80"
						title="Collapse column"
					>
						<span>{STATUS_META[status].label}</span>
					</button>
					<span class="font-mono text-label text-text-3">{colIssues.length}</span>
					<span class="flex-1"></span>
					<button
						type="button"
						onclick={() => {
							addingCol = status;
							quickTitle = '';
						}}
						title="Add issue to {STATUS_META[status].label}"
						class="inline-flex size-6 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
					>
						<Plus size={14} />
					</button>
				</div>

				<!-- Cards -->
				<div class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-2 pb-2">
					{#each colIssues as issue (issue.id)}
						{@const assignee = memberById(issue.assigneeId)}
						{@const parent = epicById(issue.parentId)}
						{@const kids = subtaskStats(allProjectIssues, issue.id)}
						{@const late = issue.status !== 'done' && issue.dueDate && issue.dueDate < today}
						{@const isToday = issue.dueDate === today}
						<div
							role="button"
							tabindex="0"
							draggable="true"
							ondragstart={() => (dragId = issue.id)}
							ondragend={() => {
								dragId = null;
								dropCol = null;
							}}
							onclick={() => openIssue(issue.id)}
							onkeydown={(e) => e.key === 'Enter' && openIssue(issue.id)}
							oncontextmenu={(e) => onContextMenu?.(e, issue)}
							class={[
								'group flex cursor-pointer flex-col gap-2 rounded-sm border border-border bg-surface p-3 text-left transition-all hover:border-border-strong',
								dragId === issue.id && 'opacity-50',
							]}
						>
							{#if issue.labels.length || parent}
								<div class="flex flex-wrap items-center gap-1">
									{#each issue.labels.slice(0, 3) as lbl (lbl)}
										<span class="inline-flex items-center gap-1 rounded-xs bg-surface-2 px-1.5 py-0.5 text-[11px] leading-none text-text-2">
											<span class={['size-1.5 rounded-full', labelDotClass(lbl)]}></span>
											{lbl}
										</span>
									{/each}
									{#if parent}
										<span class="max-w-full truncate rounded-xs border border-border px-1.5 py-0.5 font-mono text-[10px] leading-none text-text-3" title={parent.title}>
											{parent.key}
										</span>
									{/if}
								</div>
							{/if}

							<p class="text-ui leading-snug font-medium text-text">{issue.title}</p>

							{#if kids.total > 0}
								{@const pct = Math.round((kids.done / kids.total) * 100)}
								<div class="flex items-center gap-2">
									<span class="font-mono text-[11px] text-text-3">{kids.done}/{kids.total}</span>
									<div class="h-1 flex-1 overflow-hidden rounded-full bg-surface-2">
										<div class="h-full rounded-full bg-accent" style="width: {pct}%"></div>
									</div>
								</div>
							{/if}

							<div class="mt-0.5 flex items-center gap-2 text-[11px] text-text-3">
								<span class="shrink-0 font-mono whitespace-nowrap text-text-3">{issue.key}</span>
								<PriorityIcon priority={issue.priority} size={13} />
								<PrBadge {issue} compact />
								<AgentPill {issue} />
								{#if issue.dueDate}
									<span class={['inline-flex shrink-0 items-center gap-1 whitespace-nowrap', late ? 'text-danger' : isToday ? 'text-warning' : 'text-text-3']}>
										<Calendar size={11} />
										{isToday ? 'Today' : fmtDate(issue.dueDate, { day: 'numeric', month: 'short' })}
									</span>
								{/if}
								{#if issue.commentCount > 0}
									<span class="inline-flex shrink-0 items-center gap-0.5"><MessageSquare size={11} />{issue.commentCount}</span>
								{/if}
								{#if issue.fileCount > 0}
									<span class="inline-flex shrink-0 items-center gap-0.5"><Paperclip size={11} />{issue.fileCount}</span>
								{/if}
								<span class="flex-1"></span>
								{#if assignee}
									<Person name={assignee.name} hideName size="sm" />
								{/if}
							</div>
						</div>
					{/each}

					{#if addingCol === status}
						<form
							onsubmit={(e) => {
								e.preventDefault();
								quickAdd(status);
							}}
							class="flex flex-col gap-2 rounded-sm border border-accent bg-surface p-2.5"
						>
							<input
								use:focusEl
								bind:value={quickTitle}
								placeholder="Issue title…"
								onkeydown={(e) => e.key === 'Escape' && (addingCol = null)}
								class="w-full bg-transparent text-ui outline-none placeholder:text-text-3"
							/>
							<div class="flex items-center justify-between">
								<button
									type="button"
									onclick={() => {
										addingCol = null;
										openNewIssue({ projectId: project.id, status });
									}}
									class="inline-flex items-center gap-0.5 text-label text-text-3 hover:text-text"
								>
									Full form <ChevronRight size={11} />
								</button>
								<div class="flex items-center gap-1.5">
									<button type="button" onclick={() => (addingCol = null)} class="rounded-xs px-2 py-1 text-label text-text-3 hover:text-text">Cancel</button>
									<button type="submit" class="rounded-xs bg-accent px-2.5 py-1 text-label font-medium text-accent-ink">Add</button>
								</div>
							</div>
						</form>
					{:else}
						<button
							type="button"
							onclick={() => {
								addingCol = status;
								quickTitle = '';
							}}
							class="flex h-8 items-center gap-1.5 rounded-sm px-2.5 text-caption text-text-3 hover:bg-surface-2 hover:text-text"
						>
							<Plus size={13} /> Add issue
						</button>
					{/if}
				</div>
			{/if}
		</div>
	{/each}
</div>
