<script lang="ts">
	import { SlidersHorizontal } from '@lucide/svelte';
	import { labelDotClass, PRIORITY_META, STATUS_META, TYPE_META } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES, type Issue, type Member, type ProjectSprint } from '$lib/domain/types';
	import { api, openIssue } from '$lib/ui/client.svelte';
	import PriorityIcon from './PriorityIcon.svelte';
	import StatusIcon from './StatusIcon.svelte';

	let {
		issues,
		allProjectIssues,
		members,
		sprints,
		today,
	}: {
		issues: Issue[];
		allProjectIssues: Issue[];
		members: Member[];
		sprints: ProjectSprint[];
		today: string;
	} = $props();

	let cols = $state({
		type: true,
		status: true,
		priority: true,
		epic: true,
		assignee: true,
		labels: true,
		due: true,
		estimate: false,
		sprint: false,
	});
	let colMenu = $state(false);

	const parentById = (id: number | null) => (id ? allProjectIssues.find((i) => i.id === id) ?? null : null);
</script>

<div class="flex h-full min-h-0 flex-col px-5 py-4 md:px-6">
	<div class="mb-3 flex items-center justify-between">
		<span class="font-mono text-label text-text-3">{issues.length} rows</span>
		<div class="relative">
			<button
				type="button"
				onclick={() => (colMenu = !colMenu)}
				class="inline-flex h-7 items-center gap-1.5 rounded-sm border border-border bg-surface px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text"
			>
				<SlidersHorizontal size={13} /> Columns
			</button>
			{#if colMenu}
				<div class="absolute right-0 z-30 mt-1 w-44 rounded-md border border-border-strong bg-surface p-2 shadow-float">
					{#each Object.keys(cols) as key (key)}
						<label class="flex cursor-pointer items-center gap-2 rounded-xs px-2 py-1 text-caption capitalize hover:bg-surface-2">
							<input type="checkbox" bind:checked={cols[key as keyof typeof cols]} class="accent-accent" />
							<span>{key}</span>
						</label>
					{/each}
				</div>
			{/if}
		</div>
	</div>

	<div class="min-h-0 flex-1 overflow-auto rounded-md border border-border bg-surface">
		<table class="w-full border-collapse text-left text-caption">
			<thead class="sticky top-0 z-10 border-b border-border bg-bg font-mono text-label tracking-label text-text-3 uppercase">
				<tr>
					<th class="px-3 py-2.5 font-normal">Key</th>
					<th class="min-w-64 px-3 py-2.5 font-normal">Title</th>
					{#if cols.type}<th class="px-3 py-2.5 font-normal">Type</th>{/if}
					{#if cols.status}<th class="px-3 py-2.5 font-normal">Status</th>{/if}
					{#if cols.priority}<th class="px-3 py-2.5 font-normal">Priority</th>{/if}
					{#if cols.epic}<th class="px-3 py-2.5 font-normal">Parent</th>{/if}
					{#if cols.assignee}<th class="px-3 py-2.5 font-normal">Assignee</th>{/if}
					{#if cols.labels}<th class="px-3 py-2.5 font-normal">Labels</th>{/if}
					{#if cols.due}<th class="px-3 py-2.5 font-normal">Due</th>{/if}
					{#if cols.estimate}<th class="px-3 py-2.5 font-normal">Est.</th>{/if}
					{#if cols.sprint}<th class="px-3 py-2.5 font-normal">Sprint</th>{/if}
				</tr>
			</thead>
			<tbody class="divide-y divide-border">
				{#each issues as issue (issue.id)}
					{@const parent = parentById(issue.parentId)}
					{@const late = issue.status !== 'done' && issue.dueDate && issue.dueDate < today}
					<tr class="hover:bg-surface-2/40">
						<td class="px-3 py-2 font-mono whitespace-nowrap text-text-3">{issue.key}</td>
						<td class="px-3 py-2">
							<button type="button" onclick={() => openIssue(issue.id)} class="text-left text-ui font-medium text-text hover:underline">
								{issue.title}
							</button>
						</td>
						{#if cols.type}
							<td class="px-3 py-2 whitespace-nowrap text-text-3">{TYPE_META[issue.type].label}</td>
						{/if}
						{#if cols.status}
							<td class="px-3 py-2 whitespace-nowrap">
								<div class="inline-flex items-center gap-1.5">
									<StatusIcon status={issue.status} size={13} />
									<select
										value={issue.status}
										onchange={(e) => api('PATCH', `/api/issues/${issue.id}`, { status: (e.currentTarget as HTMLSelectElement).value })}
										class="bg-transparent text-caption text-text outline-none"
									>
										{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
									</select>
								</div>
							</td>
						{/if}
						{#if cols.priority}
							<td class="px-3 py-2 whitespace-nowrap">
								<div class="inline-flex items-center gap-1.5">
									<PriorityIcon priority={issue.priority} size={13} />
									<select
										value={issue.priority}
										onchange={(e) => api('PATCH', `/api/issues/${issue.id}`, { priority: (e.currentTarget as HTMLSelectElement).value })}
										class="bg-transparent text-caption text-text-2 outline-none"
									>
										{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
									</select>
								</div>
							</td>
						{/if}
						{#if cols.epic}
							<td class="px-3 py-2 whitespace-nowrap">
								{#if parent}
									<button type="button" onclick={() => openIssue(parent.id)} class="font-mono text-label text-text-3 hover:text-text hover:underline">{parent.key}</button>
								{:else}
									<span class="text-text-3">—</span>
								{/if}
							</td>
						{/if}
						{#if cols.assignee}
							<td class="px-3 py-2 whitespace-nowrap">
								<select
									value={issue.assigneeId ?? ''}
									onchange={(e) => {
										const v = (e.currentTarget as HTMLSelectElement).value;
										api('PATCH', `/api/issues/${issue.id}`, { assigneeId: v ? Number(v) : null });
									}}
									class="bg-transparent text-caption text-text-2 outline-none"
								>
									<option value="">Unassigned</option>
									{#each members.filter((m) => m.active) as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
								</select>
							</td>
						{/if}
						{#if cols.labels}
							<td class="px-3 py-2 whitespace-nowrap">
								<div class="flex items-center gap-1">
									{#each issue.labels as lbl (lbl)}
										<span class="inline-flex items-center gap-1 rounded-xs bg-surface-2 px-1.5 py-0.5 text-[11px] text-text-2">
											<span class={['size-1.5 rounded-full', labelDotClass(lbl)]}></span>
											{lbl}
										</span>
									{/each}
								</div>
							</td>
						{/if}
						{#if cols.due}
							<td class="px-3 py-2 whitespace-nowrap">
								<input
									type="date"
									value={issue.dueDate ?? ''}
									onchange={(e) => api('PATCH', `/api/issues/${issue.id}`, { dueDate: (e.currentTarget as HTMLInputElement).value || null })}
									class={['bg-transparent font-mono text-label outline-none', late ? 'text-danger' : 'text-text-2']}
								/>
							</td>
						{/if}
						{#if cols.estimate}
							<td class="px-3 py-2 font-mono whitespace-nowrap text-text-3">{issue.estimate || '—'}</td>
						{/if}
						{#if cols.sprint}
							<td class="px-3 py-2 whitespace-nowrap text-text-2">
								{sprints.find((s) => s.id === issue.sprintId)?.name ?? 'Backlog'}
							</td>
						{/if}
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
</div>
