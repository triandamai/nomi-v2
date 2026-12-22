<script lang="ts">
	import type { Snippet } from 'svelte';

	export type TabOption = {
		value: string;
		label: string;
		disabled?: boolean;
	};

	type Props = {
		options: readonly TabOption[];
		value: string;
		ariaLabel: string;
		onchange?: (value: string) => void;
		trailing?: Snippet;
		class?: string;
	};

	let {
		options,
		value = $bindable(),
		ariaLabel,
		onchange,
		trailing,
		class: className = '',
	}: Props = $props();

	let tabEls = $state<HTMLButtonElement[]>([]);

	function select(next: string) {
		value = next;
		onchange?.(next);
	}

	function handleKeyDown(event: KeyboardEvent, index: number) {
		const enabledIndices = options
			.map((opt, idx) => (opt.disabled ? -1 : idx))
			.filter((idx) => idx >= 0);
		if (enabledIndices.length <= 1) return;

		const currentPos = enabledIndices.indexOf(index);
		let targetIdx: number | null = null;

		if (event.key === 'ArrowRight') {
			targetIdx = enabledIndices[(currentPos + 1) % enabledIndices.length];
		} else if (event.key === 'ArrowLeft') {
			targetIdx = enabledIndices[(currentPos - 1 + enabledIndices.length) % enabledIndices.length];
		} else if (event.key === 'Home') {
			targetIdx = enabledIndices[0];
		} else if (event.key === 'End') {
			targetIdx = enabledIndices[enabledIndices.length - 1];
		}

		if (targetIdx === null) return;
		event.preventDefault();
		select(options[targetIdx].value);
		tabEls[targetIdx]?.focus();
	}
</script>

<div class={`nv-tabs-bar ${className}`.trim()}>
	<div class="nv-tabs" role="tablist" aria-label={ariaLabel}>
		{#each options as opt, idx (opt.value)}
			{@const active = value === opt.value}
			<button
				bind:this={tabEls[idx]}
				type="button"
				role="tab"
				class="nv-tab"
				disabled={opt.disabled}
				aria-selected={active}
				tabindex={active ? 0 : -1}
				data-active={active ? 'true' : undefined}
				onclick={() => select(opt.value)}
				onkeydown={(event) => handleKeyDown(event, idx)}
			>
				{opt.label}
			</button>
		{/each}
	</div>
	{#if trailing}
		<div class="nv-tabs-trailing">
			{@render trailing()}
		</div>
	{/if}
</div>

<style>
	.nv-tabs-bar {
		display: flex;
		align-items: flex-end;
		justify-content: space-between;
		gap: 16px;
		width: 100%;
		border-block-end: 1px solid var(--nv-border);
	}

	.nv-tabs {
		display: flex;
		align-items: center;
		gap: 20px;
		min-width: 0;
		flex: 1;
		overflow-x: auto;
		scrollbar-width: none;
		margin-block-end: -1px;
	}

	.nv-tabs::-webkit-scrollbar {
		display: none;
	}

	.nv-tab {
		flex: 0 0 auto;
		padding: 12px 0;
		border: 0;
		border-block-end: 2px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-family: var(--nv-font-sans);
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-regular, 400);
		line-height: 1.4;
		white-space: nowrap;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition:
			color var(--nv-dur-fast) var(--nv-ease-out),
			border-color var(--nv-dur-fast) var(--nv-ease-out);
	}

	@media (hover: hover) and (pointer: fine) {
		.nv-tab:hover:not(:disabled) {
			color: var(--nv-text);
		}
	}

	.nv-tab[data-active='true'] {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		border-block-end-color: var(--nv-text);
	}

	.nv-tab:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.nv-tab:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
		border-radius: var(--nv-r-xs);
	}

	.nv-tabs-trailing {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
		padding-block-end: 8px;
	}

	@media (max-width: 640px) {
		.nv-tab {
			min-height: 44px;
			padding-block: 10px;
		}
	}
</style>
