<script lang="ts">
	import { ArrowDown, ArrowUp, ChevronUp, Copy, Eye, EyeOff, Trash2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import { m } from '$lib/paraglide/messages';
	import type { Picked } from '../bridge';
	import { isSafeLink, oneLine, TEXT_MAX } from '../edits';
	import type { Editing } from '../editing.svelte';
	import { choicesOf, cornerInPx, isScreens, sizeInPx, spaceInPx, type StyleId } from '../styles';
	import { hexOf } from '../theme';
	import { partName } from '../words';
	import ColourField from './ColourField.svelte';
	import PictureField from './PictureField.svelte';
	import StepField from './StepField.svelte';
	import { colourWord } from './words';

	type Props = { editing: Editing; part: Picked; onask: () => void };
	let { editing, part, onask }: Props = $props();

	const HOLDS_PARTS = new Set(['part', 'list', 'nav', 'header', 'footer', 'form', 'card', 'item']);
	const WHAT: Record<StyleId, () => string> = {
		color: m.canvas_text_colour,
		background: m.canvas_background,
		size: m.canvas_size,
		weight: m.canvas_weight,
		align: m.canvas_align,
		radius: m.canvas_corners,
		padding: m.canvas_inside,
		gap: m.canvas_between,
		border: m.canvas_border,
		show: m.canvas_hide,
	};

	let typedText = $state<string | null>(null);
	let typedLink = $state<string | null>(null);

	const look = $derived(editing.look);
	const isPicture = $derived(part.kind === 'image' || part.kind === 'video');
	const hasText = $derived(part.text !== null);
	const holdsParts = $derived(!hasText && HOLDS_PARTS.has(part.kind));
	const text = $derived(typedText !== null && (oneLine(typedText) === editing.text || !typedText.trim()) ? typedText : editing.text);
	const link = $derived(typedLink ?? editing.link);
	const isLinkWrong = $derived(typedLink !== null && typedLink !== '' && !isSafeLink(typedLink));
	const isStuck = $derived(look !== null && look.text !== 'fixed' && !look.style && !look.picture && !look.link);
	const orderLeft = $derived({ up: (look?.up ?? 0) + editing.moved, down: (look?.down ?? 0) - editing.moved });

	const swatches = $derived.by(() => {
		const theme = editing.themeNow;
		const own = (theme?.colours ?? []).map((colour) => ({ value: theme?.classes.includes(colour.name) ? colour.name : colour.light, hex: colour.light, label: colourWord(theme, colour.name) }));
		const each = own.filter((one, index) => own.findIndex((other) => other.hex === one.hex) === index).slice(0, 10);
		const plain = [
			{ value: 'white', hex: '#ffffff', label: m.canvas_white() },
			{ value: 'black', hex: '#000000', label: m.canvas_black() },
		];
		return [...each, ...plain.filter((one) => !each.some((other) => other.value === one.hex))];
	});
	const px = (value: number) => `${value} px`;
	const shownColour = (id: 'color' | 'background') => {
		const value = editing.valueOf(id);
		const known = swatches.find((swatch) => swatch.value === value)?.hex;
		return known ?? (value?.startsWith('#') ? value : hexOf(part.looks[id === 'color' ? 'color' : 'background-color'] ?? '')) ?? '#ffffff';
	};
	const pick = (id: StyleId) => (value: string) => editing.setStyle(id, value);

	function typeText(value: string) {
		typedText = value;
		editing.setText(value);
	}

	function typeLink(value: string) {
		typedLink = value;
		if (isSafeLink(value)) editing.setLink(value);
	}
</script>

<header class="pt-head">
	<h3>{partName(part)}</h3>
	{#if part.outer}
		<button type="button" class="pt-outer" aria-label={m.canvas_outer()} title={m.canvas_outer()} onclick={editing.pickOuter}><Icon icon={ChevronUp} size={15} /></button>
	{/if}
</header>

{#if part.repeats > 1}<p class="pt-note">{m.canvas_in_places({ count: part.repeats })}</p>{/if}

{#if look === null}
	<p class="pt-note" aria-live="polite">{m.pb_preview_loading()}</p>
{:else}
	{#if look.text === 'fixed'}
		<div onfocusout={() => (typedText = null)}>
			<Textarea label={m.canvas_text()} rows={editing.text.length > 60 ? 4 : 2} maxlength={TEXT_MAX} bind:value={() => text, typeText} />
		</div>
	{:else if look.fromData}
		<p class="pt-note">{m.canvas_from_data()}</p>
	{:else if isStuck}
		<p class="pt-note">{m.canvas_not_here()}</p>
	{/if}

	{#if look.picture}<PictureField {editing} />{/if}

	{#if look.link}
		<Input label={m.canvas_link()} inputmode="url" bind:value={() => link, typeLink} error={isLinkWrong ? m.canvas_link_wrong() : undefined} />
	{/if}

	{#if look.style}
		{#if look.bySize}
			<div class="pt-field">
				<span class="pt-label">{m.canvas_screens()}</span>
				<Segmented
					ariaLabel={m.canvas_screens()}
					value={editing.screens}
					options={[
						{ value: 'all', label: m.canvas_screens_all() },
						{ value: 'phone', label: m.canvas_screens_phone() },
					]}
					onchange={(value) => isScreens(value) && (editing.screens = value)}
				/>
			</div>
		{/if}
		{#each editing.differs as id (id)}
			<div class="pt-differs">
				<p>{m.canvas_differs({ what: WHAT[id]() })}</p>
				<Button size="sm" variant="ghost" onclick={() => editing.sameEverywhere(id)}>{m.canvas_same_again()}</Button>
			</div>
		{/each}
		{#if hasText}
			<section class="pt-group">
				<ColourField label={m.canvas_text_colour()} value={editing.valueOf('color')} shown={shownColour('color')} {swatches} onpick={pick('color')} />
				<StepField label={m.canvas_size()} choices={choicesOf('size')} value={editing.valueOf('size')} say={(value) => px(sizeInPx(value))} onpick={pick('size')} />
				<Select
					label={m.canvas_weight()}
					value={editing.valueOf('weight') ?? 'normal'}
					options={[
						{ value: 'normal', label: m.canvas_weight_normal() },
						{ value: 'medium', label: m.canvas_weight_medium() },
						{ value: 'semibold', label: m.canvas_weight_semibold() },
						{ value: 'bold', label: m.canvas_weight_bold() },
					]}
					onchange={pick('weight')}
				/>
				<div class="pt-field">
					<span class="pt-label">{m.canvas_align()}</span>
					<Segmented
						ariaLabel={m.canvas_align()}
						value={editing.valueOf('align') ?? 'left'}
						options={[
							{ value: 'left', label: m.canvas_align_left() },
							{ value: 'center', label: m.canvas_align_center() },
							{ value: 'right', label: m.canvas_align_right() },
						]}
						onchange={pick('align')}
					/>
				</div>
			</section>
		{/if}
		<section class="pt-group">
			{#if !isPicture}
				<ColourField label={m.canvas_background()} value={editing.valueOf('background')} shown={shownColour('background')} {swatches} clearable onpick={pick('background')} />
			{/if}
			<StepField label={m.canvas_corners()} choices={choicesOf('radius')} value={editing.valueOf('radius')} say={(value) => (value === 'full' ? m.canvas_corners_full() : px(cornerInPx(value)))} onpick={pick('radius')} />
			{#if !isPicture}
				<StepField label={m.canvas_inside()} choices={choicesOf('padding')} value={editing.valueOf('padding')} say={(value) => px(spaceInPx(value))} onpick={pick('padding')} />
			{/if}
			{#if holdsParts}
				<StepField label={m.canvas_between()} choices={choicesOf('gap')} value={editing.valueOf('gap')} say={(value) => px(spaceInPx(value))} onpick={pick('gap')} />
			{/if}
			<div class="pt-field">
				<span class="pt-label">{m.canvas_border()}</span>
				<Segmented
					ariaLabel={m.canvas_border()}
					value={editing.valueOf('border') ?? 'none'}
					options={[
						{ value: 'none', label: m.canvas_border_none() },
						{ value: 'thin', label: m.canvas_border_thin() },
						{ value: 'thick', label: m.canvas_border_thick() },
					]}
					onchange={pick('border')}
				/>
			</div>
		</section>
	{/if}

	{#if look.order || look.style}
		<div class="pt-actions">
			{#if look.order}
				<button type="button" disabled={orderLeft.up <= 0} onclick={() => editing.move(-1)}><Icon icon={ArrowUp} size={15} />{m.canvas_up()}</button>
				<button type="button" disabled={orderLeft.down <= 0} onclick={() => editing.move(1)}><Icon icon={ArrowDown} size={15} />{m.canvas_down()}</button>
				<button type="button" onclick={editing.copy}><Icon icon={Copy} size={15} />{m.canvas_copy()}</button>
			{/if}
			{#if look.style}
				<button type="button" onclick={() => editing.hide(!editing.hidden)}><Icon icon={editing.hidden ? Eye : EyeOff} size={15} />{editing.hidden ? m.canvas_show() : m.canvas_hide()}</button>
			{/if}
			{#if look.order}
				<button type="button" class="pt-danger" onclick={editing.remove}><Icon icon={Trash2} size={15} />{m.canvas_remove()}</button>
			{/if}
		</div>
	{/if}

	<Button width="full" onclick={onask}>{m.canvas_ask_koda()}</Button>
{/if}

<style>
	.pt-head {
		display: flex;
		align-items: start;
		justify-content: space-between;
		gap: 8px;
	}

	.pt-head h3 {
		display: -webkit-box;
		min-width: 0;
		margin: 0;
		overflow: hidden;
		color: var(--nv-text);
		font-size: var(--nv-text-title);
		font-weight: 500;
		line-height: 1.45;
		overflow-wrap: anywhere;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.pt-outer {
		display: grid;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
	}

	.pt-note {
		margin: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		line-height: 1.5;
	}

	.pt-group,
	.pt-field {
		display: flex;
		flex-direction: column;
	}

	.pt-group {
		gap: 14px;
		padding-top: 16px;
		border-top: 1px solid var(--nv-border);
	}

	.pt-field {
		gap: 6px;
	}

	.pt-label {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	.pt-differs {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 4px 8px;
	}

	.pt-differs p {
		position: relative;
		margin: 0;
		padding-left: 14px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
	}

	.pt-differs p::before {
		position: absolute;
		top: calc(50% - 3px);
		left: 0;
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		content: '';
	}

	.pt-actions {
		display: flex;
		flex-direction: column;
		padding-top: 8px;
		border-top: 1px solid var(--nv-border);
	}

	.pt-actions button {
		display: flex;
		min-height: 36px;
		align-items: center;
		gap: 10px;
		margin-inline: -8px;
		padding: 0 8px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-control);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
	}

	.pt-actions .pt-danger {
		color: var(--nv-danger);
	}

	.pt-actions button:disabled {
		cursor: default;
		opacity: 0.4;
	}

	.pt-actions button:focus-visible,
	.pt-outer:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -1px;
	}

	@media (hover: hover) {
		.pt-actions button:hover:not(:disabled),
		.pt-outer:hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (pointer: coarse), (max-width: 768px) {
		.pt-actions button,
		.pt-differs :global(.nv-btn) {
			min-height: 44px;
		}

		.pt-outer {
			width: 44px;
			height: 44px;
		}
	}
</style>
