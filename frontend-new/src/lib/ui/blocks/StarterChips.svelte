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
		onpick?: (item: StarterChipItem) => void;
	};

	let { items, onpick }: Props = $props();
</script>

<div class="sc-row" aria-label="Quick prompt starters">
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
		gap: 8px;
		width: 100%;
	}

	.sc-chip {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		min-height: 34px;
		padding-inline: 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		flex-shrink: 0;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.sc-chip:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px) {
		.sc-row {
			flex-wrap: nowrap;
			justify-content: flex-start;
			overflow-x: auto;
			scrollbar-width: none;
		}
	}
</style>
