<script lang="ts">
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import type { CrewId } from '$lib/ds/agents/crew';

	export type StarterChipItem = {
		label: string;
		agent: CrewId;
		prompt: string;
	};

	type Props = {
		items: StarterChipItem[];
		ariaLabel?: string;
		onpick?: (item: StarterChipItem) => void;
	};

	let { items, ariaLabel = 'Quick prompt starters', onpick }: Props = $props();
</script>

<div class="sc-row" aria-label={ariaLabel}>
	{#each items as item (item.label)}
		<button type="button" class="sc-chip" onclick={() => onpick?.(item)}>
			<Mascot agent={item.agent} size={16} live={false} />
			<span>{item.label}</span>
		</button>
	{/each}
</div>

<style>
	.sc-row {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 7px;
		width: 100%;
	}

	.sc-chip {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 32px;
		padding-inline: 11px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-surface) 62%, transparent);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		flex-shrink: 0;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.sc-chip:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.sc-chip:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface);
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px) {
		.sc-row {
			flex-wrap: nowrap;
			justify-content: flex-start;
			overflow-x: auto;
			touch-action: pan-x pan-y;
			scrollbar-width: none;
			padding-inline-end: 24px;
			mask-image: linear-gradient(to right, black 0%, black 88%, transparent 100%);
			-webkit-mask-image: linear-gradient(to right, black 0%, black 88%, transparent 100%);
		}

		.sc-row::-webkit-scrollbar {
			display: none;
		}
	}
</style>
