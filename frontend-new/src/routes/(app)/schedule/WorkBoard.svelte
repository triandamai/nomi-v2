<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { dayName, dayNumber, weekdayShort } from '$lib/inbox/schedule';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import WorkEntry from '$lib/ui/blocks/WorkEntry.svelte';
	import type { BoardProps } from './work';

	type Props = BoardProps & { days: string[]; onday: (day: string) => void; oncrew: (agent: string) => void };

	let { members, days, today, language, opened, onopen, onday, oncrew }: Props = $props();

	const SHOWN = 3;
</script>

<div class="board">
	<table>
		<thead>
			<tr>
				<th scope="col" class="crew-col">{m.schedule_crew()}</th>
				{#each days as day (day)}
					<th scope="col" data-today={day === today} aria-current={day === today ? 'date' : undefined}>
						<button type="button" class="day" aria-label={m.schedule_open_day({ day: dayName(day, language) })} onclick={() => onday(day)}>
							<span>{weekdayShort(day, language)}</span>
							<span class="num">{dayNumber(day)}</span>
						</button>
					</th>
				{/each}
			</tr>
		</thead>
		<tbody>
			{#each members as member (member.agent)}
				<tr>
					<th scope="row" class="crew-col">
						<button type="button" class="member" aria-label={m.crew_open({ name: member.name })} onclick={() => oncrew(member.agent)}>
							<Mascot agent={member.mascot} size={32} live mood={member.status.state === 'running' ? 'thinking' : 'idle'} />
							<span class="member-copy">
								<span class="member-name">{member.name}</span>
								<span class="member-status" data-state={member.status.state}>{member.status.text}</span>
							</span>
						</button>
					</th>
					{#each days as day (day)}
						{@const jobs = member.days.get(day) ?? []}
						<td data-today={day === today}>
							<div class="cell">
								{#each jobs.slice(0, SHOWN) as work (work.key)}
									<WorkEntry name={work.name} time={work.time} state={work.state} status={work.status} label={work.label} selected={opened === work.id} onOpen={() => onopen(work)} />
								{/each}
								{#if jobs.length > SHOWN}<button type="button" class="more" onclick={() => onday(day)}>{m.schedule_more({ count: jobs.length - SHOWN })}</button>{/if}
							</div>
						</td>
					{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.board {
		overflow: hidden;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	table {
		width: 100%;
		border-collapse: collapse;
		table-layout: fixed;
	}

	th,
	td {
		padding: 0;
		font-weight: var(--nv-weight-regular);
		text-align: start;
		vertical-align: top;
	}

	th + th,
	th + td,
	td + td {
		border-inline-start: 1px solid var(--nv-border);
	}

	tbody tr {
		border-top: 1px solid var(--nv-border);
	}

	.crew-col {
		width: 184px;
	}

	thead .crew-col {
		padding: 12px 16px;
		font-size: 12px;
		line-height: 20px;
		color: var(--nv-text-3);
	}

	.day {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 6px;
		padding: 12px 10px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-family: var(--nv-font-sans);
		font-size: 12px;
		line-height: 20px;
		cursor: pointer;
		transition: color var(--nv-dur-fast) ease;
	}

	.num {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium);
		font-variant-numeric: tabular-nums;
	}

	[data-today='true'] .num {
		display: inline-flex;
		min-width: 20px;
		height: 20px;
		align-items: center;
		justify-content: center;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	td[data-today='true'] {
		background: color-mix(in oklab, var(--nv-accent) 5%, transparent);
	}

	.cell {
		display: flex;
		min-height: 88px;
		flex-direction: column;
		gap: 6px;
		padding: 6px;
	}

	.more {
		align-self: flex-start;
		padding: 2px 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-family: var(--nv-font-sans);
		font-size: 12px;
		line-height: 18px;
		cursor: pointer;
	}

	.member {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 10px;
		padding: 14px 12px 14px 16px;
		border: 0;
		background: transparent;
		font-family: var(--nv-font-sans);
		text-align: start;
		cursor: pointer;
	}

	.member-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.member-name {
		font-size: 14px;
		font-weight: var(--nv-weight-medium);
		line-height: 20px;
		color: var(--nv-text);
	}

	.member-status {
		font-size: 12px;
		line-height: 16px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.member-status[data-state='waiting'] {
		color: var(--nv-warn);
	}

	.member-status[data-state='running'] {
		color: var(--nv-accent-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.day:hover,
		.more:hover,
		.member:hover .member-status[data-state='on'],
		.member:hover .member-status[data-state='paused'] {
			color: var(--nv-text);
		}
	}
</style>
