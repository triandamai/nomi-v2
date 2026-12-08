<script lang="ts">
	import { goto } from '$app/navigation';
	import { ArrowUpRight, Bot, FolderKanban, Hash, Lock, MessageSquare, Plus, Sparkles } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { addDays, fmtDate, weekStart } from '$lib/domain/dates';
	import { PROJECT_STATUS_META, projectHealth } from '$lib/domain/projects';
	import { weekNeeds } from '$lib/domain/schedule';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import Person from '$lib/ui/Person.svelte';
	import Pill from '$lib/ui/Pill.svelte';
	import PostRow from '$lib/ui/PostRow.svelte';
	import Section from '$lib/ui/Section.svelte';
	import { agent, ask } from '$lib/ui/agent.svelte';
	import { api, openIssue, openNewIssue, openPost, ui } from '$lib/ui/client.svelte';
	import { chatUi, getPreferredChatHref } from '$lib/ui/chat/chat.svelte';
	import { isAgentLive } from '$lib/domain/agent-work';
	import AgentPill from '$lib/ui/pm/AgentPill.svelte';
	import PriorityIcon from '$lib/ui/pm/PriorityIcon.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import { attention, dmFor, isTbd, memberName, timeAgo } from '$lib/ui/ws';

	let { data } = $props();
	let nomiAsk = $state('');
	let myTab = $state<'upcoming' | 'overdue' | 'completed'>('upcoming');

	function askNomi(e: SubmitEvent) {
		e.preventDefault();
		if (!nomiAsk.trim()) return (ui.agent = true);
		ui.agent = true;
		ask(nomiAsk);
		nomiAsk = '';
	}

	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const t = $derived(ws.today);
	const ws0 = $derived(weekStart(t));
	const me = $derived(ws.members.find((m) => m.id === data.user.memberId) ?? null);
	const greeting = $derived.by(() => {
		const h = Number(new Intl.DateTimeFormat('en-GB', { hour: 'numeric', timeZone: 'Asia/Jakarta', hour12: false }).format(new Date()));
		return h < 11 ? 'Pagi' : h < 15 ? 'Siang' : h < 18 ? 'Sore' : 'Malam';
	});

	const activeProjects = $derived(pm.projects.filter((p) => !p.archived));
	const activeTasks = $derived(pm.issues.filter((i) => !i.archived && i.type !== 'epic'));
	const openTasks = $derived(activeTasks.filter((i) => i.status !== 'done'));
	const completedTasks = $derived(activeTasks.filter((i) => i.status === 'done'));
	const overdueTasks = $derived(openTasks.filter((i) => i.dueDate && i.dueDate < t));
	const myTasksAll = $derived(activeTasks.filter((i) => i.assigneeId === me?.id));
	const myTasksShown = $derived.by(() => {
		if (myTab === 'completed') return myTasksAll.filter((i) => i.status === 'done').slice(0, 6);
		if (myTab === 'overdue') return myTasksAll.filter((i) => i.status !== 'done' && i.dueDate && i.dueDate < t).slice(0, 6);
		return myTasksAll.filter((i) => i.status !== 'done').slice(0, 6);
	});

	const agentWork = $derived(
		openTasks
			.filter((i) => isAgentLive(i) || (i.agentState === 'blocked' && i.agentName))
			.sort((a, b) => (b.agentUpdatedAt ?? '').localeCompare(a.agentUpdatedAt ?? '')),
	);

	const upcomingDeadlines = $derived(
		openTasks
			.filter((i) => i.dueDate && i.dueDate >= t)
			.sort((a, b) => a.dueDate!.localeCompare(b.dueDate!))
			.slice(0, 8),
	);

	const upcomingPosts = $derived(ws.posts.filter((p) => p.status !== 'posted' && p.date && p.date >= t && p.date <= addDays(t, 6)));
	const att = $derived(attention(ws));
	const postedWeek = $derived(ws.posts.filter((p) => p.status === 'posted' && p.date && p.date >= ws0 && p.date <= addDays(ws0, 6)).length);
	const target = $derived(ws.members.filter((m) => m.isFounder && m.active).length * (ws.settings.targets.reels + ws.settings.targets.x) + ws.settings.slots.length);

	const projectById = (id: number) => pm.projects.find((p) => p.id === id);
</script>

<PageHeader title="{greeting}, {data.user.name.split(' ')[0]}" sub="{fmtDate(t, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })} · Everything across Nomi Portal.">
	{#snippet actions()}
		<div class="flex flex-wrap items-center gap-2">
			<Button variant="secondary" iconStart={FolderKanban} label="New project" onclick={() => (ui.newProject = true)} />
			<Button iconStart={Plus} label="New issue" onclick={() => openNewIssue({ projectId: activeProjects[0]?.id })} />
		</div>
	{/snippet}
</PageHeader>

<!-- KPI Strip -->
<div class="mb-7 grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border md:grid-cols-4">
	{#each [
		['Active projects', String(activeProjects.length), `${activeProjects.filter((p) => p.status === 'at_risk').length} at risk`],
		['Open issues', String(openTasks.length), `${myTasksAll.filter((i) => i.status !== 'done').length} assigned to you`],
		['Completed', String(completedTasks.length), `${activeTasks.length ? Math.round((completedTasks.length / activeTasks.length) * 100) : 0}% across projects`],
		['Content this week', `${postedWeek}/${target}`, `${overdueTasks.length} overdue issue${overdueTasks.length === 1 ? '' : 's'}`],
	] as [l, v, s] (l)}
		<div class="flex min-w-0 flex-col gap-1 bg-surface px-4 py-3.5">
			<span class="font-mono text-label tracking-label text-text-3 uppercase">{l}</span>
			<span class="font-mono text-heading font-semibold text-text">{v}</span>
			<span class="truncate text-caption text-text-3">{s}</span>
		</div>
	{/each}
</div>

<!-- Ask Nomi Strip -->
<form onsubmit={askNomi} class="relative mb-8 flex items-center gap-2.5 rounded-md border border-border bg-surface px-3 py-2 focus-within:border-accent focus-within:shadow-focus">
	<span class="inline-flex size-6 shrink-0 items-center justify-center rounded-xs bg-accent text-accent-ink"><Sparkles size={14} strokeWidth={1.75} /></span>
	<label for="home-ask" class="sr-only">Ask Nomi</label>
	<input
		id="home-ask"
		bind:value={nomiAsk}
		disabled={agent.running}
		placeholder="Ask Nomi… or press ⌘K to jump anywhere"
		class="min-w-0 flex-1 bg-transparent text-ui outline-none placeholder:text-text-3"
	/>
	<kbd class="font-mono text-label text-text-3 max-sm:hidden">⌘K</kbd>
</form>

<div class="grid gap-8 lg:grid-cols-[minmax(0,1.55fr)_minmax(0,1fr)]">
	<!-- Left Main Column -->
	<div class="flex min-w-0 flex-col gap-8">
		<!-- My Tasks Widget (Gr8r-style) -->
		<section class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border px-4 py-3">
				<h2 class="text-ui font-semibold">My issues</h2>
				<div class="flex items-center gap-1 text-caption">
					{#each [
						['upcoming', `Open ${myTasksAll.filter((i) => i.status !== 'done').length}`],
						['overdue', `Overdue ${myTasksAll.filter((i) => i.status !== 'done' && i.dueDate && i.dueDate < t).length}`],
						['completed', `Done ${myTasksAll.filter((i) => i.status === 'done').length}`],
					] as [k, l] (k)}
						<button
							type="button"
							onclick={() => (myTab = k as typeof myTab)}
							class={['rounded-xs px-2 py-0.5 transition-colors', myTab === k ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
						>
							{l}
						</button>
					{/each}
					<a href="/my-work" title="Open My Work" class="ml-1 text-text-3 hover:text-text"><ArrowUpRight size={14} /></a>
				</div>
			</div>
			<div class="divide-y divide-border">
				{#each myTasksShown as issue (issue.id)}
					{@const proj = projectById(issue.projectId)}
					<div class="flex items-center gap-2.5 px-4 py-2.5 hover:bg-surface-2/40">
						<button
							type="button"
							onclick={() => api('PATCH', `/api/issues/${issue.id}`, { status: issue.status === 'done' ? 'todo' : 'done' })}
							aria-label="Toggle {issue.key}"
						>
							<StatusIcon status={issue.status} size={14} />
						</button>
						<span class="shrink-0 font-mono text-label text-text-3 whitespace-nowrap">{issue.key}</span>
						<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">{issue.title}</button>
						{#if proj}
							<span class="hidden items-center gap-1 text-label text-text-3 sm:inline-flex">
								<ProjectIcon icon={proj.icon} color={proj.color} size="xs" />
								{proj.key}
							</span>
						{/if}
						<PriorityIcon priority={issue.priority} size={13} />
						{#if issue.dueDate}
							<span class={['shrink-0 font-mono text-label whitespace-nowrap', issue.dueDate < t && issue.status !== 'done' ? 'text-danger' : 'text-text-3']}>
								{fmtDate(issue.dueDate, { day: 'numeric', month: 'short' })}
							</span>
						{/if}
					</div>
				{:else}
					<div class="px-4 py-8 text-center text-caption text-text-3">
						No issues assigned to you yet — pick PICs inside <a href="/projects/KAN" class="text-accent hover:underline">KAN · Nomi Build</a>.
					</div>
				{/each}
			</div>
		</section>

		<section class="overflow-hidden rounded-md border border-border bg-surface" aria-labelledby="agent-work-title">
			<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
				<h2 id="agent-work-title" class="inline-flex items-center gap-1.5 text-ui font-semibold"><Bot size={14} class="text-text-3" /> Active agent work</h2>
				<span class="font-mono text-label text-text-3">{agentWork.length} live</span>
			</div>
			<div class="divide-y divide-border">
				{#each agentWork as issue (issue.id)}
					<div class="flex flex-col gap-1 px-4 py-2.5 hover:bg-surface-2/40">
						<div class="flex items-center gap-2.5">
							<StatusIcon status={issue.status} size={14} />
							<span class="shrink-0 font-mono text-label whitespace-nowrap text-text-3">{issue.key}</span>
							<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-ui text-text hover:underline">{issue.title}</button>
							<AgentPill {issue} />
							{#if issue.assigneeId}<Person name={memberName(ws, issue.assigneeId)} hideName />{/if}
						</div>
						<div class="flex min-w-0 items-center gap-2 pl-6 text-label text-text-3">
							{#if issue.githubBranch}<span class="truncate font-mono">{issue.githubBranch}</span>{/if}
							{#if issue.agentNote}<span class="min-w-0 truncate">· {issue.agentNote}</span>{/if}
							{#if issue.agentUpdatedAt}<span class="ml-auto shrink-0 font-mono">{timeAgo(issue.agentUpdatedAt)}</span>{/if}
						</div>
					</div>
				{:else}
					<p class="px-4 py-6 text-center text-caption text-text-3">
						No coding agent is on a card right now. Connect one in <a href="/settings?tab=agents" class="text-accent hover:underline">Settings → Agents &amp; MCP</a>.
					</p>
				{/each}
			</div>
		</section>

		<!-- Project Progress Table -->
		<section class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<h2 class="text-ui font-semibold">Project progress</h2>
				<a href="/projects" class="text-caption text-text-3 hover:text-text">All projects →</a>
			</div>
			<div class="overflow-x-auto">
				<table class="w-full border-collapse text-left text-caption">
					<thead class="border-b border-border bg-bg/60 font-mono text-label tracking-label text-text-3 uppercase">
						<tr>
							<th class="px-4 py-2 font-normal">Project</th>
							<th class="px-4 py-2 font-normal">Status</th>
							<th class="px-4 py-2 font-normal">Progress</th>
							<th class="px-4 py-2 font-normal">Target</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-border">
						{#each activeProjects as p (p.id)}
							{@const h = projectHealth(pm.issues, p.id, t)}
							<tr class="hover:bg-surface-2/40">
								<td class="px-4 py-2.5">
									<a href="/projects/{p.key}" class="flex items-center gap-2.5 font-medium text-text hover:underline">
										<ProjectIcon icon={p.icon} color={p.color} size="xs" />
										<span class="truncate">{p.name}</span>
										<span class="font-mono text-label text-text-3">{p.key}</span>
									</a>
								</td>
								<td class="px-4 py-2.5 whitespace-nowrap">
									<span class="inline-flex items-center gap-1.5 text-text-2">
										<span class={['size-1.5 rounded-full', PROJECT_STATUS_META[p.status].dot]}></span>
										{PROJECT_STATUS_META[p.status].label}
									</span>
								</td>
								<td class="px-4 py-2.5">
									<div class="flex w-28 items-center gap-2">
										<div class="h-1.5 flex-1 overflow-hidden rounded-full bg-surface-2">
											<div class="h-full rounded-full bg-accent" style="width: {h.pct}%"></div>
										</div>
										<span class="font-mono text-label text-text-3">{h.pct}%</span>
									</div>
								</td>
								<td class="px-4 py-2.5 font-mono text-label whitespace-nowrap text-text-3">
									{p.dueDate ? fmtDate(p.dueDate, { day: 'numeric', month: 'short', year: '2-digit' }) : '—'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</section>

		<!-- Content Next 7 Days -->
		<Section title="Content — next 7 days" sub="{upcomingPosts.length} scheduled">
			{#snippet action()}
				<div class="flex items-center gap-3">
					<button type="button" onclick={() => openPost(null, { ownerId: me?.id ?? null })} class="text-caption text-text-3 hover:text-text">+ Post</button>
					<a href="/calendar" class="text-caption text-text-2 hover:text-text">Calendar →</a>
				</div>
			{/snippet}
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each upcomingPosts.slice(0, 6) as p (p.id)}
					<PostRow post={p} />
				{:else}
					<p class="px-4 py-6 text-center text-caption text-text-3">No posts scheduled this week.</p>
				{/each}
			</div>
		</Section>
	</div>

	<!-- Right Rail -->
	<div class="flex min-w-0 flex-col gap-8">
		<!-- Team Chat Shortcut & Pulse Card -->
		<section class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
				<div class="flex items-center gap-2">
					<MessageSquare size={14} strokeWidth={1.85} class="text-accent" />
					<h2 class="text-ui font-semibold">Team chat</h2>
					{#if chatUi.overview.totalMentions > 0}
						<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">
							@{chatUi.overview.totalMentions}
						</span>
					{:else if chatUi.overview.totalUnread > 0}
						<span class="rounded-full bg-surface-2 px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-text">
							{chatUi.overview.totalUnread} unread
						</span>
					{/if}
				</div>
				<div class="flex items-center gap-2">
					<button
						type="button"
						onclick={() => (chatUi.newDmModal = true)}
						title="New direct message"
						class="inline-flex size-6 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
					>
						<Plus size={13} />
					</button>
					<a href={getPreferredChatHref()} class="text-caption text-text-3 hover:text-text">Open chat →</a>
				</div>
			</div>
			<div class="divide-y divide-border">
				{#each chatUi.overview.recentPreview as msg (msg.channelId)}
					{@const author = msg.botName ?? (msg.authorId ? memberName(ws, msg.authorId) : 'Team')}
					<a href="/chat/{msg.channelId}" class="flex items-start gap-2.5 px-4 py-2.5 transition-colors hover:bg-surface-2/40">
						<span class="mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-xs bg-surface-2 text-text-2">
							{#if msg.channelKind === 'private'}
								<Lock size={12} />
							{:else if msg.channelKind === 'public'}
								<Hash size={12} />
							{:else}
								<span class="font-mono text-[10px] font-semibold">{msg.channelName.slice(0, 1).toUpperCase()}</span>
							{/if}
						</span>
						<div class="min-w-0 flex-1">
							<div class="flex items-center gap-1.5">
								<span class={['truncate text-caption', msg.unreadCount > 0 ? 'font-semibold text-text' : 'font-medium text-text-2']}>
									{msg.channelKind === 'public' || msg.channelKind === 'private' ? `#${msg.channelName}` : msg.channelName}
								</span>
								<span class="shrink-0 font-mono text-label text-text-3">{timeAgo(msg.createdAt)}</span>
							</div>
							<p class="truncate text-label text-text-3">
								<span class="text-text-2">{author}:</span> {msg.body}
							</p>
						</div>
						{#if msg.mentionCount > 0}
							<span class="mt-1 shrink-0 rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{msg.mentionCount}</span>
						{:else if msg.unreadCount > 0}
							<span class="mt-1.5 size-2 shrink-0 rounded-full bg-accent"></span>
						{/if}
					</a>
				{:else}
					<div class="px-4 py-5 text-center">
						<p class="text-caption text-text-3">No messages yet — kick off a thread with the team.</p>
						<a href={getPreferredChatHref()} class="mt-1.5 inline-block text-caption font-medium text-accent hover:underline">Go to #general →</a>
					</div>
				{/each}
			</div>
		</section>

		{#if me?.isFounder}
			{@const n = weekNeeds(ws.posts, me.id, ws0, ws.settings.targets)}
			<section class="grid grid-cols-2 gap-px overflow-hidden rounded-md border border-border bg-border">
				<a href="/week" class="flex flex-col gap-1 bg-surface p-3.5 hover:bg-surface-2/60">
					<span class="font-mono text-label text-text-3 uppercase">Your content</span>
					<div><Pill tone={n ? 'warn' : 'go'} label={n ? `${n} to schedule` : 'Complete'} /></div>
				</a>
				<a href="/week" class="flex flex-col gap-1 bg-surface p-3.5 hover:bg-surface-2/60">
					<span class="font-mono text-label text-text-3 uppercase">DMs today</span>
					<span class="font-mono text-heading font-semibold">{dmFor(ws, me.id, t)}<span class="text-text-3">/{ws.settings.targets.dm}</span></span>
				</a>
			</section>
		{/if}

		<!-- Upcoming Deadlines & Milestones -->
		<section class="overflow-hidden rounded-md border border-border bg-surface">
			<div class="flex items-center justify-between border-b border-border px-4 py-3">
				<h2 class="text-ui font-semibold">Upcoming deadlines</h2>
				<a href="/calendar" class="text-caption text-text-3 hover:text-text">Calendar →</a>
			</div>
			<div class="divide-y divide-border">
				{#each pm.milestones.filter((m) => m.status !== 'done').slice(0, 3) as ms (ms.id)}
					{@const proj = projectById(ms.projectId)}
					<a href="/projects/{proj?.key ?? 'KAN'}?tab=timeline" class="flex items-center gap-2.5 px-4 py-2.5 text-caption hover:bg-surface-2/40">
						<span class="size-2 shrink-0 rotate-45 bg-accent"></span>
						<span class="min-w-0 flex-1 truncate font-medium text-text">{ms.name}</span>
						<span class="shrink-0 font-mono text-label text-text-3">{fmtDate(ms.dueDate, { day: 'numeric', month: 'short' })}</span>
					</a>
				{/each}
				{#each upcomingDeadlines as i (i.id)}
					<button type="button" onclick={() => openIssue(i.id)} class="flex w-full items-center gap-2.5 px-4 py-2.5 text-left text-caption hover:bg-surface-2/40">
						<StatusIcon status={i.status} size={13} />
						<span class="shrink-0 font-mono text-label text-text-3 whitespace-nowrap">{i.key}</span>
						<span class="min-w-0 flex-1 truncate text-text">{i.title}</span>
						<span class="shrink-0 font-mono text-label text-text-3">{fmtDate(i.dueDate!, { day: 'numeric', month: 'short' })}</span>
					</button>
				{/each}
				{#if !upcomingDeadlines.length && !pm.milestones.length}
					<p class="px-4 py-6 text-center text-caption text-text-3">No upcoming deadlines set.</p>
				{/if}
			</div>
		</section>

		<!-- Needs Attention -->
		<Section title="Needs attention" sub={att.length ? String(att.length) : 'All clear'}>
			<div class="overflow-hidden rounded-md border border-border bg-surface">
				{#each att.slice(0, 6) as a, i (i)}
					<button
						type="button"
						class="flex w-full items-start gap-2.5 border-t border-border px-3 py-2.5 text-left first:border-t-0 hover:bg-surface-2"
						onclick={() => (a.post ? openPost(a.post) : a.href && goto(a.href))}
					>
						<span class={['mt-1.5 size-1.5 shrink-0 rounded-full', a.tone === 'stop' ? 'bg-danger' : a.tone === 'warn' ? 'bg-warning' : 'bg-text-3']}></span>
						<span class="flex min-w-0 flex-col"><span class="text-caption font-medium text-text">{a.text}</span><span class="text-label text-text-3">{a.sub}</span></span>
					</button>
				{:else}
					<p class="px-3 py-5 text-center text-caption text-text-3">Nothing missed or blocked.</p>
				{/each}
			</div>
		</Section>

		<!-- Recent Activity -->
		<Section title="Recent activity">
			<ul class="flex flex-col gap-2.5">
				{#each ws.activity.slice(0, 8) as a (a.id)}
					<li class="flex items-start gap-2 text-caption">
						<Person name={memberName(ws, a.actorId) ?? '·'} hideName />
						<span class="min-w-0 flex-1 text-text-2">{#if a.href}<a href={a.href} class="hover:text-text">{a.summary}</a>{:else}{a.summary}{/if}</span>
						<span class="shrink-0 font-mono text-label text-text-3">{timeAgo(a.at)}</span>
					</li>
				{:else}
					<li class="text-caption text-text-3">Changes the team makes show up here.</li>
				{/each}
			</ul>
		</Section>
	</div>
</div>
