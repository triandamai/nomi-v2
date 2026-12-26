<script lang="ts">
	import { Undo2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import type { Editing, RefusedEdit } from '$lib/canvas/editing.svelte';
	import { m } from '$lib/paraglide/messages';

	type Savable = Pick<Editing, 'count' | 'saving' | 'problem' | 'refused' | 'undo' | 'discard' | 'drop'>;
	type Props = { editing: Savable; phone?: boolean; onsave: () => void };
	let { editing, phone = false, onsave }: Props = $props();

	const PROBLEM: Record<number, () => string> = { 0: m.canvas_save_away, 402: m.canvas_save_full, 409: m.canvas_save_changed };

	const problem = $derived(editing.problem === null ? null : (PROBLEM[editing.problem] ?? m.canvas_save_failed)());

	function why({ why, part, unsaved }: RefusedEdit): string {
		const name = unsaved.target ? part : m.canvas_whole_app();
		return why === 'changed' ? m.canvas_refused_changed({ part: name }) : why === 'from_data' ? m.canvas_refused_data({ part: name }) : m.canvas_refused_other({ part: name });
	}
</script>

<div class="cs" data-phone={phone ? '' : undefined}>
	{#each editing.refused as refused (refused.id)}
		<div class="cs-note" role="status">
			<p>{why(refused)}</p>
			<Button size="sm" variant="ghost" onclick={() => editing.drop(refused.id)}>{m.canvas_drop()}</Button>
		</div>
	{/each}
	{#if problem}<p class="cs-note" role="alert">{problem}</p>{/if}
	<div class="cs-row">
		<span class="cs-count" aria-live="polite">{editing.count === 1 ? m.canvas_change_one() : m.canvas_change_many({ count: editing.count })}</span>
		<button type="button" class="cs-undo" aria-label={m.canvas_undo()} title={`${m.canvas_undo()} (⌘Z)`} disabled={editing.saving} onclick={editing.undo}><Icon icon={Undo2} size={15} /></button>
		<Button size="sm" variant="ghost" disabled={editing.saving} onclick={editing.discard}>{m.canvas_discard()}</Button>
		<Button size="sm" variant="primary" loading={editing.saving} onclick={onsave}>{m.canvas_save()}</Button>
	</div>
</div>

<style>
	.cs {
		display: flex;
		width: fit-content;
		max-width: 100%;
		flex-direction: column;
		padding: 4px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.cs-row {
		display: flex;
		align-items: center;
		gap: 4px;
	}

	.cs-count {
		min-width: 0;
		flex: 1;
		padding: 0 12px;
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.cs-undo {
		display: grid;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
	}

	.cs-undo:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -1px;
	}

	.cs-note {
		display: flex;
		max-width: 420px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		margin: 0;
		padding: 8px 4px 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		line-height: 1.45;
	}

	.cs-note p {
		min-width: 0;
		margin: 0;
		overflow-wrap: anywhere;
	}

	.cs[data-phone] {
		width: 100%;
		padding: 0;
		border: 0;
		background: transparent;
		box-shadow: none;
	}

	.cs[data-phone] .cs-count {
		padding-left: 4px;
	}

	.cs[data-phone] .cs-note {
		max-width: none;
		padding-left: 4px;
	}

	@media (hover: hover) {
		.cs-undo:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse), (max-width: 768px) {
		.cs-undo {
			width: 44px;
			height: 44px;
		}

		.cs :global(.nv-btn) {
			min-height: 44px;
		}
	}
</style>
