<script lang="ts">
	import { page } from '$app/state';
	import { X } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { DEFAULT_LABELS, labelDotClass, PRIORITY_META, STATUS_META, TYPE_META } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES, ISSUE_TYPES, type IssuePriority, type IssueStatus, type IssueType } from '$lib/domain/types';
	import type { ProjectsWorkspace } from '$lib/server/projects-repo';
	import { api, FieldErrors, openIssue, ui } from '../client.svelte';
	import type { Workspace } from '../ws';

	const ws = $derived(page.data.ws as Workspace);
	const pm = $derived(page.data.pm as ProjectsWorkspace);

	let projectId = $state<number>(0);
	let type = $state<IssueType>('task');
	let parentId = $state<number | null>(null);
	let sprintId = $state<number | null>(null);
	let title = $state('');
	let description = $state('');
	let status = $state<IssueStatus>('todo');
	let priority = $state<IssuePriority>('medium');
	let assigneeId = $state<number | null>(null);
	let dueDate = $state('');
	let estimate = $state('');
	let labels = $state<string[]>([]);
	let customLabel = $state('');
	let errors = $state<Record<string, string>>({});
	const otherErrors = $derived(
		Object.entries(errors)
			.filter(([k]) => k !== 'title')
			.map(([, v]) => v)
			.join(' '),
	);
	let saving = $state(false);
	const availableLabels = $derived([...new Set([...DEFAULT_LABELS, ...(pm?.issues ?? []).flatMap((i) => i.labels), ...labels])]);

	const activeProjects = $derived((pm?.projects ?? []).filter((p) => !p.archived));
	const parentCandidates = $derived(
		(pm?.issues ?? []).filter((i) => !i.archived && i.projectId === projectId && (type === 'subtask' ? i.type !== 'subtask' : i.type === 'epic')),
	);
	const projectSprints = $derived((pm?.sprints ?? []).filter((s) => s.projectId === projectId && s.status !== 'completed'));

	$effect.pre(() => {
		if (!ui.newIssue) return;
		const preset = ui.newIssue;
		projectId = preset.projectId ?? activeProjects[0]?.id ?? 0;
		type = preset.type ?? 'task';
		parentId = preset.parentId ?? null;
		sprintId = preset.sprintId ?? null;
		title = '';
		description = '';
		status = preset.status ?? 'todo';
		priority = 'medium';
		assigneeId = null;
		dueDate = preset.dueDate ?? '';
		estimate = '';
		labels = [];
		errors = {};
	});

	function toggleLabel(l: string) {
		labels = labels.includes(l) ? labels.filter((x) => x !== l) : [...labels, l];
	}

	function addCustomLabel() {
		const lbl = customLabel.trim().slice(0, 32);
		if (!lbl) return;
		customLabel = '';
		if (!labels.includes(lbl)) labels = [...labels, lbl];
	}

	function close() {
		ui.newIssue = null;
	}

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}

	async function submit(e?: Event) {
		e?.preventDefault();
		if (saving || !projectId) return;
		saving = true;
		errors = {};
		try {
			const created = await api<{ id: number; key: string }>(
				'POST',
				'/api/issues',
				{
					projectId,
					type,
					parentId,
					sprintId,
					title,
					description,
					status,
					priority,
					assigneeId,
					dueDate: dueDate || null,
					estimate,
					labels,
				},
				'Issue created',
			);
			close();
			openIssue(created.id);
		} catch (err) {
			if (err instanceof FieldErrors) errors = err.errors;
		} finally {
			saving = false;
		}
	}
</script>

{#if ui.newIssue}
	<dialog
		use:modal
		aria-label="New issue"
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class="m-auto w-[min(620px,calc(100vw-2rem))] rounded-md border border-border-strong bg-surface p-0 text-text shadow-float backdrop:bg-overlay/50"
	>
		<form onsubmit={submit} class="flex flex-col">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<select
						aria-label="Project"
						bind:value={projectId}
						class="h-7 rounded-xs border border-border bg-bg px-2 font-mono text-caption text-text outline-none focus:border-accent"
					>
						{#each activeProjects as p (p.id)}
							<option value={p.id}>{p.key} · {p.name}</option>
						{/each}
					</select>
					<select
						aria-label="Issue type"
						bind:value={type}
						class="h-7 rounded-xs border border-border bg-bg px-2 text-caption text-text-2 outline-none focus:border-accent"
					>
						{#each ISSUE_TYPES as t (t)}
							<option value={t}>{TYPE_META[t].label}</option>
						{/each}
					</select>
				</div>
				<IconButton icon={X} label="Close" variant="ghost" onclick={close} />
			</div>

			<div class="flex flex-col gap-3.5 p-5">
				<div>
					<input
						bind:value={title}
						placeholder="Issue title"
						class="w-full bg-transparent text-heading font-semibold outline-none placeholder:text-text-3"
					/>
					{#if errors.title}<p class="mt-1 text-caption text-danger">{errors.title}</p>{/if}
				</div>

				<textarea
					bind:value={description}
					rows="4"
					onkeydown={(e) => {
						if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') submit(e);
					}}
					placeholder="Add description, acceptance criteria, or Markdown notes…"
					class="w-full rounded-sm border border-border bg-bg px-3 py-2 text-ui leading-relaxed outline-none focus:border-accent"
				></textarea>

				<div class="grid gap-2.5 sm:grid-cols-3">
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">Status</span>
						<select bind:value={status} class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent">
							{#each ISSUE_STATUSES as st (st)}
								<option value={st}>{STATUS_META[st].label}</option>
							{/each}
						</select>
					</label>
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">Priority</span>
						<select bind:value={priority} class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent">
							{#each ISSUE_PRIORITIES as pr (pr)}
								<option value={pr}>{PRIORITY_META[pr].label}</option>
							{/each}
						</select>
					</label>
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">Assignee</span>
						<select bind:value={assigneeId} class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent">
							<option value={null}>Unassigned</option>
							{#each ws.members.filter((m) => m.active) as m (m.id)}
								<option value={m.id}>{m.name}</option>
							{/each}
						</select>
					</label>
				</div>

				<div class="grid gap-2.5 sm:grid-cols-3">
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">{type === 'subtask' ? 'Parent task' : 'Epic'}</span>
						<select bind:value={parentId} class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent">
							<option value={null}>None</option>
							{#each parentCandidates as p (p.id)}
								<option value={p.id}>{p.key} · {p.title.slice(0, 42)}</option>
							{/each}
						</select>
					</label>
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">Due date</span>
						<input type="date" bind:value={dueDate} class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent" />
					</label>
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">Estimate</span>
						<input bind:value={estimate} placeholder="e.g. 2d, 4h" class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent" />
					</label>
				</div>

				{#if projectSprints.length}
					<label class="flex flex-col gap-1">
						<span class="font-mono text-label tracking-label text-text-3 uppercase">Sprint</span>
						<select bind:value={sprintId} class="h-8 rounded-sm border border-border bg-bg px-2 text-caption outline-none focus:border-accent">
							<option value={null}>Backlog</option>
							{#each projectSprints as sp (sp.id)}
								<option value={sp.id}>{sp.name} ({sp.status})</option>
							{/each}
						</select>
					</label>
				{/if}

				<div>
					<span class="mb-1.5 block font-mono text-label tracking-label text-text-3 uppercase">Labels</span>
					<div class="flex flex-wrap items-center gap-1.5">
						{#each availableLabels as lbl (lbl)}
							<button
								type="button"
								onclick={() => toggleLabel(lbl)}
								class={[
									'inline-flex items-center gap-1.5 rounded-sm border px-2 py-0.5 text-caption transition-colors',
									labels.includes(lbl)
										? 'border-accent bg-accent-bg text-text'
										: 'border-border bg-bg text-text-2 hover:border-border-strong hover:text-text',
								]}
							>
								<span class={['size-1.5 rounded-full', labelDotClass(lbl)]}></span>
								{lbl}
							</button>
						{/each}
						<input
							bind:value={customLabel}
							placeholder="+ New label"
							aria-label="Add custom label"
							onkeydown={(e) => {
								if (e.key === 'Enter') {
									e.preventDefault();
									addCustomLabel();
								}
							}}
							onblur={() => customLabel.trim() && addCustomLabel()}
							class="h-6.5 w-28 rounded-sm border border-dashed border-border bg-bg px-2 text-caption text-text outline-none placeholder:text-text-3 focus:border-accent"
						/>
					</div>
				</div>
			</div>

			<div class="flex items-center justify-between border-t border-border px-4 py-3">
				<span class="font-mono text-label text-text-3">⌘↵ to create</span>
				<div class="flex items-center gap-2">
					{#if otherErrors}<p class="mr-auto text-caption text-danger" role="alert">{otherErrors}</p>{/if}
					<Button variant="ghost" label="Cancel" onclick={close} />
					<Button type="submit" label={saving ? 'Creating…' : 'Create issue'} disabled={saving} />
				</div>
			</div>
		</form>
	</dialog>
{/if}
