<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { pageAction } from '$lib/pageAction';
	import { REPEATS, monthDayOptions, weekdayOptions, type RoutineDraft } from '$lib/inbox/routines';
	import type { RoutineRepeat } from '$lib/adapters/api';
	import type { CrewId } from '$lib/ds/agents/crew';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';

	type Props = { id: string; start: RoutineDraft; crew: { value: string; label: string; mascot: CrewId }[]; saving: boolean; onsaved: (name: string, isNew: boolean) => void };

	let { id, start, crew, saving = $bindable(), onsaved }: Props = $props();

	const who = $props.id();
	const language = getLocale();
	const REPEAT_NAME: Record<RoutineRepeat, () => string> = {
		once: m.routine_repeat_once,
		daily: m.routine_repeat_daily,
		weekdays: m.routine_repeat_weekdays,
		weekly: m.routine_repeat_weekly,
		monthly: m.routine_repeat_monthly,
	};
	const repeats = REPEATS.map((value) => ({ value, label: REPEAT_NAME[value]() }));

	const initial = () => ({ ...start });
	const draft = $state(initial());
	let wrong = $state<{ field?: string; message: string }>();
	const errorOf = (field: string) => (wrong?.field === field ? wrong.message : undefined);

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (saving) return;
		saving = true;
		wrong = undefined;
		const result = await pageAction('/schedule', 'save', { ...draft, quiet: String(draft.quiet), timezone: Intl.DateTimeFormat().resolvedOptions().timeZone });
		saving = false;
		if (result.ok) return onsaved(draft.name.trim(), !draft.id);
		wrong = result;
	}
</script>

<form {id} class="new-dlg-form" onsubmit={save} novalidate>
	<fieldset class="who" aria-describedby={errorOf('agent') ? `${who}-wrong` : undefined}>
		<legend>{m.routine_who()}</legend>
		<div class="faces">
			{#each crew as member (member.value)}
				<label class="face">
					<input type="radio" name={who} value={member.value} bind:group={draft.agent} />
					<Mascot agent={member.mascot} size={32} live mood={draft.agent === member.value ? 'happy' : 'idle'} />
					<span>{member.label}</span>
				</label>
			{/each}
		</div>
		{#if errorOf('agent')}<p id="{who}-wrong" class="wrong" role="alert">{errorOf('agent')}</p>{/if}
	</fieldset>
	<Input label={m.routine_name()} bind:value={draft.name} placeholder={m.routine_name_hint()} maxlength={80} error={errorOf('name')} />
	<Textarea label={m.routine_what()} bind:value={draft.instruction} placeholder={m.routine_what_hint()} rows={4} maxlength={4000} error={errorOf('instruction')} />
	<div class="when">
		<Select label={m.routine_repeat()} options={repeats} value={draft.repeat} onchange={(next) => (draft.repeat = next as RoutineRepeat)} />
		{#if draft.repeat === 'weekly'}
			<Select label={m.routine_day()} options={weekdayOptions(language)} bind:value={draft.weekday} error={errorOf('weekday')} />
		{:else if draft.repeat === 'monthly'}
			<Select label={m.routine_day()} options={monthDayOptions()} bind:value={draft.monthDay} error={errorOf('month_day')} />
		{:else if draft.repeat === 'once'}
			<Input label={m.routine_date()} type="date" bind:value={draft.date} error={errorOf('date')} />
		{/if}
		<Input label={m.routine_time()} type="time" bind:value={draft.time} error={errorOf('time')} />
	</div>
	<div class="pc-opt-row">
		<div class="pc-opt-copy">
			<span class="pc-opt-title">{m.routine_quiet()}</span>
			<span class="pc-opt-hint">{m.routine_quiet_hint()}</span>
		</div>
		<Switch bind:checked={draft.quiet} label={m.routine_quiet()} />
	</div>
	{#if wrong && !wrong.field && wrong.message}<p class="wrong" role="alert">{wrong.message}</p>{/if}
</form>

<style>
	.new-dlg-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.when {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		align-items: start;
		gap: 12px;
	}

	.pc-opt-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
	}

	.pc-opt-copy {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
	}

	.pc-opt-title {
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.pc-opt-hint {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.wrong {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-danger);
	}

	.who {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	.who legend {
		margin-bottom: 8px;
		padding: 0;
		font-size: 13px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
	}

	.faces {
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		gap: 4px;
	}

	.face {
		position: relative;
		display: flex;
		min-width: 0;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 10px 4px 8px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-md);
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-2);
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.face input {
		position: absolute;
		inset: 0;
		margin: 0;
		opacity: 0;
		pointer-events: none;
	}

	.face:has(input:checked) {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
	}

	.face:has(input:focus-visible) {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	@media (hover: hover) and (pointer: fine) {
		.face:not(:has(input:checked)):hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (max-width: 640px) {
		.new-dlg-form :global(input),
		.new-dlg-form :global(textarea),
		.new-dlg-form :global(select) {
			font-size: 16px;
		}
	}
</style>
