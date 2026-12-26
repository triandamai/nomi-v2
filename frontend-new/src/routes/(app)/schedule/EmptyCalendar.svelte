<script lang="ts">
	import type { Snippet } from 'svelte';
	import { dayNumber, inSameMonth, monthWeeks } from '$lib/inbox/schedule';
	import { m } from '$lib/paraglide/messages';
	import type { StarterChipItem } from '$lib/ui/blocks/StarterChips.svelte';
	import StarterChips from '$lib/ui/blocks/StarterChips.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';

	type Props = { today: string; starters: StarterChipItem[]; onpick: (item: StarterChipItem) => void; children: Snippet };

	let { today, starters, onpick, children }: Props = $props();

	const days = $derived(monthWeeks(today).flat());
</script>

<div class="empty">
	<div class="paper" aria-hidden="true">
		{#each days as day (day)}<span data-other={!inSameMonth(day, today)} data-today={day === today}>{dayNumber(day)}</span>{/each}
	</div>
	<div class="front">
		<span class="aura" data-nv-aura-halo aria-hidden="true"></span>
		<span class="crew" aria-hidden="true">
			{#each starters as starter (starter.agent)}<Mascot agent={starter.agent} size={32} live />{/each}
		</span>
		<p>{m.routine_empty()}</p>
		{@render children()}
		<StarterChips items={starters} ariaLabel={m.routine_starters()} {onpick} />
	</div>
</div>

<style>
	.empty {
		position: relative;
		display: grid;
		flex: 1;
		min-height: 480px;
		overflow: hidden;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-lg);
	}

	.empty > * {
		grid-area: 1 / 1;
	}

	.paper {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		grid-auto-rows: minmax(0, 1fr);
		opacity: 0.85;
		mask-image: radial-gradient(60% 56% at 50% 50%, transparent 40%, black 100%);
	}

	.paper span {
		padding: 10px 12px;
		border-block-end: 1px solid var(--nv-border);
		border-inline-end: 1px solid var(--nv-border);
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.paper [data-other='true'] {
		color: transparent;
	}

	.paper [data-today='true'] {
		color: var(--nv-accent-text);
	}

	.front {
		position: relative;
		display: flex;
		min-width: 0;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 16px;
		padding: 48px 16px;
		text-align: center;
	}

	.aura {
		position: absolute;
		width: 260px;
		height: 130px;
		border-radius: var(--nv-r-pill);
		opacity: 0.35;
		pointer-events: none;
	}

	.crew {
		position: relative;
		display: inline-flex;
		gap: 12px;
	}

	p {
		position: relative;
		margin: 0;
		font-size: var(--nv-text-lg);
		line-height: 1.3;
		font-weight: var(--nv-weight-medium);
		color: var(--nv-text);
		text-wrap: balance;
	}

	.front > :global(:is(button, .sc-row)) {
		position: relative;
	}

	.front > :global(.sc-row) {
		flex-wrap: wrap;
		justify-content: center;
		overflow: visible;
		padding: 0;
		-webkit-mask-image: none;
		mask-image: none;
	}

	.front :global(.sc-chip) {
		background: var(--nv-bg);
	}
</style>
