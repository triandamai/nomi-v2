<script lang="ts">
	import { EyeOff } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import type { Layer } from '../bridge';
	import type { Editing } from '../editing.svelte';
	import { partName } from '../words';

	let { editing }: { editing: Editing } = $props();

	const DEPTH_SHOWN = 6;
	const nameOf = (layer: Layer) => (layer.count > 1 ? m.canvas_part_times({ name: partName(layer), count: layer.count }) : partName(layer));
</script>

{#if editing.layers.length === 0}
	<p class="ll-none">{m.canvas_no_parts()}</p>
{:else}
	<ul class="ll" onpointerleave={() => editing.hover(null)}>
		{#each editing.layers as layer (layer.key)}
			<li>
				<button
					type="button"
					style:--depth={Math.min(layer.depth, DEPTH_SHOWN)}
					aria-current={editing.chosen?.key === layer.key ? 'true' : undefined}
					onpointerenter={() => editing.hover(layer.key)}
					onfocus={() => editing.hover(layer.key)}
					onclick={() => editing.pick(layer.key)}
				>
					<span>{nameOf(layer)}</span>
					{#if layer.hidden}<span class="ll-hidden"><Icon icon={EyeOff} size={13} label={m.canvas_part_hidden()} /></span>{/if}
				</button>
			</li>
		{/each}
	</ul>
{/if}

<style>
	.ll {
		margin: 0 -8px;
		padding: 0;
		list-style: none;
	}

	.ll button {
		display: flex;
		width: 100%;
		min-height: 32px;
		align-items: center;
		gap: 8px;
		padding: 4px 8px 4px calc(8px + var(--depth) * 12px);
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-control);
		text-align: start;
		cursor: pointer;
	}

	.ll button > span:first-child {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ll-hidden {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.ll button[aria-current] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ll button:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) {
		.ll button:hover:not([aria-current]) {
			background: var(--nv-surface-hover);
		}
	}

	.ll-none {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.5;
	}

	@media (pointer: coarse), (max-width: 768px) {
		.ll button {
			min-height: 44px;
		}
	}
</style>
