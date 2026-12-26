<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import type { Editing } from '$lib/canvas/editing.svelte';
	import { isWriting } from '$lib/canvas/modes';
	import LayerList from '$lib/canvas/panel/LayerList.svelte';
	import PartFields from '$lib/canvas/panel/PartFields.svelte';
	import ThemeFields from '$lib/canvas/panel/ThemeFields.svelte';
	import { m } from '$lib/paraglide/messages';

	type Tab = 'part' | 'look' | 'list';
	type Props = { editing: Editing; phone?: boolean; enabled?: boolean; onask: () => void; onclose: () => void };

	let { editing, phone = false, enabled = true, onask, onclose }: Props = $props();

	let panel = $state<HTMLElement>();
	let opened = $state<Tab | null>(null);
	const tab = $derived<Tab>(opened ?? (editing.chosen || phone ? 'part' : 'look'));
	const partKey = $derived(editing.chosen?.key ?? null);

	$effect(() => {
		void partKey;
		untrack(() => (opened = null));
	});

	$effect(() => {
		if (!partKey || !editing.look || !untrack(() => editing.chosen?.byKey)) return;
		void tick().then(() => panel?.querySelector<HTMLElement>('.cp-body :is(textarea, input, select, button):not(:disabled)')?.focus());
	});

	function open(value: string) {
		opened = value as Tab;
		if (value === 'list') editing.askLayers();
	}

	function showField() {
		const field = document.activeElement;
		if (field instanceof HTMLElement && panel?.contains(field) && isWriting(field)) field.scrollIntoView({ block: 'nearest' });
	}

	function handleKey(event: KeyboardEvent) {
		if (!enabled || event.defaultPrevented || event.isComposing) return;
		const command = event.metaKey || event.ctrlKey;
		if (!command && event.key !== 'Escape' && (isWriting(event.target) || (event.target instanceof Element && event.target.closest('button, a, [role]')))) return;
		if (editing.press({ key: event.key, command, shift: event.shiftKey })) event.preventDefault();
	}
</script>

<svelte:window onkeydowncapture={handleKey} onresize={showField} />

<section bind:this={panel} class="cp" aria-label={m.canvas_panel()}>
	<header class="cp-head">
		<Segmented
			ariaLabel={m.canvas_panel()}
			value={tab}
			options={[
				{ value: 'part', label: m.canvas_tab_part() },
				{ value: 'look', label: m.canvas_tab_look() },
				{ value: 'list', label: m.canvas_tab_list() },
			]}
			onchange={open}
		/>
		<button type="button" class="cp-close" aria-label={m.canvas_done()} title={m.canvas_done()} onclick={onclose}><Icon icon={X} size={16} /></button>
	</header>
	{#key `${tab}-${partKey}`}
		<div class="cp-body">
			{#if tab === 'look'}
				<ThemeFields {editing} />
			{:else if tab === 'list'}
				<LayerList {editing} />
			{:else if editing.chosen}
				<PartFields {editing} part={editing.chosen} {onask} />
			{:else}
				<p class="cp-hint">{phone ? m.canvas_edit_hint_touch() : m.canvas_edit_hint()}</p>
			{/if}
		</div>
	{/key}
</section>

<style>
	.cp {
		display: flex;
		width: 100%;
		min-height: 0;
		max-height: 100%;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.cp-head {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding: 10px 12px 10px 16px;
	}

	.cp-head :global(.nv-seg) {
		min-width: 0;
		flex: 1;
	}

	.cp-close {
		display: grid;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
	}

	.cp-close:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -1px;
	}

	.cp-body {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 16px;
		padding: 6px 16px 16px;
		overflow: hidden auto;
		overscroll-behavior: contain;
		scrollbar-width: thin;
	}

	.cp-body > :global(*) {
		flex-shrink: 0;
	}

	.cp-hint {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		line-height: 1.5;
	}

	@media (hover: hover) {
		.cp-close:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse), (max-width: 768px) {
		.cp-close {
			width: 44px;
			height: 44px;
		}

		.cp :global(.nv-seg .nv-seg-opt) {
			height: 38px;
		}

		.cp-body > :global(.nv-btn) {
			min-height: 44px;
		}
	}
</style>
