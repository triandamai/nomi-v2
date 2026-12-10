<script lang="ts">
	import { page } from '$app/state';
	import {
		Archive,
		BookOpen,
		Bot,
		Check,
		Cloud,
		Copy,
		ExternalLink,
		GitBranch,
		Link2,
		Maximize2,
		Minimize2,
		Paperclip,
		Plus,
		Rocket,
		Send,
		Star,
		Trash2,
		Upload,
		X,
	} from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { startWithAgentPrompt } from '$lib/domain/agent-work';
	import { parseMarkdown } from '$lib/domain/markdown';
	import { childIssues, DEFAULT_LABELS, labelDotClass, PRIORITY_META, STATUS_META, subtaskStats, suggestGitBranch, TYPE_META } from '$lib/domain/projects';
	import { ISSUE_PRIORITIES, ISSUE_STATUSES, ISSUE_TYPES, type IssueComment } from '$lib/domain/types';
	import type { AgentEvent } from '$lib/server/agent-tasks';
	import type { ProjectsWorkspace } from '$lib/server/projects-repo';
	import Person from '$lib/ui/Person.svelte';
	import { api, apiFormData, openIssue, toast, ui } from '$lib/ui/client.svelte';
	import MarkdownDoc from '$lib/ui/wiki/MarkdownDoc.svelte';
	import { memberName, timeAgo, type Workspace } from '$lib/ui/ws';
	import AgentPill from './AgentPill.svelte';
	import FileKindIcon from './FileKindIcon.svelte';
	import PrBadge from './PrBadge.svelte';
	import PriorityIcon from './PriorityIcon.svelte';
	import ProjectIcon from './ProjectIcon.svelte';
	import StatusIcon from './StatusIcon.svelte';

	const ws = $derived(page.data.ws as Workspace);
	const pm = $derived(page.data.pm as ProjectsWorkspace);
	const meId = $derived(page.data.user?.memberId ?? null);
	const currentUserId = $derived(page.data.user?.id ?? 0);

	const issue = $derived(ui.issueId ? (pm?.issues ?? []).find((i) => i.id === ui.issueId) ?? null : null);
	const project = $derived(issue ? (pm?.projects ?? []).find((p) => p.id === issue.projectId) ?? null : null);
	const projectIssues = $derived(issue ? (pm?.issues ?? []).filter((i) => !i.archived && i.projectId === issue.projectId) : []);
	const projectSprints = $derived(issue ? (pm?.sprints ?? []).filter((s) => s.projectId === issue.projectId) : []);
	const parentIssue = $derived(issue?.parentId ? projectIssues.find((i) => i.id === issue.parentId) ?? null : null);
	const kids = $derived(issue ? childIssues(projectIssues, issue.id) : []);
	const kidStats = $derived(issue ? subtaskStats(projectIssues, issue.id) : { done: 0, total: 0 });
	const issueFiles = $derived(issue ? (pm?.files ?? []).filter((f) => f.issueId === issue.id) : []);
	const isFav = $derived(Boolean(issue && meId != null && issue.favoritedBy.includes(meId)));

	let expanded = $state(false);
	let editingTitle = $state('');
	let editingDesc = $state(false);
	let descDraft = $state('');
	let newSubtask = $state('');
	let comments = $state<IssueComment[]>([]);
	let loadingComments = $state(false);
	let agentEvents = $state<AgentEvent[]>([]);
	const AGENT_EVENT_TEXT: Record<AgentEvent['event'], string> = {
		started: 'started',
		updated: 'updated',
		pr_linked: 'linked a PR',
		completed: 'finished',
		blocked: 'is blocked',
		auto_created: 'created this card',
	};
	let commentDraft = $state('');
	let showAttach = $state(false);
	let attachTitle = $state('');
	let attachUrl = $state('');
	let uploading = $state(false);
	let fileInput = $state<HTMLInputElement>();
	let confirmDelete = $state(false);
	let customLabel = $state('');
	const availableLabels = $derived([...new Set([...DEFAULT_LABELS, ...(pm?.issues ?? []).flatMap((i) => i.labels)])]);

	$effect(() => {
		const cur = issue;
		if (!cur) {
			comments = [];
			agentEvents = [];
			return;
		}
		editingTitle = cur.title;
		descDraft = cur.description;
		editingDesc = false;
		confirmDelete = false;
		showAttach = false;
		loadingComments = true;
		agentEvents = [];
		fetch(`/api/issues/${cur.id}/agent-events`)
			.then((r) => (r.ok ? r.json() : { events: [] }))
			.then((j) => {
				if (ui.issueId === cur.id) agentEvents = j.events ?? [];
			})
			.catch(() => {});
		fetch(`/api/issues/${cur.id}/comments`)
			.then((r) => (r.ok ? r.json() : { comments: [] }))
			.then((j) => {
				if (ui.issueId === cur.id) comments = j.comments ?? [];
			})
			.finally(() => {
				loadingComments = false;
			});
	});

	function close() {
		ui.issueId = null;
		expanded = false;
	}

	function modal(d: HTMLDialogElement) {
		d.showModal();
	}

	async function patch(data: Record<string, unknown>, msg?: string) {
		if (!issue) return;
		await api('PATCH', `/api/issues/${issue.id}`, data, msg);
	}

	async function saveTitle() {
		if (!issue) return;
		const t = editingTitle.trim();
		if (t && t !== issue.title) await patch({ title: t }, 'Saved');
	}

	async function saveDesc() {
		if (!issue) return;
		await patch({ description: descDraft }, 'Description updated');
		editingDesc = false;
	}

	async function toggleLabel(lbl: string) {
		if (!issue) return;
		const next = issue.labels.includes(lbl) ? issue.labels.filter((x) => x !== lbl) : [...issue.labels, lbl];
		await patch({ labels: next });
	}

	async function addCustomLabel() {
		const lbl = customLabel.trim().slice(0, 32);
		if (!issue || !lbl) return;
		customLabel = '';
		if (!issue.labels.includes(lbl)) {
			await patch({ labels: [...issue.labels, lbl] }, `Added label “${lbl}”`);
		}
	}

	async function addSubtask(e: SubmitEvent) {
		e.preventDefault();
		if (!issue || !newSubtask.trim()) return;
		const title = newSubtask.trim();
		newSubtask = '';
		await api(
			'POST',
			'/api/issues',
			{
				projectId: issue.projectId,
				parentId: issue.id,
				type: issue.type === 'epic' ? 'task' : 'subtask',
				title,
				status: 'todo',
			},
			'Subtask added',
		);
	}

	async function postComment(e?: Event) {
		e?.preventDefault();
		if (!issue || !commentDraft.trim()) return;
		const bodyText = commentDraft.trim();
		commentDraft = '';
		const created = await api<IssueComment>('POST', `/api/issues/${issue.id}/comments`, { body: bodyText });
		comments = [...comments, created];
	}

	async function toggleReaction(commentId: number, emoji: string) {
		if (!issue) return;
		const updated = await api<IssueComment>('PATCH', `/api/issues/${issue.id}/comments/${commentId}`, { emoji });
		comments = comments.map((c) => (c.id === commentId ? updated : c));
	}

	async function attachLink(e: SubmitEvent) {
		e.preventDefault();
		if (!issue || !attachTitle.trim() || !attachUrl.trim()) return;
		await api(
			'POST',
			`/api/projects/${issue.projectId}/files`,
			{ title: attachTitle.trim(), url: attachUrl.trim(), issueId: issue.id },
			'Link attached',
		);
		attachTitle = '';
		attachUrl = '';
		showAttach = false;
	}

	async function uploadDrive(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const f = input.files?.[0];
		if (!f || !issue) return;
		uploading = true;
		try {
			const form = new FormData();
			form.set('file', f);
			form.set('issueId', String(issue.id));
			form.set('shareWithTeam', 'true');
			await apiFormData(`/api/projects/${issue.projectId}/files`, form, `Uploaded ${f.name} to Google Drive`);
		} finally {
			uploading = false;
			input.value = '';
		}
	}

	const sel = 'h-7.5 w-full rounded-xs border border-transparent bg-transparent px-2 text-caption text-text outline-none hover:bg-surface-2 focus:border-accent focus:bg-bg';
</script>

{#if issue && project}
	<dialog
		use:modal
		aria-label="{issue.key} {issue.title}"
		onclose={close}
		onclick={(e) => e.target === e.currentTarget && close()}
		class={[
			'm-0 ml-auto h-full max-h-full bg-transparent p-0 text-text backdrop:bg-overlay/45 transition-all',
			expanded ? 'w-full max-w-5xl' : 'w-full max-w-[600px]',
		]}
	>
		<div class="flex h-full flex-col border-l border-border-strong bg-surface shadow-float">
			<!-- Top Bar -->
			<div class="flex h-12 shrink-0 items-center gap-2 border-b border-border px-4">
				<ProjectIcon icon={project.icon} color={project.color} size="xs" />
				<span class="truncate text-caption text-text-3">{project.name}</span>
				<span class="text-text-3">/</span>
				{#if parentIssue}
					<button type="button" onclick={() => openIssue(parentIssue.id)} class="font-mono text-caption text-text-3 hover:text-text hover:underline">{parentIssue.key}</button>
					<span class="text-text-3">/</span>
				{/if}
				<span class="shrink-0 font-mono text-caption font-medium text-text whitespace-nowrap">{issue.key}</span>
				<span class="flex-1"></span>

				<button
					type="button"
					onclick={() => patch({ status: issue.status === 'done' ? 'todo' : 'done' }, issue.status === 'done' ? 'Reopened' : 'Marked complete')}
					class={[
						'inline-flex h-7 items-center gap-1.5 rounded-sm border px-2.5 text-caption transition-colors',
						issue.status === 'done'
							? 'border-accent/50 bg-accent-bg text-accent'
							: 'border-border bg-bg text-text-2 hover:border-accent hover:text-text',
					]}
				>
					<Check size={13} />
					<span>{issue.status === 'done' ? 'Completed' : 'Mark complete'}</span>
				</button>

				<button
					type="button"
					onclick={() => patch({ favorite: !isFav })}
					title={isFav ? 'Unstar' : 'Star'}
					class={['inline-flex size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2', isFav && 'text-warning']}
				>
					<Star size={14} fill={isFav ? 'currentColor' : 'none'} />
				</button>

				<button
					type="button"
					onclick={() => {
						navigator.clipboard?.writeText(`${location.origin}/projects/${project.key}?issue=${issue.key}`);
						toast(`Copied ${issue.key} link`);
					}}
					title="Copy link"
					class="inline-flex size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
				>
					<Copy size={14} />
				</button>

				<button
					type="button"
					onclick={() => (expanded = !expanded)}
					title={expanded ? 'Shrink drawer' : 'Expand full width'}
					class="hidden size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text md:inline-flex"
				>
					{#if expanded}<Minimize2 size={14} />{:else}<Maximize2 size={14} />{/if}
				</button>

				<IconButton icon={X} label="Close" variant="ghost" onclick={close} />
			</div>

			<!-- Scrollable Body -->
			<div class="min-h-0 flex-1 overflow-y-auto px-5 py-5">
				<!-- Editable Title -->
				<textarea
					bind:value={editingTitle}
					rows="2"
					onblur={saveTitle}
					onkeydown={(e) => {
						if (e.key === 'Enter' && !e.shiftKey) {
							e.preventDefault();
							(e.currentTarget as HTMLTextAreaElement).blur();
						}
					}}
					aria-label="Issue title"
					class="w-full resize-none bg-transparent text-heading leading-snug font-semibold tracking-tight text-text outline-none focus:underline"
				></textarea>

				<!-- 2-Column Property Grid -->
				<dl class="mt-4 grid grid-cols-[118px_minmax(0,1fr)] items-center gap-x-2 gap-y-1 border-b border-border pb-5 text-caption">
					<dt class="text-text-3">Status</dt>
					<dd class="flex items-center gap-1.5">
						<StatusIcon status={issue.status} size={14} />
						<select value={issue.status} onchange={(e) => patch({ status: (e.currentTarget as HTMLSelectElement).value })} class={sel}>
							{#each ISSUE_STATUSES as st (st)}<option value={st}>{STATUS_META[st].label}</option>{/each}
						</select>
					</dd>

					<dt class="text-text-3">Priority</dt>
					<dd class="flex items-center gap-1.5">
						<PriorityIcon priority={issue.priority} size={14} />
						<select value={issue.priority} onchange={(e) => patch({ priority: (e.currentTarget as HTMLSelectElement).value })} class={sel}>
							{#each ISSUE_PRIORITIES as pr (pr)}<option value={pr}>{PRIORITY_META[pr].label}</option>{/each}
						</select>
					</dd>

					<dt class="text-text-3">Type</dt>
					<dd>
						<select value={issue.type} onchange={(e) => patch({ type: (e.currentTarget as HTMLSelectElement).value })} class={sel}>
							{#each ISSUE_TYPES as tp (tp)}<option value={tp}>{TYPE_META[tp].label}</option>{/each}
						</select>
					</dd>

					<dt class="text-text-3">Assignee</dt>
					<dd>
						<select
							value={issue.assigneeId ?? ''}
							onchange={(e) => {
								const v = (e.currentTarget as HTMLSelectElement).value;
								patch({ assigneeId: v ? Number(v) : null });
							}}
							class={sel}
						>
							<option value="">Unassigned</option>
							{#each ws.members.filter((m) => m.active) as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
						</select>
					</dd>

					<dt class="text-text-3">Parent / Epic</dt>
					<dd>
						<select
							value={issue.parentId ?? ''}
							onchange={(e) => {
								const v = (e.currentTarget as HTMLSelectElement).value;
								patch({ parentId: v ? Number(v) : null });
							}}
							class={sel}
						>
							<option value="">None</option>
							{#each projectIssues.filter((x) => x.id !== issue.id && (issue.type === 'subtask' ? x.type !== 'subtask' : x.type === 'epic')) as p (p.id)}
								<option value={p.id}>{p.key} · {p.title.slice(0, 44)}</option>
							{/each}
						</select>
					</dd>

					{#if projectSprints.length}
						<dt class="text-text-3">Sprint</dt>
						<dd>
							<select
								value={issue.sprintId ?? ''}
								onchange={(e) => {
									const v = (e.currentTarget as HTMLSelectElement).value;
									patch({ sprintId: v ? Number(v) : null });
								}}
								class={sel}
							>
								<option value="">Backlog</option>
								{#each projectSprints as sp (sp.id)}<option value={sp.id}>{sp.name}</option>{/each}
							</select>
						</dd>
					{/if}

					<dt class="text-text-3">Dates</dt>
					<dd class="flex items-center gap-2">
						<input
							type="date"
							aria-label="Start date"
							value={issue.startDate ?? ''}
							onchange={(e) => patch({ startDate: (e.currentTarget as HTMLInputElement).value || null })}
							class="h-7.5 flex-1 rounded-xs border border-transparent bg-transparent px-2 font-mono text-label text-text outline-none hover:bg-surface-2 focus:border-accent"
						/>
						<span class="text-text-3">→</span>
						<input
							type="date"
							aria-label="Due date"
							value={issue.dueDate ?? ''}
							onchange={(e) => patch({ dueDate: (e.currentTarget as HTMLInputElement).value || null })}
							class="h-7.5 flex-1 rounded-xs border border-transparent bg-transparent px-2 font-mono text-label text-text outline-none hover:bg-surface-2 focus:border-accent"
						/>
					</dd>

					<dt class="text-text-3">Estimate</dt>
					<dd>
						<input
							value={issue.estimate}
							placeholder="e.g. 2d, 4h"
							onblur={(e) => {
								const v = (e.currentTarget as HTMLInputElement).value.trim();
								if (v !== issue.estimate) patch({ estimate: v });
							}}
							class={sel}
						/>
					</dd>

					<dt class="self-start pt-1 text-text-3">Labels</dt>
					<dd class="flex flex-wrap items-center gap-1 pt-0.5">
						{#each availableLabels as lbl (lbl)}
							{@const activeLbl = issue.labels.includes(lbl)}
							<button
								type="button"
								onclick={() => toggleLabel(lbl)}
								class={[
									'inline-flex items-center gap-1 rounded-xs border px-1.5 py-0.5 text-[11px] transition-colors',
									activeLbl ? 'border-accent bg-accent-bg text-text' : 'border-border text-text-3 hover:border-border-strong hover:text-text',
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
							class="h-5.5 w-24 rounded-xs border border-dashed border-border bg-transparent px-1.5 text-[11px] text-text outline-none placeholder:text-text-3 focus:border-accent"
						/>
					</dd>

					<dt class="text-text-3">Blocked by</dt>
					<dd class="flex flex-wrap items-center gap-1.5">
						{#each issue.blockedByIds as depId (depId)}
							{@const dep = projectIssues.find((x) => x.id === depId)}
							{#if dep}
								<span class="inline-flex items-center gap-1 rounded-xs border border-danger/40 bg-danger-bg/60 px-1.5 py-0.5 font-mono text-[11px] text-danger">
									<button type="button" onclick={() => openIssue(dep.id)} class="hover:underline">{dep.key}</button>
									<button type="button" onclick={() => patch({ blockedByIds: issue.blockedByIds.filter((x) => x !== depId) })} aria-label="Remove blocker"><X size={10} /></button>
								</span>
							{/if}
						{/each}
						<select
							aria-label="Add blocking issue"
							onchange={(e) => {
								const v = Number((e.currentTarget as HTMLSelectElement).value);
								if (v && !issue.blockedByIds.includes(v)) patch({ blockedByIds: [...issue.blockedByIds, v] });
								(e.currentTarget as HTMLSelectElement).value = '';
							}}
							class="h-6.5 rounded-xs border border-border bg-bg px-1.5 text-label text-text-3"
						>
							<option value="">+ Add blocker</option>
							{#each projectIssues.filter((x) => x.id !== issue.id && !issue.blockedByIds.includes(x.id)) as cand (cand.id)}
								<option value={cand.id}>{cand.key} · {cand.title.slice(0, 32)}</option>
							{/each}
						</select>
					</dd>

					<dt class="text-text-3"><span class="inline-flex items-center gap-1"><GitBranch size={12} /> Git / PR</span></dt>
					<dd class="flex flex-col gap-1.5">
						<div class="flex flex-wrap items-center gap-1.5">
							<PrBadge {issue} />
							<button
								type="button"
								onclick={() => {
									const br = issue.githubBranch || suggestGitBranch(issue.key, issue.title, issue.type);
									navigator.clipboard?.writeText(`git checkout -b ${br}`);
									toast(`Copied: git checkout -b ${br}`);
								}}
								class="inline-flex h-6.5 items-center gap-1 rounded-xs border border-border bg-bg px-2 font-mono text-[10px] text-text-2 hover:border-accent hover:text-text"
								title="Mention {issue.key} in your branch name or PR title/body to auto-link"
							>
								<Copy size={10} /> Copy git branch
							</button>
							{#if issue.status === 'idea' || issue.status === 'todo'}
								<button
									type="button"
									onclick={() => {
										navigator.clipboard?.writeText(startWithAgentPrompt(issue));
										toast(`Copied a prompt for ${issue.key}. Paste it into your coding agent.`);
									}}
									class="inline-flex h-6.5 items-center gap-1 rounded-xs border border-border bg-bg px-2 font-mono text-[10px] text-text-2 hover:border-accent hover:text-text"
									title="Copies a prompt that makes any coding agent connected to Portal pick up {issue.key}"
								>
									<Bot size={10} /> Start with agent
								</button>
							{/if}
							<AgentPill {issue} />
						</div>
						<div class="grid grid-cols-2 gap-1.5">
							<input
								value={issue.githubBranch}
								placeholder={suggestGitBranch(issue.key, issue.title, issue.type)}
								onblur={(e) => {
									const v = (e.currentTarget as HTMLInputElement).value.trim();
									if (v !== issue.githubBranch) patch({ githubBranch: v });
								}}
								class="h-7 rounded-xs border border-border bg-bg px-2 font-mono text-label outline-none focus:border-accent"
							/>
							<input
								value={issue.wikiSlug}
								placeholder="Wiki slug (e.g. architecture)"
								onblur={(e) => {
									const v = (e.currentTarget as HTMLInputElement).value.trim();
									if (v !== issue.wikiSlug) patch({ wikiSlug: v });
								}}
								class="h-7 rounded-xs border border-border bg-bg px-2 font-mono text-label outline-none focus:border-accent"
							/>
						</div>
					</dd>
					{#if issue.wikiSlug || issue.releaseTag}
						<dt></dt>
						<dd class="flex flex-wrap gap-2 text-label">
							{#if issue.wikiSlug}
								<a href="/wiki/{issue.wikiSlug}" class="inline-flex items-center gap-1 text-accent hover:underline"><BookOpen size={11} /> /wiki/{issue.wikiSlug}</a>
							{/if}
							{#if issue.releaseTag}
								<a href="/releases" class="inline-flex items-center gap-1 text-accent hover:underline"><Rocket size={11} /> {issue.releaseTag}</a>
							{/if}
						</dd>
					{/if}
				</dl>

				<!-- Description -->
				<section class="mt-5 border-b border-border pb-5">
					<div class="mb-2 flex items-center justify-between">
						<h3 class="font-mono text-label tracking-label text-text-3 uppercase">Description</h3>
						{#if editingDesc}
							<div class="flex items-center gap-1.5">
								<Button variant="ghost" label="Cancel" onclick={() => { descDraft = issue.description; editingDesc = false; }} />
								<Button label="Save" onclick={saveDesc} />
							</div>
						{:else}
							<button type="button" onclick={() => (editingDesc = true)} class="text-caption text-text-3 hover:text-text">Edit</button>
						{/if}
					</div>
					{#if editingDesc}
						<textarea
							bind:value={descDraft}
							rows="7"
							placeholder="Write Markdown description, checklists, or links…"
							class="w-full rounded-sm border border-accent bg-bg p-3 text-ui leading-relaxed outline-none"
						></textarea>
					{:else if issue.description}
						<div class="text-ui">
							<MarkdownDoc blocks={parseMarkdown(issue.description).blocks} />
						</div>
					{:else}
						<button type="button" onclick={() => (editingDesc = true)} class="text-caption text-text-3 hover:text-text">Add a description…</button>
					{/if}
				</section>

				<!-- Child Tasks / Subtasks -->
				<section class="mt-5 border-b border-border pb-5">
					<div class="mb-2.5 flex items-center gap-2">
						<h3 class="font-mono text-label tracking-label text-text-3 uppercase">
							{issue.type === 'epic' ? 'Tasks in Epic' : 'Subtasks'}
						</h3>
						{#if kidStats.total > 0}
							<span class="font-mono text-label text-text-3">{kidStats.done}/{kidStats.total}</span>
							<div class="h-1.5 w-24 overflow-hidden rounded-full bg-surface-2">
								<div class="h-full rounded-full bg-accent" style="width: {Math.round((kidStats.done / kidStats.total) * 100)}%"></div>
							</div>
						{/if}
					</div>
					<div class="flex flex-col gap-1">
						{#each kids as kid (kid.id)}
							<div class="flex items-center gap-2 rounded-sm border border-border bg-bg px-2.5 py-1.5">
								<button
									type="button"
									onclick={() => api('PATCH', `/api/issues/${kid.id}`, { status: kid.status === 'done' ? 'todo' : 'done' })}
									aria-label="Toggle {kid.key}"
								>
									<StatusIcon status={kid.status} size={14} />
								</button>
								<span class="shrink-0 font-mono text-label text-text-3 whitespace-nowrap">{kid.key}</span>
								<button type="button" onclick={() => openIssue(kid.id)} class={['min-w-0 flex-1 truncate text-left text-caption hover:underline', kid.status === 'done' ? 'text-text-3 line-through' : 'text-text']}>
									{kid.title}
								</button>
							</div>
						{/each}
						<form onsubmit={addSubtask} class="mt-1 flex items-center gap-2">
							<Plus size={13} class="text-text-3" />
							<input
								bind:value={newSubtask}
								placeholder={issue.type === 'epic' ? 'Add task to epic…' : 'Add subtask…'}
								class="h-7.5 min-w-0 flex-1 bg-transparent text-caption outline-none placeholder:text-text-3"
							/>
							{#if newSubtask.trim()}
								<button type="submit" class="rounded-xs bg-accent px-2 py-1 text-label font-medium text-accent-ink">Add</button>
							{/if}
						</form>
					</div>
				</section>

				<!-- Files & Google Drive Attachments -->
				<section class="mt-5 border-b border-border pb-5">
					<div class="mb-2.5 flex flex-wrap items-center justify-between gap-2">
						<h3 class="inline-flex items-center gap-1.5 font-mono text-label tracking-label text-text-3 uppercase">
							<Paperclip size={12} /> Files & Drive Links ({issueFiles.length})
						</h3>
						<div class="flex items-center gap-1.5">
							{#if pm.google.connected}
								<input bind:this={fileInput} type="file" class="hidden" onchange={uploadDrive} />
								<button
									type="button"
									onclick={() => fileInput?.click()}
									disabled={uploading}
									class="inline-flex h-6.5 items-center gap-1 rounded-xs border border-border bg-bg px-2 text-label text-text-2 hover:border-accent hover:text-text"
								>
									<Upload size={11} /> {uploading ? 'Uploading…' : 'Drive upload'}
								</button>
							{:else}
								<a href="/api/auth/google/connect?next=/projects/{project.key}?issue={issue.key}" class="inline-flex h-6.5 items-center gap-1 rounded-xs border border-border bg-bg px-2 text-label text-accent hover:border-accent">
									<Cloud size={11} /> Connect Drive
								</a>
							{/if}
							<button
								type="button"
								onclick={() => (showAttach = !showAttach)}
								class="inline-flex h-6.5 items-center gap-1 rounded-xs border border-border bg-bg px-2 text-label text-text-2 hover:border-border-strong hover:text-text"
							>
								<Link2 size={11} /> Add link
							</button>
						</div>
					</div>

					{#if showAttach}
						<form onsubmit={attachLink} class="mb-3 flex flex-col gap-2 rounded-sm border border-border bg-bg p-2.5">
							<input bind:value={attachTitle} placeholder="File or Doc title" class="h-8 rounded-xs border border-border bg-surface px-2.5 text-caption outline-none focus:border-accent" />
							<div class="flex gap-2">
								<input bind:value={attachUrl} placeholder="https://docs.google.com/… or Drive URL" class="h-8 flex-1 rounded-xs border border-border bg-surface px-2.5 text-caption outline-none focus:border-accent" />
								<Button type="submit" label="Attach" />
							</div>
						</form>
					{/if}

					<div class="flex flex-col gap-1.5">
						{#each issueFiles as f (f.id)}
							{@const canTrash = f.managedByPortal && Boolean(f.driveFileId) && f.driveOwnerUserId === currentUserId}
							<div class="flex items-center gap-2 rounded-sm border border-border bg-bg px-2.5 py-1.5 text-caption">
								<FileKindIcon kind={f.fileKind} size="sm" />
								<a href={f.url} target="_blank" rel="noopener" class="flex min-w-0 flex-1 items-center gap-1 truncate text-text hover:underline">
									<span class="truncate">{f.title}</span>
									<ExternalLink size={11} class="shrink-0 text-text-3" />
								</a>
								<button
									type="button"
									onclick={() => api('DELETE', `/api/projects/${issue.projectId}/files/${f.id}`, undefined, 'Unlinked')}
									class="text-label text-text-3 hover:text-text"
								>
									Unlink
								</button>
								{#if canTrash}
									<button
										type="button"
										onclick={() => api('DELETE', `/api/projects/${issue.projectId}/files/${f.id}?trashInDrive=true`, undefined, 'Trashed in Drive')}
										class="text-label text-text-3 hover:text-danger"
									>
										Trash
									</button>
								{/if}
							</div>
						{:else}
							<p class="text-caption text-text-3">No files attached to {issue.key} yet.</p>
						{/each}
					</div>
				</section>

				{#if agentEvents.length}
					<section class="mt-5 border-b border-border pb-5">
						<h3 class="mb-3 inline-flex items-center gap-1.5 font-mono text-label tracking-label text-text-3 uppercase"><Bot size={12} /> Agent activity</h3>
						<ol class="flex flex-col gap-2">
							{#each agentEvents as ev (ev.id)}
								<li class="flex items-start gap-2 text-caption">
									<span class="mt-1.5 size-1.5 shrink-0 rounded-full {ev.event === 'blocked' ? 'bg-danger' : ev.event === 'completed' ? 'bg-crew-iris' : 'bg-accent'}" aria-hidden="true"></span>
									<div class="min-w-0 flex-1">
										<p class="text-text">
											<span class="font-medium">{ev.agentName}</span>
											<span class="text-text-2">{AGENT_EVENT_TEXT[ev.event]}</span>
											{#if ev.memberName}<span class="text-text-3">· for {ev.memberName}</span>{/if}
										</p>
										{#if ev.summary}<p class="truncate text-label text-text-3">{ev.summary}</p>{/if}
									</div>
									{#if ev.prUrl}<a href={ev.prUrl} target="_blank" rel="noopener" class="shrink-0 text-text-3 hover:text-text" aria-label="Open pull request"><ExternalLink size={12} /></a>{/if}
									<span class="shrink-0 font-mono text-label text-text-3">{timeAgo(ev.createdAt)}</span>
								</li>
							{/each}
						</ol>
					</section>
				{/if}

				<!-- Comments -->
				<section class="mt-5">
					<h3 class="mb-3 font-mono text-label tracking-label text-text-3 uppercase">Comments ({comments.length})</h3>
					{#if loadingComments}
						<p class="text-caption text-text-3">Loading comments…</p>
					{:else}
						<div class="flex flex-col gap-3">
							{#each comments as c (c.id)}
								{@const author = memberName(ws, c.authorId) ?? 'Team'}
								<div class="rounded-sm border border-border bg-bg p-3">
									<div class="mb-1.5 flex items-center justify-between gap-2 text-caption">
										<div class="flex items-center gap-2">
											<Person name={author} />
											<span class="text-label text-text-3">{timeAgo(c.createdAt)}</span>
										</div>
										<div class="flex items-center gap-1">
											{#each ['👍', '🎉', '👀'] as em (em)}
												{@const count = (c.reactions[em] ?? []).length}
												<button
													type="button"
													onclick={() => toggleReaction(c.id, em)}
													class={[
														'rounded-xs border px-1.5 py-0.5 text-[11px] transition-colors',
														meId && (c.reactions[em] ?? []).includes(meId)
															? 'border-accent bg-accent-bg text-text'
															: 'border-transparent text-text-3 hover:border-border',
													]}
												>
													{em}{#if count} <span class="font-mono">{count}</span>{/if}
												</button>
											{/each}
										</div>
									</div>
									<p class="text-ui leading-relaxed whitespace-pre-wrap text-text">{c.body}</p>
								</div>
							{/each}
						</div>
					{/if}

					<form onsubmit={postComment} class="mt-3 flex flex-col gap-2">
						<textarea
							bind:value={commentDraft}
							rows="2"
							placeholder="Write a comment… use @Mario, @Trian to notify teammates (⌘↵ to send)"
							onkeydown={(e) => {
								if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') postComment(e);
							}}
							class="w-full rounded-sm border border-border bg-bg px-3 py-2 text-ui outline-none focus:border-accent"
						></textarea>
						<div class="flex items-center justify-between">
							<div class="flex flex-wrap gap-1">
								{#each ws.members.filter((m) => m.active) as m (m.id)}
									<button
										type="button"
										onclick={() => (commentDraft = `${commentDraft}${commentDraft && !commentDraft.endsWith(' ') ? ' ' : ''}@${m.name} `)}
										class="rounded-xs border border-border px-1.5 py-0.5 text-[11px] text-text-3 hover:text-text"
									>
										@{m.name}
									</button>
								{/each}
							</div>
							<Button type="submit" iconStart={Send} label="Comment" disabled={!commentDraft.trim()} />
						</div>
					</form>
				</section>
			</div>

			<!-- Drawer Footer -->
			<div class="flex shrink-0 items-center justify-between border-t border-border px-4 py-2.5 text-caption">
				<div class="flex items-center gap-2">
					<button
						type="button"
						onclick={async () => {
							await patch({ archived: !issue.archived }, issue.archived ? 'Restored' : 'Archived');
							close();
						}}
						class="inline-flex items-center gap-1 text-text-3 hover:text-text"
					>
						<Archive size={13} /> {issue.archived ? 'Restore' : 'Archive'}
					</button>
					{#if confirmDelete}
						<Button
							variant="danger"
							label="Confirm delete"
							onclick={async () => {
								await api('DELETE', `/api/issues/${issue.id}`, undefined, `Deleted ${issue.key}`);
								close();
							}}
						/>
						<button type="button" onclick={() => (confirmDelete = false)} class="text-text-3 hover:text-text">Keep</button>
					{:else}
						<button type="button" onclick={() => (confirmDelete = true)} class="inline-flex items-center gap-1 text-text-3 hover:text-danger">
							<Trash2 size={13} /> Delete
						</button>
					{/if}
				</div>
				<span class="font-mono text-label text-text-3">Updated {timeAgo(issue.updatedAt)}</span>
			</div>
		</div>
	</dialog>
{/if}
