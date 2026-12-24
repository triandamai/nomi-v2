<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { dayName, dayNumber, weekdayShort } from '$lib/inbox/schedule';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { Member } from './work';

	type Props = { members: Member[]; days: string[]; picked: string; today: string; language: string; onday: (day: string) => void };

	let { members, days, picked, today, language, onday }: Props = $props();

	const SHOWN = 3;
	const working = (day: string) => members.filter((member) => member.days.has(day));
	const said = (day: string) => {
		const count = members.reduce((sum, member) => sum + (member.days.get(day)?.length ?? 0), 0);
		const name = dayName(day, language);
		if (!count) return m.schedule_no_work({ day: name });
		return count === 1 ? m.schedule_has_one({ day: name }) : m.schedule_has_work({ day: name, count });
	};
</script>

<div class="strip">
	{#each days as day (day)}
		<button type="button" aria-label={said(day)} aria-pressed={picked === day} data-today={day === today} onclick={() => onday(day)}>
			<span class="name">{weekdayShort(day, language)}</span>
			<span class="num">{dayNumber(day)}</span>
			<span class="who">{#each working(day).slice(0, SHOWN) as member (member.agent)}<Mascot agent={member.mascot} size={16} live={false} />{/each}</span>
		</button>
	{/each}
</div>

<style>
	.strip {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		gap: 4px;
	}

	button {
		display: flex;
		min-width: 0;
		min-height: 80px;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding: 8px 0;
		border: 1px solid transparent;
		border-radius: var(--nv-r-md);
		background: transparent;
		font-family: var(--nv-font-sans);
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	button[aria-pressed='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.name {
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-3);
	}

	.num {
		display: inline-flex;
		min-width: 24px;
		height: 24px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		font-size: 14px;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
	}

	[data-today='true'] .num {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.who {
		display: flex;
		height: 16px;
	}

	.who > :global(* + *) {
		margin-inline-start: -6px;
	}

	@media (hover: hover) and (pointer: fine) {
		button:hover {
			background: var(--nv-surface);
		}
	}
</style>
