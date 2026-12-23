<script lang="ts">
	import { Plus, Trash2 } from '@lucide/svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import { goto, invalidate } from '$app/navigation';
	import { navigating } from '$app/state';
	import type { Routine, ScheduleEntry } from '$lib/adapters/api';
	import { agentTypeOf, crewOf } from '$lib/adapters/shell';
	import { clock } from '$lib/clock';
	import { dayKey } from '$lib/chat/dates';
	import type { CrewId } from '$lib/ds/agents/crew';
	import { inboxAction } from '$lib/inbox/actions';
	import { approvalFrom, inboxEntries, type ApprovalEntry } from '$lib/inbox/feed';
	import { blankDraft, draftOf, inProgress, routineState, runSaid, scheduleLabel, type RoutineDraft } from '$lib/inbox/routines';
	import { crewStatus, crewWork, dayName, entryState, monthWeeks, rangeOf, stepDate, timeOf, weekOf, type ScheduleView } from '$lib/inbox/schedule';
	import { pageAction } from '$lib/pageAction';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { phoneView } from '$lib/phone.svelte';
	import { toasts } from '$lib/toasts';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import PageFrame from '../PageFrame.svelte';
	import CrewCards from './CrewCards.svelte';
	import CrewOpened from './CrewOpened.svelte';
	import EmptyCalendar from './EmptyCalendar.svelte';
	import RoutineForm from './RoutineForm.svelte';
	import RoutineOpened from './RoutineOpened.svelte';
	import SidePanel from './SidePanel.svelte';
	import WeekStrip from './WeekStrip.svelte';
	import WorkBoard from './WorkBoard.svelte';
	import WorkDay from './WorkDay.svelte';
	import WorkMonth from './WorkMonth.svelte';
	import WorkToolbar from './WorkToolbar.svelte';
	import type { Member, Work } from './work';

	let { data } = $props();

	const LOOK_AGAIN_MS = 3_000;
	const HERE = '/schedule';
	const BOARD_NEEDS = '(max-width: 1179.98px)';
	const BEHIND_THE_SCENES: CrewId[] = ['personality', 'supervisor'];
	const language = getLocale();
	const formId = $props.id();
	const time = clock();
	const isPhone = () => data.phone;
	const phone = phoneView(isPhone());
	const narrow = new MediaQuery(BOARD_NEEDS, isPhone());

	let draft = $state<RoutineDraft>();
	let tab = $state<'results' | 'setup'>('results');
	let asking = $state<{ what: 'test' | 'delete'; routine: Routine }>();
	let busy = $state('');
	let saving = $state(false);
	let answering = $state(false);
	let retrying = $state(false);
	let closing = $state<string>();
	let day = $derived(data.date);

	const zone = $derived(data.list?.timezone);
	const today = $derived(dayKey(time.now, zone));
	const routines = $derived(data.list?.routines ?? []);
	const entries = $derived(data.schedule?.entries ?? []);
	const shown = $derived(data.opened?.routine.id ?? data.crewOpened ?? undefined);
	const opened = $derived(shown === closing ? null : data.opened);
	const working = $derived(inProgress(routines));
	const crew = $derived(
		data.crew.rows.flatMap((member) => {
			const value = member.agent && agentTypeOf(member.agent);
			return member.agent && value ? [{ value, label: member.name, mascot: member.agent }] : [];
		}),
	);
	const hands = $derived(crew.filter((member) => !BEHIND_THE_SCENES.includes(member.mascot) || opened?.routine.agent === member.value));

	const mascotOf = (agent: string): CrewId => crewOf(agent) ?? 'nomi';
	const nameOf = (agent: string) => crew.find((member) => member.value === agent)?.label ?? 'Nomi';

	function workOf(entry: ScheduleEntry): Work {
		const state = entryState(entry);
		const at = timeOf(entry.at, zone);
		const saidPlainly = entry.run ? runSaid({ ...entry.run, summary: null }) : m.work_state_planned();
		return {
			id: entry.routine_id,
			key: entry.run?.id ?? `${entry.routine_id} ${entry.at}`,
			name: entry.name,
			time: at,
			state,
			status: state === 'waiting' || state === 'failed' ? saidPlainly : undefined,
			agent: mascotOf(entry.agent),
			label: m.work_open({ name: entry.name, time: at, state: saidPlainly }),
			entry,
		};
	}

	const members = $derived<Member[]>(
		crewWork(crew.map((member) => member.value), routines, entries, zone).map((row) => ({
			agent: row.agent,
			name: nameOf(row.agent),
			mascot: mascotOf(row.agent),
			status: crewStatus(row.routines, time.now, zone, language),
			days: new Map([...row.days].map(([on, work]) => [on, work.map(workOf)])),
		})),
	);
	const crewOpened = $derived(opened || !data.crewOpened || shown === closing ? undefined : crew.find((member) => member.value === data.crewOpened));
	const approvals = $derived(inboxEntries([], data.requests).filter((entry): entry is ApprovalEntry => entry.kind === 'approval'));
	const approval = $derived(opened && routineState(opened.routine) === 'waiting' ? approvals.find((entry) => entry.sessionId === opened.routine.session_id) : undefined);
	const isEditable = $derived(!!opened && opened.routine.status !== 'completed');
	const starters = $derived(
		[
			{ agent: 'dana' as const, label: m.routine_start_dana(), prompt: m.routine_start_dana_what() },
			{ agent: 'tara' as const, label: m.routine_start_tara(), prompt: m.routine_start_tara_what() },
			{ agent: 'sora' as const, label: m.routine_start_sora(), prompt: m.routine_start_sora_what() },
		].filter((starter) => crew.some((member) => member.mascot === starter.agent)),
	);
	const START: Partial<Record<CrewId, () => Partial<RoutineDraft>>> = {
		dana: () => ({ name: m.routine_start_dana_name(), repeat: 'weekly', weekday: '1' }),
		tara: () => ({ name: m.routine_start_tara_name(), repeat: 'weekdays', time: '09:00' }),
		sora: () => ({ name: m.routine_start_sora_name(), repeat: 'weekly', weekday: '5', time: '10:00' }),
	};

	function address(change: { view?: ScheduleView; date?: string; open?: string; crew?: string } = {}): string {
		const { view, date, open, crew: member } = { view: data.view, date: day, ...change };
		const query = new URLSearchParams();
		if (view !== 'week') query.set('view', view);
		if (date !== today) query.set('date', date);
		if (open) query.set('open', open);
		if (member) query.set('crew', member);
		return query.size ? `${HERE}?${query}` : HERE;
	}

	const stepView = $derived<ScheduleView>(narrow.current && data.view === 'day' ? 'week' : data.view);
	const hrefTo = (direction: -1 | 0 | 1) => address({ date: direction === 0 ? today : stepDate(stepView, day, direction) });
	const move = (href: string) => goto(href, { noScroll: true, keepFocus: true });
	const lookAgain = () => invalidate('app:routines');

	function pickDay(on: string) {
		if (!narrow.current) return void move(address({ view: 'day', date: on }));
		const shown = rangeOf(stepView, data.date);
		if (on < shown.from || on > shown.to) return void move(address({ date: on }));
		day = on;
	}

	async function openRoutine(id: string, start: 'results' | 'setup') {
		draft = undefined;
		closing = undefined;
		tab = start;
		await move(address({ open: id }));
	}

	async function openCrew(agent: string) {
		draft = undefined;
		closing = undefined;
		await move(address({ crew: agent }));
	}

	function begin(start: Partial<RoutineDraft> = {}) {
		draft = { ...blankDraft(time.now, zone), ...start };
	}

	async function closePanel() {
		if (draft) {
			draft = undefined;
			return;
		}
		closing = shown;
		await move(address());
		if (!shown) closing = undefined;
	}

	$effect(() => {
		if (!working) return;
		const timer = setInterval(() => !navigating.to && void lookAgain(), LOOK_AGAIN_MS);
		return () => clearInterval(timer);
	});

	async function retry() {
		retrying = true;
		await lookAgain();
		retrying = false;
	}

	async function ask(routine: Routine, name: 'pause' | 'resume' | 'test' | 'delete', said: string) {
		busy = routine.id;
		const result = await pageAction(HERE, name, { id: routine.id });
		if (result.ok) toasts.show({ kind: 'success', title: said });
		else if (result.message) toasts.show({ kind: 'error', title: result.message });
		if (result.ok && name === 'delete') await move(address());
		if (result.ok && name === 'test') tab = 'results';
		await lookAgain();
		busy = '';
	}

	const turn = (routine: Routine, on: boolean) => ask(routine, on ? 'resume' : 'pause', on ? m.routine_resumed({ name: routine.name }) : m.routine_paused({ name: routine.name }));

	async function confirmed() {
		if (!asking) return;
		const { what, routine } = asking;
		asking = undefined;
		await ask(routine, what, what === 'test' ? m.routine_test_started({ name: routine.name }) : m.routine_deleted({ name: routine.name }));
	}

	async function answer(entry: ApprovalEntry, decision: 'approve' | 'deny') {
		answering = true;
		const result = await inboxAction('approval', { id: entry.id, session: entry.sessionId, do: decision });
		const from = { name: approvalFrom(entry) };
		if (result.ok) toasts.show({ kind: decision === 'approve' ? 'success' : 'info', title: decision === 'approve' ? m.inbox_approved(from) : m.inbox_approval_declined(from) });
		else if (result.message) toasts.show({ kind: 'error', title: result.message });
		await invalidate('app:shell');
		answering = false;
	}

	async function saved(name: string, isNew: boolean) {
		draft = undefined;
		toasts.show({ kind: 'success', title: isNew ? m.routine_created({ name }) : m.routine_saved({ name }) });
		await lookAgain();
	}
</script>

<svelte:head><title>{m.nav_schedule()} · {m.app_name()}</title></svelte:head>

{#snippet headActs()}
	{#if routines.length}
		<button type="button" class="new-btn" onclick={() => begin()}>
			<Icon icon={Plus} size={14} />
			<span>{m.routine_new()}</span>
		</button>
	{/if}
{/snippet}

{#snippet panels()}
	{#if phone.current && asking}
		<span hidden></span>
	{:else if draft}
		<SidePanel title={m.routine_new_title()} phone={phone.current} onclose={() => void closePanel()}>
			{#key draft}<RoutineForm id={formId} start={draft} crew={hands} bind:saving onsaved={saved} />{/key}
			{#snippet footer()}
				<div class="acts">
					<Button variant="ghost" onclick={() => void closePanel()}>{m.action_cancel()}</Button>
					<Button type="submit" form={formId} variant="primary" loading={saving}>{m.routine_create()}</Button>
				</div>
			{/snippet}
		</SidePanel>
	{:else if opened}
		{@const routine = opened.routine}
		{@const state = routineState(routine)}
		<SidePanel title={routine.name} subtitle="{nameOf(routine.agent)}, {scheduleLabel(routine, language)}" agent={mascotOf(routine.agent)} thinking={state === 'running'} phone={phone.current} onclose={() => void closePanel()}>
			{#if isEditable}
				<div class="tabs">
					<Segmented
						ariaLabel={m.routine_tab_label()}
						options={[
							{ value: 'results', label: m.routine_tab_results() },
							{ value: 'setup', label: m.routine_tab_setup() },
						]}
						value={tab}
						onchange={(next) => (tab = next as typeof tab)}
					/>
				</div>
			{/if}
			{#if isEditable && tab === 'setup'}
				{#key routine.id}<RoutineForm id={formId} start={draftOf(routine, time.now, zone)} crew={hands} bind:saving onsaved={saved} />{/key}
			{:else}
				<RoutineOpened {opened} now={time.now} {language} busy={busy === routine.id} {approval} {answering} onturn={(on) => void turn(routine, on)} onanswer={(decision) => approval && void answer(approval, decision)} />
			{/if}
			{#snippet footer()}
				{#if isEditable}
					<div class="acts with-delete">
						<Button variant="ghost" iconOnly ariaLabel={m.routine_delete()} onclick={() => (asking = { what: 'delete', routine })}><Icon icon={Trash2} size={14} /></Button>
						{#if tab === 'setup'}
							<Button type="submit" form={formId} variant="primary" loading={saving}>{m.routine_save()}</Button>
						{:else}
							<Button disabled={state === 'running' || state === 'waiting' || busy === routine.id} onclick={() => (asking = { what: 'test', routine })}>{m.routine_test()}</Button>
						{/if}
					</div>
				{/if}
			{/snippet}
		</SidePanel>
	{:else if crewOpened}
		{@const theirs = routines.filter((routine) => routine.agent === crewOpened.value)}
		{@const status = crewStatus(theirs, time.now, zone, language)}
		<SidePanel title={crewOpened.label} subtitle={status.text} agent={crewOpened.mascot} thinking={status.state === 'running'} phone={phone.current} onclose={() => void closePanel()}>
			<CrewOpened routines={theirs} {language} {busy} onopen={(routine) => void openRoutine(routine.id, routine.last_run ? 'results' : 'setup')} onturn={(routine, on) => void turn(routine, on)} />
			{#snippet footer()}
				<div class="acts one">
					<Button variant="primary" onclick={() => begin({ agent: crewOpened.value })}>{m.crew_give({ name: crewOpened.label })}</Button>
				</div>
			{/snippet}
		</SidePanel>
	{/if}
{/snippet}

<PageFrame {data} title={m.nav_schedule()} acts={headActs} aside={panels}>
	{#if (!data.list || !data.schedule) && !retrying}
		<StateBanner kind="error" title={m.routine_error_title()} detail={m.routine_error_body()} actionLabel={m.action_retry()} onAction={retry} />
	{:else if !data.list || !data.schedule}
		<div class="skeleton" role="status" aria-label={m.routine_loading()}>
			{#each { length: 4 }, index (index)}
				<div><Skeleton width="100%" height="72px" /></div>
			{/each}
		</div>
	{:else if !routines.length && !entries.length}
		<EmptyCalendar {today} {starters} onpick={(starter) => begin({ ...START[starter.agent]?.(), agent: agentTypeOf(starter.agent), instruction: starter.prompt })}>
			<Button size="sm" onclick={() => begin()}>{m.routine_new()}</Button>
		</EmptyCalendar>
	{:else}
		{@const shared = { members, today, language, opened: opened?.routine.id }}
		{@const openWork = (work: Work) => void openRoutine(work.id, work.entry.run ? 'results' : 'setup')}
		<WorkToolbar view={data.view} {day} {language} {zone} compact={narrow.current} {hrefTo} onview={(view) => void move(address({ view }))} />
		{#if narrow.current}
			<CrewCards {members} oncrew={(agent) => void openCrew(agent)} />
			{#if data.view === 'month'}
				<WorkMonth {...shared} weeks={monthWeeks(day)} month={day} picked={day} small onopen={openWork} onday={pickDay} />
			{:else}
				<WeekStrip {members} days={weekOf(day)} picked={day} {today} {language} onday={pickDay} />
			{/if}
			<WorkDay {members} {day} {today} opened={shared.opened} title={dayName(day, language)} onopen={openWork} />
		{:else if data.view === 'week'}
			<WorkBoard {...shared} days={weekOf(day)} onopen={openWork} onday={pickDay} oncrew={(agent) => void openCrew(agent)} />
		{:else}
			<CrewCards {members} oncrew={(agent) => void openCrew(agent)} />
			{#if data.view === 'month'}
				<WorkMonth {...shared} weeks={monthWeeks(day)} month={day} onopen={openWork} onday={pickDay} />
			{:else}
				<WorkDay {members} {day} {today} opened={shared.opened} onopen={openWork} />
			{/if}
		{/if}
	{/if}

	{#if asking}
		{@const { what, routine } = asking}
		<Dialog open title={what === 'test' ? m.routine_test_title(routine) : m.routine_delete_title(routine)} size="sm" onclose={() => (asking = undefined)}>
			<p class="confirm">{what === 'test' ? m.routine_test_body({ agent: nameOf(routine.agent) }) : m.routine_delete_body()}</p>
			{#snippet footer()}
				<div class="acts">
					<Button variant="ghost" onclick={() => (asking = undefined)}>{m.action_cancel()}</Button>
					<Button variant={what === 'test' ? 'primary' : 'danger'} onclick={() => void confirmed()}>{what === 'test' ? m.routine_test_yes() : m.routine_delete()}</Button>
				</div>
			{/snippet}
		</Dialog>
	{/if}
</PageFrame>

<style>
	.new-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		height: 36px;
		padding: 0 16px;
		border: 0;
		border-radius: 10px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: var(--nv-weight-medium);
		white-space: nowrap;
		cursor: pointer;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.new-btn:active {
		transform: scale(0.96);
	}

	.skeleton {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.tabs {
		margin-bottom: 16px;
	}

	.confirm {
		margin: 0;
		font-size: var(--nv-text-control);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.acts {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.with-delete > :global(:first-child) {
		margin-inline-end: auto;
	}

	.one > :global(.nv-btn) {
		width: 100%;
	}

	@media (hover: hover) and (pointer: fine) {
		.new-btn:hover {
			opacity: 0.92;
		}
	}

	@media (max-width: 640px) {
		.acts {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.acts.with-delete {
			grid-template-columns: 44px minmax(0, 1fr);
		}

		.acts.one {
			grid-template-columns: minmax(0, 1fr);
		}

		.acts :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
		}
	}
</style>
