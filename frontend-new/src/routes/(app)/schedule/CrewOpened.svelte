<script lang="ts">
	import type { Routine } from '$lib/adapters/api';
	import { scheduleLabel, routineState } from '$lib/inbox/routines';
	import { m } from '$lib/paraglide/messages';
	import Switch from '$lib/ui/primitives/Switch.svelte';

	type Props = { routines: Routine[]; language: string; busy: string; onopen: (routine: Routine) => void; onturn: (routine: Routine, on: boolean) => void };

	let { routines, language, busy, onopen, onturn }: Props = $props();

	const SAID = { waiting: m.routine_needs_ok, running: m.crew_working_now, failed: m.routine_state_failed, paused: m.routine_filter_paused, on: undefined };
</script>

{#if routines.length}
	<ul>
		{#each routines as routine (routine.id)}
			{@const state = routineState(routine)}
			<li>
				<button type="button" onclick={() => onopen(routine)}>
					<span class="name">{routine.name}</span>
					<span class="when">{scheduleLabel(routine, language)}</span>
					{#if SAID[state]}<span class="state" data-state={state}>{SAID[state]()}</span>{/if}
				</button>
				<Switch checked={routine.status === 'active'} label={m.routine_switch({ name: routine.name })} disabled={busy === routine.id} onchange={(on) => onturn(routine, on)} />
			</li>
		{/each}
	</ul>
{:else}
	<p>{m.crew_free()}</p>
{/if}

<style>
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	li + li {
		border-top: 1px solid var(--nv-border);
	}

	button {
		display: flex;
		flex: 1;
		min-width: 0;
		flex-direction: column;
		gap: 2px;
		padding: 14px 0;
		border: 0;
		background: transparent;
		font-family: var(--nv-font-sans);
		text-align: start;
		cursor: pointer;
	}

	.name {
		font-size: 14px;
		font-weight: var(--nv-weight-medium);
		line-height: 20px;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.when,
	.state,
	p {
		font-size: 12px;
		line-height: 18px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.state[data-state='waiting'] {
		color: var(--nv-warn);
	}

	.state[data-state='running'] {
		color: var(--nv-accent-text);
	}

	.state[data-state='failed'] {
		color: var(--nv-danger);
	}

	@media (hover: hover) and (pointer: fine) {
		button:hover .when {
			color: var(--nv-text-2);
		}
	}
</style>
