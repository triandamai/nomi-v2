<script lang="ts">
	import '$lib/ui/scrim.css';
	import { tick } from 'svelte';
	import { Search, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Skeleton from '../primitives/Skeleton.svelte';

	export type CommandItem = {
		id: string;
		group: string;
		label: string;
		snippet?: string;
		meta?: string;
		href?: string;
	};

	type Props = {
		open?: boolean;
		query?: string;
		items: CommandItem[];
		placeholder?: string;
		dialogLabel?: string;
		inputLabel?: string;
		closeLabel?: string;
		emptyLabel?: string;
		loading?: boolean;
		loadingLabel?: string;
		error?: string | null;
		retryLabel?: string;
		filterLocally?: boolean;
		inline?: boolean;
		onquery?: (value: string) => void;
		onretry?: () => void;
		onselect?: (item: CommandItem) => void;
	};

	let {
		open = $bindable(false),
		query = $bindable(''),
		items,
		placeholder = 'Jump to a component, crew, or page…',
		dialogLabel = 'Quick search',
		inputLabel,
		closeLabel = 'Close search',
		emptyLabel = 'No matching results',
		loading = false,
		loadingLabel = 'Searching…',
		error = null,
		retryLabel = 'Try again',
		filterLocally = true,
		inline = false,
		onquery,
		onretry,
		onselect,
	}: Props = $props();

	let inputEl = $state<HTMLInputElement>();
	let panelEl = $state<HTMLDivElement>();
	let previousFocus: HTMLElement | null = null;

	const grouped = $derived.by(() => {
		const q = query.trim().toLowerCase();
		const filtered =
			filterLocally && q
				? items.filter(
						(i) =>
							i.label.toLowerCase().includes(q) ||
							i.group.toLowerCase().includes(q) ||
							(i.meta ?? '').toLowerCase().includes(q) ||
							(i.snippet ?? '').toLowerCase().includes(q),
					)
				: items;
		const map = new Map<string, CommandItem[]>();
		for (const item of filtered) {
			const bucket = map.get(item.group) ?? [];
			bucket.push(item);
			map.set(item.group, bucket);
		}
		return [...map.entries()];
	});

	$effect(() => {
		if (inline) return;
		if (open) {
			previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
			void tick().then(() => {
				inputEl?.focus();
				inputEl?.select();
			});
			return;
		}
		if (previousFocus && previousFocus.isConnected) {
			previousFocus.focus();
		}
		previousFocus = null;
	});

	function close() {
		open = false;
	}

	function onkeydown(event: KeyboardEvent) {
		if (!inline && open && event.key === 'Escape') {
			event.preventDefault();
			close();
		}
	}

	function moveFocus(event: KeyboardEvent) {
		if (event.key === 'Enter' && document.activeElement === inputEl) {
			const first = grouped[0]?.[1]?.[0];
			if (first) {
				event.preventDefault();
				pick(first);
			}
			return;
		}
		if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
		const rows = [...(panelEl?.querySelectorAll<HTMLButtonElement>('.cp-row') ?? [])];
		if (rows.length === 0) return;
		event.preventDefault();
		event.stopPropagation();
		const at = rows.indexOf(document.activeElement as HTMLButtonElement);
		if (event.key === 'ArrowDown') {
			const next = at < 0 ? 0 : Math.min(at + 1, rows.length - 1);
			rows[next].focus();
			rows[next].scrollIntoView({ block: 'nearest' });
		} else {
			const prev = at - 1;
			if (prev < 0) {
				inputEl?.focus();
			} else {
				rows[prev].focus();
				rows[prev].scrollIntoView({ block: 'nearest' });
			}
		}
	}

	function pick(item: CommandItem) {
		onselect?.(item);
		if (!inline) {
			open = false;
			query = '';
		}
	}
</script>

<svelte:window {onkeydown} />

{#snippet box()}
	<div bind:this={panelEl} class="cp-panel" role="dialog" aria-modal={!inline} aria-label={dialogLabel}>
		<div class="cp-head" data-nv-search-field>
			<Icon icon={Search} size={15} />
			<input
				bind:this={inputEl}
				bind:value={query}
				type="search"
				{placeholder}
				aria-label={inputLabel ?? dialogLabel}
				class="cp-input"
				oninput={() => onquery?.(query)}
				onkeydown={moveFocus}
			/>
			{#if !inline}
				<button type="button" class="cp-x" aria-label={closeLabel} onclick={close}>
					<Icon icon={X} size={15} />
				</button>
			{/if}
		</div>
		<div class="cp-body" data-nv-scroll onkeydown={moveFocus} role="presentation">
			{#if loading}
				<div class="cp-loading" role="status" aria-busy="true">
					<span class="cp-status-text">{loadingLabel}</span>
					<Skeleton shape="line" width="76%" height="12px" />
					<Skeleton shape="line" width="58%" height="12px" />
				</div>
			{:else if error}
				<div class="cp-error" role="alert">
					<span>{error}</span>
					{#if onretry}
						<button type="button" class="cp-retry" onclick={onretry}>{retryLabel}</button>
					{/if}
				</div>
			{:else if grouped.length > 0}
				{#each grouped as [group, list] (group)}
					<div class="cp-group">
						<span class="cp-group-label">{group}</span>
						{#each list as item (item.id)}
							<button type="button" class="cp-row" onclick={() => pick(item)}>
								<span class="cp-label-wrap">
									<span class="cp-label">{item.label}</span>
									{#if item.snippet}
										<span class="cp-snippet"> · {item.snippet}</span>
									{/if}
								</span>
								{#if item.meta}
									<span class="cp-meta">{item.meta}</span>
								{/if}
							</button>
						{/each}
					</div>
				{/each}
			{:else}
				<span class="cp-empty" role="status">{emptyLabel}</span>
			{/if}
		</div>
	</div>
{/snippet}

{#if inline}
	{@render box()}
{:else if open}
	<div class="cp-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && close()}>
		{@render box()}
	</div>
{/if}

<style>
	.cp-backdrop {
		position: fixed;
		inset: 0;
		z-index: 85;
		display: flex;
		align-items: flex-start;
		justify-content: center;
		padding: 12vh 16px 20px;
		background: var(--nv-scrim);
	}

	.cp-panel {
		display: flex;
		width: 100%;
		max-width: 540px;
		flex-direction: column;
		overflow: hidden;
		border-radius: 16px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
	}

	.cp-head {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text-3);
	}

	.cp-input {
		flex: 1;
		min-width: 0;
		min-height: 30px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
	}

	.cp-input::-webkit-search-cancel-button {
		display: none;
	}

	.cp-x {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.cp-body {
		display: flex;
		max-height: 380px;
		flex-direction: column;
		gap: 10px;
		overflow-y: auto;
		padding: 10px;
	}

	.cp-loading {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px;
	}

	.cp-status-text {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.cp-error {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px;
		border-radius: 10px;
		background: var(--nv-danger-soft);
		color: var(--nv-text);
		font-size: 13px;
	}

	.cp-retry {
		flex-shrink: 0;
		padding: 5px 10px;
		border-radius: 8px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.cp-group {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.cp-group-label {
		padding: 2px 8px 4px;
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.cp-row {
		display: flex;
		min-height: 36px;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		width: 100%;
		padding: 0 10px;
		border-radius: 9px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		text-align: start;
		cursor: pointer;
	}

	@media (hover: hover) {
		.cp-row:hover {
			background: var(--nv-surface-hover);
		}
	}

	.cp-row:focus-visible {
		background: var(--nv-surface-hover);
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.cp-label-wrap {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cp-label {
		font-weight: 500;
	}

	.cp-snippet {
		color: var(--nv-text-3);
		font-weight: 400;
	}

	.cp-meta {
		flex-shrink: 0;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.cp-empty {
		padding: 18px 10px;
		text-align: center;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	@media (max-width: 640px) {
		.cp-backdrop {
			align-items: flex-end;
			padding: 0;
		}

		.cp-panel {
			max-width: 100%;
			border-radius: 20px 20px 0 0;
			padding-bottom: max(12px, env(safe-area-inset-bottom, 0px));
		}

		.cp-input {
			font-size: 16px;
		}

		.cp-row {
			min-height: 44px;
		}
	}
</style>
