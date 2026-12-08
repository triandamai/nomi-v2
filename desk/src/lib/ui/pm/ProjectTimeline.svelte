<script lang="ts">
	import { CalendarPlus, Crosshair, Diamond, Plus } from '@lucide/svelte';
	import { addDays, fmtDate } from '$lib/domain/dates';
	import { ISSUE_STATUSES } from '$lib/domain/types';
	import { PROJECT_COLOR_STYLES, STATUS_META, STATUS_TONE } from '$lib/domain/projects';
	import type { Issue, Member, Project, ProjectMilestone } from '$lib/domain/types';
	import Person from '$lib/ui/Person.svelte';
	import { api, openIssue, ui } from '$lib/ui/client.svelte';
	import StatusIcon from './StatusIcon.svelte';

	let {
		project,
		issues,
		milestones,
		members,
		today,
	}: {
		project: Project;
		issues: Issue[];
		milestones: ProjectMilestone[];
		members: Member[];
		today: string;
	} = $props();

	let zoom = $state<'weeks' | 'months'>('weeks');
	const msTone = $derived(PROJECT_COLOR_STYLES[project.color]);
	let scroller = $state<HTMLDivElement>();

	const dayPx = $derived(zoom === 'weeks' ? 32 : 12);

	function daysBetween(a: string, b: string): number {
		const da = new Date(a + 'T00:00:00Z').getTime();
		const db = new Date(b + 'T00:00:00Z').getTime();
		return Math.round((db - da) / 86_400_000);
	}

	const range = $derived.by(() => {
		const dates: string[] = [today, addDays(today, 45)];
		if (project.startDate) dates.push(project.startDate);
		if (project.dueDate) dates.push(project.dueDate);
		for (const ms of milestones) dates.push(ms.dueDate);
		for (const i of issues) {
			if (i.startDate) dates.push(i.startDate);
			if (i.dueDate) dates.push(i.dueDate);
		}
		dates.sort();
		const start = addDays(dates[0], -7);
		const end = addDays(dates[dates.length - 1], 14);
		const totalDays = Math.max(45, Math.min(240, daysBetween(start, end)));
		return { start, totalDays };
	});

	const days = $derived(
		Array.from({ length: range.totalDays }, (_, idx) => {
			const iso = addDays(range.start, idx);
			const dt = new Date(iso + 'T00:00:00Z');
			const dow = dt.getUTCDay();
			return {
				iso,
				dayNum: dt.getUTCDate(),
				monthLabel: dt.toLocaleDateString('en-US', { month: 'short', year: 'numeric', timeZone: 'UTC' }),
				isFirstOfMonth: dt.getUTCDate() === 1 || idx === 0,
				isWeekend: dow === 0 || dow === 6,
				isToday: iso === today,
			};
		}),
	);

	const totalWidth = $derived(range.totalDays * dayPx);
	const todayOffset = $derived(daysBetween(range.start, today) * dayPx);

	function barGeometry(issue: Issue) {
		if (!issue.startDate && !issue.dueDate) return null;
		const s = issue.startDate ?? addDays(issue.dueDate!, -5);
		const e = issue.dueDate ?? addDays(issue.startDate!, 5);
		const left = Math.max(0, daysBetween(range.start, s) * dayPx);
		const spanDays = Math.max(1, daysBetween(s, e) + 1);
		const width = Math.max(dayPx * 1.5, spanDays * dayPx);
		return { left, width };
	}

	const ROW_H = 38;
	const HEADER_H = 52;
	const MS_H = 38;

	const rowIndexById = $derived.by(() => {
		const m = new Map<number, number>();
		issues.forEach((i, idx) => m.set(i.id, idx));
		return m;
	});

	const depPaths = $derived.by(() => {
		const out: { id: string; d: string; conflict: boolean }[] = [];
		for (const issue of issues) {
			const targetBar = barGeometry(issue);
			const targetIdx = rowIndexById.get(issue.id);
			if (!targetBar || targetIdx === undefined) continue;
			for (const depId of issue.blockedByIds) {
				const src = issues.find((x) => x.id === depId);
				if (!src) continue;
				const srcBar = barGeometry(src);
				const srcIdx = rowIndexById.get(src.id);
				if (!srcBar || srcIdx === undefined) continue;
				const x1 = srcBar.left + srcBar.width;
				const y1 = MS_H + srcIdx * ROW_H + ROW_H / 2;
				const x2 = targetBar.left;
				const y2 = MS_H + targetIdx * ROW_H + ROW_H / 2;
				const dx = Math.max(24, Math.abs(x2 - x1) * 0.45);
				const d = `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2} ${y2}`;
				out.push({ id: `${depId}-${issue.id}`, d, conflict: x2 < x1 });
			}
		}
		return out;
	});

	function scrollToToday() {
		if (!scroller) return;
		scroller.scrollTo({ left: Math.max(0, todayOffset - 220), behavior: 'smooth' });
	}

	async function quickSchedule(issue: Issue) {
		await api(
			'PATCH',
			`/api/issues/${issue.id}`,
			{ startDate: today, dueDate: addDays(today, 7) },
			`Scheduled ${issue.key}`,
		);
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	<!-- Timeline Toolbar -->
	<div class="flex flex-wrap items-center gap-2 border-b border-border bg-bg px-5 py-2 md:px-6">
		<div class="inline-flex rounded-sm border border-border bg-surface p-0.5 text-caption">
			<button
				type="button"
				onclick={() => (zoom = 'weeks')}
				class={['rounded-xs px-2.5 py-1', zoom === 'weeks' ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
			>
				Weeks
			</button>
			<button
				type="button"
				onclick={() => (zoom = 'months')}
				class={['rounded-xs px-2.5 py-1', zoom === 'months' ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
			>
				Months
			</button>
		</div>
		<button
			type="button"
			onclick={scrollToToday}
			class="inline-flex h-7 items-center gap-1.5 rounded-sm border border-border bg-surface px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text"
		>
			<Crosshair size={13} /> Today
		</button>
		<ul class="hidden items-center gap-3 lg:flex" aria-label="Status colours">
			{#each ISSUE_STATUSES as st (st)}
				<li class="inline-flex items-center gap-1.5 text-label text-text-2"><span class={['size-2 rounded-full', STATUS_TONE[st].stripe]}></span>{STATUS_META[st].label}</li>
			{/each}
		</ul>
		<span class="flex-1"></span>
		<button
			type="button"
			onclick={() => (ui.milestone = { projectId: project.id, milestone: null })}
			class="inline-flex h-7 items-center gap-1.5 rounded-sm border border-border bg-surface px-2.5 text-caption text-text-2 hover:border-border-strong hover:text-text"
		>
			<Diamond size={13} class={msTone.text} /> Add milestone
		</button>
		<span class="font-mono text-label text-text-3">{issues.filter((i) => i.startDate || i.dueDate).length}/{issues.length} scheduled · {milestones.length} milestones</span>
	</div>

	<!-- Split Sticky Tree + Scrollable Gantt Canvas -->
	<div class="flex min-h-0 flex-1 overflow-hidden">
		<!-- Left Sticky Issue List -->
		<div class="w-64 shrink-0 overflow-y-auto border-r border-border bg-surface/50 md:w-76">
			<div class="sticky top-0 z-10 flex items-center border-b border-border bg-bg px-3 font-mono text-label tracking-label text-text-3 uppercase" style="height: {HEADER_H}px">
				Task
			</div>
			<!-- Milestones Label Row -->
			<div class="flex items-center gap-2 border-b border-border bg-surface/60 px-3 text-caption font-medium text-text-2" style="height: {MS_H}px">
				<Diamond size={12} class={msTone.text} />
				<span>Milestones</span>
				<span class="font-mono text-label text-text-3">{milestones.length}</span>
				<button
					type="button"
					onclick={() => (ui.milestone = { projectId: project.id, milestone: null })}
					class="ml-auto inline-flex size-6 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
					aria-label="Add milestone"
					title="Add milestone"
				>
					<Plus size={14} />
				</button>
			</div>
			{#each issues as issue (issue.id)}
				{@const assignee = members.find((m) => m.id === issue.assigneeId)}
				<div class="group flex items-center gap-2 border-b border-border/60 px-3 hover:bg-surface-2/40" style="height: {ROW_H}px">
					<StatusIcon status={issue.status} size={13} />
					<button type="button" onclick={() => openIssue(issue.id)} class="min-w-0 flex-1 truncate text-left text-caption text-text hover:underline">
						<span class="mr-1.5 font-mono text-label text-text-3">{issue.key}</span>{issue.title}
					</button>
					{#if !issue.startDate && !issue.dueDate}
						<button
							type="button"
							onclick={() => quickSchedule(issue)}
							title="Schedule 7 days starting today"
							class="inline-flex shrink-0 items-center gap-1 rounded-xs border border-border px-1.5 py-0.5 text-[10px] text-text-3 opacity-0 hover:border-accent hover:text-text group-hover:opacity-100"
						>
							<CalendarPlus size={10} /> Set
						</button>
					{:else if assignee}
						<Person name={assignee.name} hideName size="sm" />
					{/if}
				</div>
			{/each}
		</div>

		<!-- Right Scrollable Gantt Grid -->
		<div bind:this={scroller} class="min-w-0 flex-1 overflow-auto bg-bg">
			<div class="relative" style="width: {totalWidth}px; min-height: {HEADER_H + MS_H + issues.length * ROW_H}px">
				<!-- Sticky Date Header -->
				<div class="sticky top-0 z-10 border-b border-border bg-bg" style="height: {HEADER_H}px">
					{#each days as day, idx (day.iso)}
						{@const showMonth = day.dayNum === 1 || (idx === 0 && day.dayNum <= 26)}
						{#if showMonth}
							<div class="absolute top-1.5 px-1.5 font-mono text-label font-medium text-text-2 whitespace-nowrap" style="left: {idx * dayPx}px">
								{day.monthLabel}
							</div>
						{/if}
						{#if zoom === 'weeks' || day.dayNum === 1 || day.dayNum === 15}
							<div
								class={['absolute bottom-1.5 text-center font-mono text-[10px]', day.isToday ? 'font-semibold text-accent' : 'text-text-3']}
								style="left: {idx * dayPx}px; width: {dayPx}px"
							>
								{day.dayNum}
							</div>
						{/if}
					{/each}
				</div>

				<!-- Grid Background + Weekend Shading + Today Crosshair -->
				<div class="pointer-events-none absolute inset-x-0 bottom-0" style="top: {HEADER_H}px">
					{#each days as day, idx (day.iso)}
						{#if day.isWeekend}
							<div class="absolute inset-y-0 bg-surface/35" style="left: {idx * dayPx}px; width: {dayPx}px"></div>
						{/if}
						{#if zoom === 'weeks' || day.isFirstOfMonth}
							<div class="absolute inset-y-0 border-l border-border/40" style="left: {idx * dayPx}px"></div>
						{/if}
					{/each}
					{#if todayOffset >= 0 && todayOffset <= totalWidth}
						<div class="absolute inset-y-0 z-10 w-px bg-accent" style="left: {todayOffset + dayPx / 2}px"></div>
					{/if}
				</div>

				<!-- Milestones Diamond Lane -->
				<div class="relative border-b border-border bg-surface/20" style="height: {MS_H}px">
					<button
						type="button"
						class="absolute inset-0 cursor-copy"
						aria-label="Add a milestone on a date"
						title="Click a day to add a milestone"
						onclick={(e) => {
							const x = e.clientX - (e.currentTarget as HTMLElement).getBoundingClientRect().left;
							ui.milestone = { projectId: project.id, milestone: null, dueDate: addDays(range.start, Math.floor(x / dayPx)) };
						}}
					></button>
					{#each milestones as ms (ms.id)}
						{@const left = daysBetween(range.start, ms.dueDate) * dayPx}
						{#if left >= 0 && left <= totalWidth}
							<button
								type="button"
								onclick={() => (ui.milestone = { projectId: project.id, milestone: ms })}
								title="Edit milestone {ms.name}"
								class="group/ms absolute top-1/2 z-10 flex -translate-y-1/2 items-center gap-1.5 whitespace-nowrap"
								style="left: {left + dayPx / 2 - 5}px"
							>
								<span class={['size-2.5 rotate-45 border', ms.status === 'done' ? 'border-accent bg-accent' : [msTone.dot, 'border-transparent']]}></span>
								<span class={['rounded-xs px-1.5 py-0.5 text-caption font-medium group-hover/ms:underline', ms.status === 'done' ? 'bg-accent-bg text-text-2 line-through' : [msTone.bg, msTone.text]]}>{ms.name}</span>
								<span class="font-mono text-[10px] text-text-3">{fmtDate(ms.dueDate, { day: 'numeric', month: 'short' })}</span>
							</button>
						{/if}
					{/each}
				</div>

				<!-- Dependency SVG Overlay -->
				<svg
					class="pointer-events-none absolute left-0 z-10 overflow-visible"
					style="top: {HEADER_H}px"
					width={totalWidth}
					height={MS_H + issues.length * ROW_H}
				>
					{#each depPaths as p (p.id)}
						<path
							d={p.d}
							fill="none"
							stroke={p.conflict ? 'var(--nm-danger, #ef4444)' : 'var(--nm-text-3, #7a7a78)'}
							stroke-width="1.25"
							stroke-dasharray={p.conflict ? '4 3' : undefined}
						/>
					{/each}
				</svg>

				<!-- Issue Bars -->
				{#each issues as issue (issue.id)}
					{@const bar = barGeometry(issue)}
					{@const assignee = members.find((m) => m.id === issue.assigneeId)}
					<div class="relative border-b border-border/40" style="height: {ROW_H}px">
						{#if bar}
							<button
								type="button"
								onclick={() => openIssue(issue.id)}
								title="{issue.key} · {issue.title} ({STATUS_META[issue.status].label})"
								class={[
									'absolute top-1.5 z-10 flex h-6.5 items-center gap-1.5 overflow-hidden rounded-sm border pr-2 pl-0 text-left text-caption transition-[filter] hover:brightness-110',
									STATUS_TONE[issue.status].chip,
								]}
								style="left: {bar.left}px; width: {bar.width}px"
							>
								<span class={['h-full w-1 shrink-0', STATUS_TONE[issue.status].stripe]} aria-hidden="true"></span>
								{#if assignee}<span class="shrink-0 font-mono text-[10px] opacity-70">{assignee.name.slice(0, 2).toUpperCase()}</span>{/if}
								<span class="truncate font-medium">{issue.title}</span>
							</button>
						{/if}
					</div>
				{/each}
			</div>
		</div>
	</div>
</div>
