<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { dayName, dayNumber, inSameMonth, weekdayShort } from '$lib/inbox/schedule';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { BoardProps, Work } from './work';

	type Props = BoardProps & { weeks: string[][]; month: string; picked?: string; small?: boolean; onday: (day: string) => void };

	let { members, weeks, month, today, language, opened, picked, small = false, onopen, onday }: Props = $props();

	const SHOWN = 3;
	const workOn = (day: string): Work[] => members.flatMap((member) => member.days.get(day) ?? []).sort((a, b) => Date.parse(a.entry.at) - Date.parse(b.entry.at));
	const said = (day: string, count: number) => {
		const name = dayName(day, language);
		if (!count) return m.schedule_no_work({ day: name });
		return count === 1 ? m.schedule_has_one({ day: name }) : m.schedule_has_work({ day: name, count });
	};
</script>

<div class="month" data-small={small}>
	<div class="names" aria-hidden="true">
		{#each weeks[0] as day (day)}<span>{weekdayShort(day, language)}</span>{/each}
	</div>
	<ol class="days">
		{#each weeks.flat() as day (day)}
			{@const work = workOn(day)}
			<li data-other={!inSameMonth(day, month)} data-today={day === today} data-picked={small && picked === day}>
				{#if small}
					<button type="button" class="spot" aria-label={said(day, work.length)} aria-pressed={picked === day} onclick={() => onday(day)}>
						<span class="num">{dayNumber(day)}</span>
						<span class="dots">{#each [...new Set(work.map((one) => one.agent))].slice(0, SHOWN) as agent (agent)}<Mascot {agent} size={16} live={false} />{/each}</span>
					</button>
				{:else}
					<button type="button" class="num-btn" aria-label={said(day, work.length)} onclick={() => onday(day)}><span class="num">{dayNumber(day)}</span></button>
					{#each work.slice(0, SHOWN) as one (one.key)}
						<button type="button" class="line" data-state={one.state} data-selected={opened === one.id} aria-label={one.label} onclick={() => onopen(one)}>
							<Mascot agent={one.agent} size={16} live={false} />
							<span class="line-name">{one.name}</span>
						</button>
					{/each}
					{#if work.length > SHOWN}<button type="button" class="more" onclick={() => onday(day)}>{m.schedule_more({ count: work.length - SHOWN })}</button>{/if}
				{/if}
			</li>
		{/each}
	</ol>
</div>

<style>
	.month {
		overflow: hidden;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.names,
	.days {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.names span {
		padding: 10px;
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-3);
	}

	.days li {
		display: flex;
		min-width: 0;
		min-height: 124px;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-top: 1px solid var(--nv-border);
	}

	.days li:not(:nth-child(7n + 1)) {
		border-inline-start: 1px solid var(--nv-border);
	}

	.days li[data-other='true'] > * {
		opacity: 0.45;
	}

	button {
		border: 0;
		background: transparent;
		color: inherit;
		font-family: var(--nv-font-sans);
		cursor: pointer;
	}

	.num-btn {
		align-self: flex-start;
		padding: 0;
	}

	.num {
		display: inline-flex;
		min-width: 24px;
		height: 24px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		font-size: 12px;
		color: var(--nv-text-2);
		font-variant-numeric: tabular-nums;
	}

	[data-today='true'] .num {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-weight: var(--nv-weight-medium);
	}

	.line {
		display: flex;
		width: 100%;
		min-width: 0;
		height: 24px;
		align-items: center;
		gap: 6px;
		padding: 0 4px;
		border-radius: var(--nv-r-xs);
		font-size: 12px;
		color: var(--nv-text-2);
		text-align: start;
		transition: background var(--nv-dur-fast) ease;
	}

	.line-name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.line[data-state='done'] {
		color: var(--nv-text);
	}

	.line[data-state='waiting'] {
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.line[data-state='running'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.line[data-state='failed'] {
		color: var(--nv-danger);
	}

	.line[data-selected='true'] {
		background: var(--nv-surface-2);
	}

	.more {
		align-self: flex-start;
		padding: 2px 4px;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.month[data-small='true'] .names span {
		padding: 8px 0;
		text-align: center;
	}

	.month[data-small='true'] .days li {
		min-height: 56px;
		padding: 0;
		border-inline-start: 0;
	}

	.spot {
		display: flex;
		width: 100%;
		min-height: 56px;
		flex-direction: column;
		align-items: center;
		gap: 2px;
		padding: 4px 0;
	}

	.dots {
		display: flex;
		height: 16px;
	}

	.dots > :global(* + *) {
		margin-inline-start: -5px;
	}

	li[data-picked='true'] {
		background: var(--nv-surface-2);
	}

	@media (hover: hover) and (pointer: fine) {
		.line:hover {
			background: var(--nv-surface-hover);
		}

		.more:hover {
			color: var(--nv-text);
		}
	}
</style>
