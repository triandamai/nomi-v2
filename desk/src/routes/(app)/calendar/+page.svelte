<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { ChevronLeft, ChevronRight, Diamond, Plus } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { addDays, dayName, fmtDate, iso, parse, parseSlotTime, weekStart } from '$lib/domain/dates';
	import { postState } from '$lib/domain/schedule';
	import { PLATFORM_SHORT, type Issue, type Post, type ProjectMilestone } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { PROJECT_COLOR_STYLES, STATUS_META, STATUS_TONE } from '$lib/domain/projects';
	import { api, openIssue, openNewIssue, openPost, ui } from '$lib/ui/client.svelte';
	import StatusIcon from '$lib/ui/pm/StatusIcon.svelte';
	import { isTbd, memberName } from '$lib/ui/ws';

	let { data } = $props();
	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const t = $derived(ws.today);

	let month = $state(page.url.searchParams.get('m') ?? '');
	let layer = $state<'all' | 'issues' | 'posts'>('all');
	let dragIssueId = $state<number | null>(null);
	const m0 = $derived(/^\d{4}-\d{2}$/.test(month) ? `${month}-01` : `${t.slice(0, 7)}-01`);
	const who = $derived(page.url.searchParams.get('who') ?? 'all');

	function shift(n: number) {
		const d = parse(m0);
		d.setMonth(d.getMonth() + n);
		month = iso(d).slice(0, 7);
	}
	function setWho(v: string) {
		const u = new URL(page.url);
		if (v === 'all') u.searchParams.delete('who');
		else u.searchParams.set('who', v);
		goto(u, { replaceState: true, noScroll: true, keepFocus: true });
	}

	const shownPosts = $derived(
		layer === 'issues' ? [] : ws.posts.filter((p) => who === 'all' || (who === 'nomi' ? p.account === 'nomi' : String(p.ownerId) === who)),
	);
	const shownIssues = $derived(
		layer === 'posts'
			? []
			: pm.issues.filter((i) => !i.archived && i.dueDate && (who === 'all' || who === 'nomi' || String(i.assigneeId) === who)),
	);
	const shownMilestones = $derived(layer === 'posts' ? [] : pm.milestones);

	const postsByDate = $derived.by(() => {
		const map = new Map<string, Post[]>();
		for (const p of shownPosts) if (p.date) map.set(p.date, [...(map.get(p.date) ?? []), p]);
		return map;
	});
	const issuesByDate = $derived.by(() => {
		const map = new Map<string, Issue[]>();
		for (const i of shownIssues) if (i.dueDate) map.set(i.dueDate, [...(map.get(i.dueDate) ?? []), i]);
		return map;
	});
	const milestonesByDate = $derived.by(() => {
		const map = new Map<string, ProjectMilestone[]>();
		for (const ms of shownMilestones) map.set(ms.dueDate, [...(map.get(ms.dueDate) ?? []), ms]);
		return map;
	});

	const last = $derived(iso(new Date(parse(m0).getFullYear(), parse(m0).getMonth() + 1, 0)));
	const days = $derived.by(() => {
		const out: string[] = [];
		for (let d = weekStart(m0); d <= addDays(weekStart(last), 6); d = addDays(d, 1)) out.push(d);
		return out;
	});
	const slotOn = (d: string) => ws.settings.slots.find((s) => s.day === dayName(d));
	const openSlot = (d: string) => layer !== 'issues' && (who === 'all' || who === 'nomi') && d >= t && slotOn(d) && !(postsByDate.get(d) ?? []).some((p) => p.account === 'nomi');
	const chipCls: Record<string, string> = {
		posted: 'bg-accent-bg border-transparent',
		missed: 'border-danger',
		draft: 'border-dashed text-text-2',
		scheduled: 'border-border',
	};
	const filters = $derived([['all', 'Everyone'], ['nomi', '@nomibuild'], ...ws.members.filter((m) => m.active).map((m) => [String(m.id), m.name])]);

	const projectKeyById = (id: number) => pm.projects.find((p) => p.id === id)?.key ?? 'KAN';
	const msTone = (projectId: number) => PROJECT_COLOR_STYLES[pm.projects.find((p) => p.id === projectId)?.color ?? 'mint'];
	const PLATFORM_DOT: Record<string, string> = { Instagram: 'bg-crew-raga', TikTok: 'bg-crew-rena', X: 'bg-text-2', LinkedIn: 'bg-crew-tara' };
	const LEGEND_STATUSES = ['todo', 'in_progress', 'review', 'blocked', 'done'] as const;

	async function dropIssueOnDay(date: string) {
		const id = dragIssueId;
		dragIssueId = null;
		if (!id) return;
		await api('PATCH', `/api/issues/${id}`, { dueDate: date }, `Rescheduled to ${fmtDate(date)}`);
	}
</script>

<div class="flex h-full min-h-0 flex-col overflow-y-auto px-5 py-5 md:px-6">
	<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
		<div>
			<h1 class="text-heading font-semibold">Calendar</h1>
			<p class="text-caption text-text-3">Project milestones, issue deadlines (drag to reschedule), and team social posts in one unified view.</p>
		</div>
		<div class="flex items-center gap-2">
			<Button variant="secondary" label="Schedule post" iconStart={Plus} onclick={() => openPost(null, { ownerId: data.user.memberId })} />
			<Button label="New issue" iconStart={Plus} onclick={() => openNewIssue({ projectId: pm.projects[0]?.id })} />
		</div>
	</div>

	<div class="mb-4 flex flex-wrap items-center gap-3">
		<div class="flex items-center gap-1">
			<IconButton icon={ChevronLeft} label="Previous month" variant="ghost" onclick={() => shift(-1)} />
			<h2 class="min-w-36 text-center text-ui font-semibold">{parse(m0).toLocaleDateString('en-GB', { month: 'long', year: 'numeric' })}</h2>
			<IconButton icon={ChevronRight} label="Next month" variant="ghost" onclick={() => shift(1)} />
		</div>
		<Button variant="secondary" label="Today" onclick={() => (month = '')} />

		<div class="inline-flex rounded-sm border border-border bg-surface p-0.5 text-caption">
			{#each [
				['all', 'All'],
				['issues', 'Issues & Milestones'],
				['posts', 'Social Posts'],
			] as [k, l] (k)}
				<button
					type="button"
					onclick={() => (layer = k as typeof layer)}
					class={['rounded-xs px-2.5 py-1', layer === k ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
				>
					{l}
				</button>
			{/each}
		</div>

		<span class="flex-1"></span>
		<div class="flex flex-wrap gap-1" role="group" aria-label="Filter by person">
			{#each filters as [k, l] (k)}
				<button
					type="button"
					aria-pressed={who === k}
					onclick={() => setWho(k)}
					class={['h-7 rounded-sm border px-2.5 text-caption', who === k ? 'border-border-strong bg-surface-2 font-medium text-text' : 'border-border text-text-3 hover:text-text']}
				>
					{l}
				</button>
			{/each}
		</div>
	</div>

	<ul class="mb-3 hidden flex-wrap items-center gap-x-4 gap-y-1 text-label text-text-2 md:flex" aria-label="Colour key">
		{#if layer !== 'posts'}
			<li class="inline-flex items-center gap-1.5"><Diamond size={11} class="text-accent" /> Milestone (project colour)</li>
			{#each LEGEND_STATUSES as st (st)}
				<li class="inline-flex items-center gap-1.5"><span class={['size-2 rounded-full', STATUS_TONE[st].stripe]}></span>{STATUS_META[st].label}</li>
			{/each}
		{/if}
		{#if layer !== 'issues'}
			{#each Object.entries(PLATFORM_DOT) as [pl, dot] (pl)}
				<li class="inline-flex items-center gap-1.5"><span class={['size-2 rounded-full', dot]}></span>{pl}</li>
			{/each}
		{/if}
	</ul>

	<!-- Month grid -->
	<div class="hidden overflow-hidden rounded-md border border-border bg-border md:grid md:grid-cols-7 md:gap-px">
		{#each ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'] as d (d)}
			<div class="bg-surface px-2.5 py-1.5 font-mono text-label tracking-label text-text-3 uppercase">{d}</div>
		{/each}
		{#each days as d (d)}
			{@const pList = postsByDate.get(d) ?? []}
			{@const iList = issuesByDate.get(d) ?? []}
			{@const mList = milestonesByDate.get(d) ?? []}
			{@const out = d.slice(0, 7) !== m0.slice(0, 7)}
			<div
				role="region"
				aria-label={fmtDate(d, { weekday: 'long', day: 'numeric', month: 'long' })}
				ondragover={(e) => e.preventDefault()}
				ondrop={(e) => {
					e.preventDefault();
					dropIssueOnDay(d);
				}}
				class={['group flex min-h-32 min-w-0 flex-col gap-1 p-1.5', out ? 'bg-bg' : d === t ? 'bg-accent-bg/40' : 'bg-surface']}
			>
				<div class="flex items-center justify-between">
					<span class={['inline-flex size-5.5 items-center justify-center rounded-full font-mono text-caption', d === t ? 'bg-accent text-accent-ink font-semibold' : out ? 'text-text-3' : 'text-text-2']}>
						{parse(d).getDate()}
					</span>
					<button
						type="button"
						onclick={() => (layer === 'issues' ? openNewIssue({ projectId: pm.projects[0]?.id, dueDate: d }) : openPost(null, { date: d, ownerId: data.user.memberId }))}
						title={layer === 'issues' ? `Add issue due ${d}` : `Add post on ${d}`}
						class="text-text-3 opacity-0 hover:text-text group-hover:opacity-100"
					>
						<Plus size={12} strokeWidth={1.75} />
					</button>
				</div>

				{#each mList as ms (ms.id)}
					<button
						type="button"
						onclick={() => (ui.milestone = { projectId: ms.projectId, milestone: ms })}
						title="{projectKeyById(ms.projectId)} milestone · {ms.name}"
						class={['flex w-full min-w-0 items-center gap-1 rounded-xs px-1.5 py-0.5 text-left text-[11px] font-medium transition-[filter] hover:brightness-110', ms.status === 'done' ? 'bg-surface-2 text-text-3 line-through' : [msTone(ms.projectId).bg, msTone(ms.projectId).text]]}
					>
						<Diamond size={10} class="shrink-0" />
						<span class="shrink-0 font-mono text-[10px] opacity-75">{projectKeyById(ms.projectId)}</span>
						<span class="truncate">{ms.name}</span>
					</button>
				{/each}

				{#each iList as iss (iss.id)}
					<button
						type="button"
						draggable="true"
						ondragstart={() => (dragIssueId = iss.id)}
						onclick={() => openIssue(iss.id)}
						title="{iss.key} · {iss.title} ({STATUS_META[iss.status].label})"
						class={['flex w-full min-w-0 items-center gap-1 overflow-hidden rounded-xs border py-0.5 pr-1.5 text-left text-[11px] transition-[filter] hover:brightness-110', STATUS_TONE[iss.status].chip]}
					>
						<span class={['-my-0.5 w-0.5 self-stretch shrink-0', STATUS_TONE[iss.status].stripe]} aria-hidden="true"></span>
						<StatusIcon status={iss.status} size={11} />
						<span class="shrink-0 font-mono text-[10px] opacity-70">{iss.key}</span>
						<span class="min-w-0 flex-1 truncate">{iss.title}</span>
					</button>
				{/each}

				{#each pList as p (p.id)}
					{@const st = postState(p, t)}
					<button
						type="button"
						onclick={() => openPost(p)}
						title="{memberName(ws, p.ownerId) ?? 'Unassigned'} · {p.platform} {p.format}"
						class={['flex w-full min-w-0 items-center gap-1 rounded-xs border bg-surface px-1 py-0.5 text-left text-[11px] hover:border-border-strong', chipCls[st]]}
					>
						<Person name={memberName(ws, p.ownerId)} nomi={p.account === 'nomi'} hideName />
						<span class={['size-1.5 shrink-0 rounded-full', PLATFORM_DOT[p.platform] ?? 'bg-text-3']} aria-hidden="true"></span>
						<span class="font-mono text-[10px] text-text-3">{PLATFORM_SHORT[p.platform]}</span>
						<span class={['min-w-0 flex-1 truncate', isTbd(p) && 'text-text-3 italic']}>{isTbd(p) ? `${memberName(ws, p.ownerId) ?? 'Slot'} · topic?` : p.title}</span>
					</button>
				{/each}

				{#if openSlot(d)}
					{@const s = slotOn(d)!}
					<button
						type="button"
						onclick={() => openPost(null, { account: 'nomi', date: d, time: parseSlotTime(s.time), platform: 'TikTok', format: 'Video' })}
						class="w-full rounded-xs border border-dashed border-border-strong px-1 py-0.5 text-left text-[11px] text-text-3 hover:text-text"
					>
						+ @nomibuild {s.time}
					</button>
				{/if}
			</div>
		{/each}
	</div>

	<!-- Mobile Agenda -->
	<div class="flex flex-col gap-4 md:hidden">
		{#each days.filter((d) => d.slice(0, 7) === m0.slice(0, 7) && ((postsByDate.get(d)?.length ?? 0) > 0 || (issuesByDate.get(d)?.length ?? 0) > 0 || (milestonesByDate.get(d)?.length ?? 0) > 0 || d === t)) as d (d)}
			<div class="flex flex-col gap-1.5">
				<div class={['text-caption font-medium', d === t ? 'text-accent' : 'text-text-2']}>{fmtDate(d, { weekday: 'short', day: 'numeric', month: 'short' })}{d === t ? ' · Today' : ''}</div>
				<div class="overflow-hidden rounded-md border border-border bg-surface">
					{#each milestonesByDate.get(d) ?? [] as ms (ms.id)}
						<button
							type="button"
							onclick={() => (ui.milestone = { projectId: ms.projectId, milestone: ms })}
							class={['flex w-full items-center gap-2 border-t border-border px-3 py-2 text-left text-caption font-medium first:border-t-0', ms.status === 'done' ? 'text-text-3 line-through' : [msTone(ms.projectId).bg, msTone(ms.projectId).text]]}
						>
							<Diamond size={12} /> <span class="font-mono text-label opacity-75">{projectKeyById(ms.projectId)}</span> {ms.name}
						</button>
					{/each}
					{#each issuesByDate.get(d) ?? [] as iss (iss.id)}
						<button type="button" onclick={() => openIssue(iss.id)} class="flex w-full items-center gap-2 border-t border-border px-3 py-2.5 text-left text-ui first:border-t-0">
							<StatusIcon status={iss.status} size={13} />
							<span class="font-mono text-label text-text-3">{iss.key}</span>
							<span class="min-w-0 flex-1 truncate">{iss.title}</span>
						</button>
					{/each}
					{#each postsByDate.get(d) ?? [] as p (p.id)}
						<button type="button" onclick={() => openPost(p)} class="flex w-full items-center gap-2 border-t border-border px-3 py-2.5 text-left text-ui first:border-t-0">
							<Person name={memberName(ws, p.ownerId)} nomi={p.account === 'nomi'} hideName />
							<span class="min-w-0 flex-1 truncate">{p.title}</span>
							<span class="font-mono text-label text-text-3">{PLATFORM_SHORT[p.platform]}</span>
						</button>
					{/each}
				</div>
			</div>
		{/each}
	</div>
</div>
