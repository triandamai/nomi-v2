<script lang="ts">
	import { goto } from '$app/navigation';
	import { Search, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import { GROUP_KEYS, GROUPS, type GroupKey } from '$refs/categories';
	import { findCategories, optionsOf } from '$refs/find-categories';
	import { readSearch, toggleCategory, withoutFilters, withParam } from '$refs/search-query';
	import type { Matches } from '$server/search';

	type Props = { params: URLSearchParams; matches?: Matches; opens?: string };
	let { params, matches, opens = '' }: Props = $props();

	let dialog = $state<HTMLDialogElement>();
	let list = $state<HTMLDivElement>();
	let group = $state<GroupKey>('kind');
	let find = $state('');
	let draft = $state.raw(new URLSearchParams());
	let fresh = $state.raw<Matches>();
	let counting: AbortController | undefined;

	const picked = $derived(readSearch(draft));
	const isFinding = $derived(Boolean(find.trim()));
	const options = $derived(isFinding ? findCategories(find) : optionsOf(group));
	const hasPicks = $derived(picked.textCards || GROUP_KEYS.some((name) => picked[name]?.length));

	const fromTheTop = (search: URLSearchParams) => withParam(search, 'page', null);

	export function open() {
		if (!dialog || dialog.open) return;
		counting?.abort();
		draft = new URLSearchParams(params);
		fresh = matches;
		dialog.showModal();
		dialog.querySelector<HTMLElement>('[aria-current="true"]')?.focus();
		if (!matches) change(fromTheTop(draft));
	}

	async function change(link: string) {
		draft = new URLSearchParams(link);
		counting?.abort();
		counting = new AbortController();
		const { signal } = counting;
		try {
			const response = await fetch(`/counts${link}`, { signal });
			fresh = response.ok ? await response.json() : undefined;
		} catch {
			if (!signal.aborted) fresh = undefined;
		}
	}

	function show(name: GroupKey) {
		group = name;
		find = '';
		list?.scrollTo({ top: 0 });
	}

	function apply() {
		dialog?.close();
		const link = fromTheTop(draft);
		if (opens || link !== fromTheTop(params)) goto(`${opens}${link}`, { keepFocus: true });
	}
</script>

<dialog bind:this={dialog} aria-label="Filter designs" onclose={() => (find = '')} onclick={(event) => event.target === dialog && dialog.close()}>
	<div class="window">
		<header>
			<label data-nv-search-field>
				<Icon icon={Search} size={16} />
				<input bind:value={find} type="text" autocomplete="off" maxlength={40} placeholder="Find a filter" aria-label="Find a filter" />
			</label>
			<Button variant="ghost" size="lg" iconOnly ariaLabel="Close" onclick={() => dialog?.close()}><Icon icon={X} size={18} /></Button>
		</header>

		<nav aria-label="Filter groups" data-nv-scroll>
			{#each GROUP_KEYS as name (name)}
				<button type="button" aria-current={!isFinding && group === name} onclick={() => show(name)}>
					{GROUPS[name].label}{#if picked[name]?.length}<b>{picked[name].length}</b>{/if}
				</button>
			{/each}
		</nav>

		<div class="options" bind:this={list} data-nv-scroll>
			{#each options as option (`${option.group}-${option.key}`)}
				{@const checked = picked[option.group]?.includes(option.key) ?? false}
				{@const count = fresh && (fresh.counts[option.group][option.key] ?? 0)}
				<div class="option">
					<Checkbox label={option.label} {checked} disabled={!checked && count === 0} onchange={() => change(toggleCategory(draft, option.group, option.key))} />
					<span aria-hidden="true">{count?.toLocaleString('en')}</span>
				</div>
			{:else}
				<p>No filter has that name.</p>
			{/each}
			{#if group === 'kind' && !isFinding}
				<div class="option">
					<Checkbox label="Notes without a picture" checked={picked.textCards} onchange={(on) => change(withParam(draft, 'cards', on ? '1' : null))} />
				</div>
			{/if}
		</div>

		<footer>
			<Button variant="ghost" size="lg" disabled={!hasPicks} onclick={() => change(withoutFilters(draft))}>Clear</Button>
			<Button variant="primary" size="lg" disabled={fresh?.total === 0} onclick={apply}>Show {fresh?.total.toLocaleString('en') ?? 'designs'}</Button>
		</footer>
	</div>
</dialog>

<style>
	dialog {
		width: min(640px, calc(100vw - 32px));
		max-width: none;
		height: min(520px, calc(100dvh - 64px));
		max-height: none;
		margin: auto;
		padding: 0;
		overflow: hidden;
		border: 0;
		border-radius: 20px;
		background: var(--nv-elevated);
		box-shadow:
			0 0 0 1px var(--nv-border),
			var(--nv-shadow-float);
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
	}

	dialog::backdrop {
		background: rgb(0 0 0 / 0.6);
	}

	.window {
		display: grid;
		height: 100%;
		grid-template:
			'header header' auto
			'groups options' minmax(0, 1fr)
			'footer footer' auto / 176px minmax(0, 1fr);
	}

	header {
		display: flex;
		grid-area: header;
		align-items: center;
		padding: 6px 6px 6px 20px;
		border-bottom: 1px solid var(--nv-border);
	}

	label {
		display: flex;
		min-width: 0;
		min-height: 44px;
		flex: 1;
		align-items: center;
		gap: 12px;
		cursor: text;
	}

	label:focus-within {
		box-shadow: none;
		color: var(--nv-text);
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

	nav {
		display: flex;
		grid-area: groups;
		flex-direction: column;
		gap: 2px;
		overflow: auto;
		padding: 8px;
		border-inline-end: 1px solid var(--nv-border);
	}

	nav button {
		display: flex;
		min-height: 40px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-inline: 12px;
		border: 0;
		border-radius: 12px;
		background: transparent;
		color: inherit;
		font: inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
	}

	nav button:focus-visible {
		outline-offset: -2px;
	}

	nav button[aria-current='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	b {
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium);
	}

	.options {
		grid-area: options;
		overflow-y: auto;
		padding: 8px 20px;
	}

	.option {
		display: flex;
		align-items: center;
		gap: 12px;
		font-variant-numeric: tabular-nums;
	}

	.option :global(label) {
		min-height: 40px;
		flex: 1;
	}

	footer {
		display: flex;
		grid-area: footer;
		justify-content: flex-end;
		gap: 8px;
		padding: 12px;
		border-top: 1px solid var(--nv-border);
		font-variant-numeric: tabular-nums;
	}

	@media (hover: hover) and (pointer: fine) {
		nav button:hover {
			color: var(--nv-text);
		}
	}

	@media (prefers-reduced-motion: no-preference) {
		dialog[open] {
			transition:
				opacity var(--nv-dur-base) var(--nv-ease-out),
				translate var(--nv-dur-base) var(--nv-ease-out);

			@starting-style {
				opacity: 0;
				translate: 0 8px;
			}
		}
	}

	@media (max-width: 640px) {
		dialog {
			width: 100%;
			height: min(620px, 84dvh);
			margin: auto 0 0;
			border-radius: 20px 20px 0 0;
		}

		.window {
			grid-template:
				'header' auto
				'groups' auto
				'options' minmax(0, 1fr)
				'footer' auto / minmax(0, 1fr);
		}

		nav {
			flex-direction: row;
			border-inline-end: 0;
			border-bottom: 1px solid var(--nv-border);
			scrollbar-width: none;
		}

		nav button,
		.option :global(label) {
			min-height: 44px;
		}

		footer {
			padding-bottom: calc(12px + env(safe-area-inset-bottom));
		}

		footer > :global(:last-child) {
			flex: 1;
		}
	}
</style>
