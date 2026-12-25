<script lang="ts">
	import { ChevronUp, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ColourField from '$lib/canvas/panel/ColourField.svelte';
	import { kindWord } from '$lib/canvas/words';
	import { m } from '$lib/paraglide/messages';
	import { boardSwatches, fillHex, WHITE } from './boardColours';
	import { BOARD_TEXT_MAX, type BoardEditing } from './boardEditing.svelte';
	import type { StudioTokenVariable } from './openPencilCanvas';

	type Props = { board: BoardEditing; variables: StudioTokenVariable[]; touch?: boolean; onask: () => void; onclose: () => void };
	let { board, variables, touch = false, onask, onclose }: Props = $props();

	const KIND_WORD = { text: 'text', icon: 'icon', shape: 'part', other: 'part' } as const;
	const FILL_WORD = { text: m.canvas_text_colour, icon: m.studio_edit_colour, shape: m.canvas_background, other: m.studio_edit_colour };

	let typed = $state<string | null>(null);
	const part = $derived(board.part);
	const text = $derived(typed !== null && (typed === part?.text || !typed.trim()) ? typed : (part?.text ?? ''));
	const swatches = $derived(boardSwatches(board.colours, variables));
	const hexNow = $derived(fillHex(part?.fill ?? null, variables));
	const picked = $derived(swatches.find((swatch) => swatch.hex === hexNow)?.value ?? hexNow);

	function type(words: string) {
		typed = words;
		if (words.trim()) board.setText(words);
	}
</script>

<section class="bp" aria-label={m.studio_edit_panel()}>
	<header class="bp-head">
		<h2 class="bp-title">{part ? kindWord(KIND_WORD[part.kind]) : m.studio_edit_panel()}</h2>
		{#if part?.outer}
			<button type="button" class="bp-icon" aria-label={m.canvas_outer()} title={m.canvas_outer()} onclick={board.chooseOuter}><Icon icon={ChevronUp} size={16} /></button>
		{/if}
		<button type="button" class="bp-icon" aria-label={m.canvas_done()} title={m.canvas_done()} onclick={onclose}><Icon icon={X} size={16} /></button>
	</header>
	{#key part?.id}
		<div class="bp-body" onfocusout={() => (typed = null)}>
			{#if !part}
				<p class="bp-note">{touch ? m.studio_edit_hint_touch() : m.studio_edit_hint()}</p>
			{:else if part.kind === 'other'}
				<p class="bp-note">{m.studio_edit_not_here()}</p>
				<div><Button size="sm" variant="secondary" onclick={onask}>{m.studio_edit_ask_sora()}</Button></div>
			{:else}
				{#if part.kind === 'text'}
					<Textarea label={m.canvas_text()} rows={(part.text ?? '').length > 60 ? 4 : 2} maxlength={BOARD_TEXT_MAX} bind:value={() => text, type} />
				{/if}
				<ColourField label={FILL_WORD[part.kind]()} value={picked} shown={hexNow ?? WHITE} {swatches} onpick={board.setFill} />
			{/if}
		</div>
	{/key}
</section>

<style>
	.bp {
		display: flex;
		width: 100%;
		min-height: 0;
		max-height: 100%;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.bp-head {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
		padding: 10px 12px 6px 16px;
	}

	.bp-title {
		min-width: 0;
		flex: 1;
		margin: 0;
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	.bp-icon {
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

	.bp-icon:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -1px;
	}

	.bp-body {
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

	.bp-body > :global(*) {
		flex-shrink: 0;
	}

	.bp-note {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		line-height: 1.5;
		text-wrap: pretty;
	}

	@media (hover: hover) {
		.bp-icon:hover {
			background: var(--nv-hover);
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse) {
		.bp-icon {
			width: 44px;
			height: 44px;
		}
	}
</style>
