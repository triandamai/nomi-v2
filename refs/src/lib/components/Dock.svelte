<script lang="ts">
	import { goto } from '$app/navigation';
	import { Search, SlidersHorizontal, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import FilterWindow from '$refs/components/FilterWindow.svelte';
	import { chosenCategories, withParam, type SearchInput } from '$refs/search-query';
	import type { Matches } from '$server/search';

	type Props = { params: URLSearchParams; input: SearchInput; matches?: Matches; opens?: string };
	let { params, input, matches, opens = '' }: Props = $props();

	const applied = $derived(input.text ?? '');
	let words = $derived(applied);
	let field = $state<HTMLInputElement>();
	let filters = $state<FilterWindow>();

	const chosen = $derived(chosenCategories(input).length + Number(input.textCards));

	function search(event: SubmitEvent) {
		event.preventDefault();
		field?.blur();
		goto(`${opens}${withParam(params, 'q', words.trim())}`, { keepFocus: true });
	}

	function clearWords() {
		words = '';
		if (input.text) goto(withParam(params, 'q', null), { keepFocus: true });
		field?.focus();
	}

	const ownsKeys = (target: EventTarget | null) => target instanceof HTMLElement && Boolean(target.closest('input, textarea, select, dialog, [contenteditable]'));

	function onkeydown(event: KeyboardEvent) {
		if (event.metaKey || event.ctrlKey || event.altKey || ownsKeys(event.target)) return;
		if (event.key === '/') field?.focus();
		else if (event.key.toLowerCase() === 'f') filters?.open();
		else return;
		event.preventDefault();
	}
</script>

<svelte:window {onkeydown} />

<div class="place">
	<div class="dock">
		<form role="search" onsubmit={search} data-nv-search-field>
			<label>
				<Icon icon={Search} size={18} />
				<input
					bind:this={field}
					bind:value={words}
					type="text"
					inputmode="search"
					enterkeyhint="search"
					autocomplete="off"
					maxlength={100}
					placeholder="Search"
					aria-label="Search the library"
					aria-keyshortcuts="/"
				/>
			</label>
			{#if words}<button type="button" class="clear" aria-label="Clear search" onclick={clearWords}><Icon icon={X} size={14} /></button>{/if}
		</form>
		<button type="button" class="filter" class:used={chosen} aria-haspopup="dialog" aria-keyshortcuts="f" onclick={() => filters?.open()}>
			<Icon icon={SlidersHorizontal} size={16} />Filter{#if chosen}<b>{chosen}</b>{/if}
		</button>
	</div>
</div>

<FilterWindow bind:this={filters} {params} {matches} {opens} />

<style>
	.place {
		position: absolute;
		inset: auto 16px calc(20px + env(safe-area-inset-bottom));
		z-index: 10;
		display: flex;
		justify-content: center;
		pointer-events: none;
	}

	.dock {
		display: flex;
		width: min(440px, 100%);
		padding: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-elevated);
		box-shadow:
			0 0 0 1px var(--nv-border),
			var(--nv-shadow-float);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		pointer-events: auto;
		-webkit-tap-highlight-color: transparent;
	}

	form,
	label {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
	}

	form:focus-within {
		box-shadow: none;
		color: var(--nv-text);
	}

	label {
		align-self: stretch;
		gap: 10px;
		padding-inline-start: 16px;
		cursor: text;
	}

	input {
		width: 100%;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 16px;
	}

	input::placeholder {
		color: var(--nv-text-2);
	}

	button {
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		cursor: pointer;
		touch-action: manipulation;
	}

	.clear {
		position: relative;
		display: inline-flex;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		margin-inline-end: 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.clear::after {
		content: '';
		position: absolute;
		inset: -10px;
	}

	.filter {
		display: inline-flex;
		height: 44px;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding-inline: 18px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		user-select: none;
	}

	.used,
	b {
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium);
	}

	@media (hover: hover) and (pointer: fine) {
		.filter:hover {
			background: var(--nv-surface-hover);
		}
	}

	@media (max-width: 640px) {
		.place {
			inset-inline: 12px;
			bottom: calc(12px + env(safe-area-inset-bottom));
		}
	}
</style>
