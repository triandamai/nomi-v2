<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Saved = { text: string; detail: string | null };
	type Props = {
		text: string;
		detail?: string | null;
		label: string;
		detailLabel?: string;
		max?: number;
		tone?: 'title' | 'item' | 'text';
		editable?: boolean;
		changed?: boolean;
		editing?: boolean;
		onsave?: (saved: Saved) => void;
		onremove?: () => void;
		oncancel?: () => void;
	};
	let { text, detail = null, label, detailLabel, max = 300, tone = 'text', editable = false, changed = false, editing = false, onsave, onremove, oncancel }: Props = $props();

	let open = $derived(editing);
	let typed = $state('');
	let typedDetail = $state('');
	let row = $state<HTMLButtonElement>();

	function edit() {
		typed = text;
		typedDetail = detail ?? '';
		open = true;
	}

	function close() {
		open = false;
		oncancel?.();
		requestAnimationFrame(() => row?.focus({ preventScroll: true }));
	}

	function save() {
		const next = { text: typed.trim(), detail: typedDetail.trim() || null };
		if (!next.text) return onremove ? onremove() : close();
		const same = next.text === text && next.detail === (detail ?? null);
		close();
		if (!same) onsave?.(next);
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			close();
		} else if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
			event.preventDefault();
			save();
		}
	}

	function grow(node: HTMLTextAreaElement) {
		const fit = () => {
			node.style.height = 'auto';
			node.style.height = `${node.scrollHeight}px`;
		};
		fit();
		node.addEventListener('input', fit);
		return { destroy: () => node.removeEventListener('input', fit) };
	}

	function ready(node: HTMLTextAreaElement) {
		node.focus();
		node.setSelectionRange(node.value.length, node.value.length);
	}
</script>

{#snippet words()}
	<span class="pl-words" data-tone={tone}>
		<span class="pl-text">{text}</span>
		{#if detail}<span class="pl-detail">{detail}</span>{/if}
	</span>
	{#if changed}<span class="pl-changed">{m.planpage_changed()}</span>{/if}
{/snippet}

{#if open}
	<form
		class="pl-edit"
		onsubmit={(event) => {
			event.preventDefault();
			save();
		}}
	>
		<textarea bind:value={typed} rows="1" maxlength={max} aria-label={label} enterkeyhint="done" class="pl-field" {onkeydown} use:grow use:ready></textarea>
		{#if detailLabel}
			<textarea bind:value={typedDetail} rows="1" maxlength={300} aria-label={detailLabel} placeholder={detailLabel} enterkeyhint="done" class="pl-field" {onkeydown} use:grow></textarea>
		{/if}
		<div class="pl-actions">
			{#if onremove}<Button variant="ghost" size="sm" onclick={onremove}>{m.planpage_remove()}</Button>{/if}
			<span class="pl-gap"></span>
			<Button variant="ghost" size="sm" onclick={close}>{m.action_cancel()}</Button>
			<Button type="submit" variant="secondary" size="sm">{m.planpage_save()}</Button>
		</div>
	</form>
{:else if editable}
	<button bind:this={row} type="button" class="pl-row" data-line aria-label={m.planpage_change({ line: text })} onclick={edit}>{@render words()}</button>
{:else}
	<div class="pl-row pl-still">{@render words()}</div>
{/if}

<style>
	.pl-row {
		display: flex;
		width: calc(100% + 20px);
		min-height: 36px;
		align-items: baseline;
		gap: 12px;
		margin-inline: -10px;
		padding: 7px 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		text-align: start;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease;
	}

	button.pl-row {
		cursor: text;
	}

	.pl-still {
		min-height: 0;
		padding-block: 4px;
	}

	.pl-words {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
		overflow-wrap: anywhere;
	}

	.pl-text {
		font-size: 14px;
		line-height: 1.5;
		text-wrap: pretty;
	}

	.pl-words[data-tone='item'] .pl-text {
		font-weight: 500;
	}

	.pl-words[data-tone='title'] .pl-text {
		font-size: 18px;
		font-weight: 500;
		line-height: 1.35;
		letter-spacing: -0.01em;
		text-wrap: balance;
	}

	.pl-detail {
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.pl-changed {
		flex-shrink: 0;
		font-size: 12px;
		color: var(--nv-accent-text);
	}

	.pl-edit {
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin-block: 4px;
	}

	.pl-field {
		width: 100%;
		min-height: 40px;
		resize: none;
		overflow: hidden;
		padding: 9px 12px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-bg);
		color: var(--nv-text);
		font: inherit;
		font-size: 14px;
		line-height: 1.5;
	}

	.pl-field:focus-visible {
		border-color: var(--nv-accent);
		outline: 2px solid color-mix(in oklab, var(--nv-accent) 28%, transparent);
		outline-offset: 0;
	}

	.pl-field::placeholder {
		color: var(--nv-text-3);
	}

	.pl-actions {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.pl-gap {
		flex: 1;
	}

	@media (hover: hover) and (pointer: fine) {
		button.pl-row:hover {
			background: var(--nv-surface-2);
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		button.pl-row {
			min-height: 44px;
			padding-block: 11px;
		}

		.pl-field {
			min-height: 44px;
			font-size: 16px;
		}
	}
</style>
