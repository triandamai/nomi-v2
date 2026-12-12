<script lang="ts">
	import { Search, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	export type CommandItem = {
		id: string;
		group: string;
		label: string;
		meta?: string;
	};

	type Props = {
		open?: boolean;
		items: CommandItem[];
		placeholder?: string;
		inline?: boolean;
		onselect?: (item: CommandItem) => void;
	};

	let {
		open = $bindable(false),
		items,
		placeholder = 'Jump to a component, crew, or page…',
		inline = false,
		onselect,
	}: Props = $props();

	let query = $state('');

	const grouped = $derived.by(() => {
		const q = query.trim().toLowerCase();
		const filtered = q
			? items.filter(
					(i) =>
						i.label.toLowerCase().includes(q) ||
						i.group.toLowerCase().includes(q) ||
						(i.meta ?? '').toLowerCase().includes(q),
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

	function onkeydown(event: KeyboardEvent) {
		if (!inline && open && event.key === 'Escape') {
			event.preventDefault();
			open = false;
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
	<div class="cp-panel" role="dialog" aria-modal={!inline} aria-label="Quick search">
		<div class="cp-head" data-nv-search-field>
			<Icon icon={Search} size={15} />
			<input
				bind:value={query}
				type="search"
				{placeholder}
				aria-label="Quick search"
				class="cp-input"
			/>
			{#if !inline}
				<button type="button" class="cp-x" aria-label="Close search" onclick={() => (open = false)}>
					<Icon icon={X} size={15} />
				</button>
			{/if}
		</div>
		<div class="cp-body" data-nv-scroll>
			{#each grouped as [group, list] (group)}
				<div class="cp-group">
					<span class="cp-group-label">{group}</span>
					{#each list as item (item.id)}
						<button type="button" class="cp-row" onclick={() => pick(item)}>
							<span class="cp-label">{item.label}</span>
							{#if item.meta}
								<span class="cp-meta">{item.meta}</span>
							{/if}
						</button>
					{/each}
				</div>
			{:else}
				<span class="cp-empty">No matching results</span>
			{/each}
		</div>
	</div>
{/snippet}

{#if inline}
	{@render box()}
{:else if open}
	<div class="cp-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (open = false)}>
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
		background: oklch(0 0 0 / 0.56);
		backdrop-filter: blur(6px);
	}

	.cp-panel {
		display: flex;
		width: 100%;
		max-width: 520px;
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
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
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
		max-height: 360px;
		flex-direction: column;
		gap: 10px;
		overflow-y: auto;
		padding: 10px;
	}

	.cp-group {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.cp-group-label {
		padding: 2px 8px 4px;
		font-size: 11px;
		font-weight: 600;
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

	.cp-label {
		font-weight: 500;
	}

	.cp-meta {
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
