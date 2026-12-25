<script lang="ts" generics="Value extends string">
	import { Check } from '@lucide/svelte';
	import type { Snippet } from 'svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Popover from '../primitives/Popover.svelte';

	type Choice = { value: Value; title: string; detail?: string; keys?: string };
	type Props = {
		ariaLabel: string;
		choices: Choice[];
		value?: Value;
		align?: 'start' | 'end';
		side?: 'top' | 'bottom';
		compact?: boolean;
		disabled?: boolean;
		trigger: Snippet;
		onpick: (value: Value) => void;
	};
	let { ariaLabel, choices, value, align = 'start', side = 'top', compact = false, disabled = false, trigger, onpick }: Props = $props();

	const id = $props.id();
	let open = $state(false);
	let button = $state<HTMLButtonElement>();
	let menu = $state<HTMLDivElement>();

	$effect(() => {
		if (!open) return;
		const stops = [...(menu?.querySelectorAll<HTMLElement>('[data-choice]') ?? [])];
		(stops.find((one) => one.getAttribute('aria-checked') === 'true') ?? stops[0])?.focus({ preventScroll: true });
	});

	function close() {
		open = false;
		button?.focus({ preventScroll: true });
	}

	function pick(next: Value) {
		close();
		onpick(next);
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			return close();
		}
		if (event.key === 'Tab') return void (open = false);
		const stops = [...(menu?.querySelectorAll<HTMLElement>('[data-choice]') ?? [])];
		const at = stops.indexOf(document.activeElement as HTMLElement);
		const next = event.key === 'ArrowDown' ? at + 1 : event.key === 'ArrowUp' ? at - 1 : event.key === 'Home' ? 0 : event.key === 'End' ? stops.length - 1 : null;
		if (next === null) return;
		event.preventDefault();
		stops[(next + stops.length) % stops.length]?.focus();
	}
</script>

{#snippet opener()}
	<button
		bind:this={button}
		type="button"
		class="chm-trigger"
		data-compact={compact ? 'true' : undefined}
		aria-label={ariaLabel}
		aria-haspopup="menu"
		aria-expanded={open}
		{disabled}
		onclick={() => (open = !open)}
	>
		{@render trigger()}
	</button>
{/snippet}

{#snippet list()}
	<div bind:this={menu} class="chm-list" role="menu" aria-label={ariaLabel} tabindex="-1" {onkeydown}>
		{#each choices as choice, index (choice.value)}
			<button
				type="button"
				role={value === undefined ? 'menuitem' : 'menuitemradio'}
				aria-checked={value === undefined ? undefined : value === choice.value}
				aria-label={choice.title}
				aria-describedby={choice.detail ? `${id}-${index}` : undefined}
				data-choice={choice.value}
				class="chm-row"
				onclick={() => pick(choice.value)}
			>
				<span class="chm-copy">
					<span class="chm-title">{choice.title}</span>
					{#if choice.detail}<span id="{id}-{index}" class="chm-detail">{choice.detail}</span>{/if}
				</span>
				{#if choice.keys}<kbd class="chm-keys">{choice.keys}</kbd>{/if}
				{#if value !== undefined}
					<span class="chm-check" aria-hidden="true">{#if value === choice.value}<Icon icon={Check} size={14} />{/if}</span>
				{/if}
			</button>
		{/each}
	</div>
{/snippet}

<Popover bind:open {align} {side} {ariaLabel} trigger={opener} content={list} />

<style>
	.chm-trigger {
		position: relative;
		display: inline-flex;
		min-height: 28px;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
		padding: 0 6px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font: inherit;
		font-size: 12px;
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.chm-trigger[data-compact='true'] {
		width: 24px;
		justify-content: center;
		padding: 0;
	}

	.chm-trigger::after {
		position: absolute;
		inset: -8px 0;
		content: '';
	}

	.chm-trigger:disabled {
		cursor: default;
		opacity: 0.45;
	}

	.chm-trigger:not(:disabled):active {
		transform: scale(0.97);
	}

	.chm-trigger[aria-expanded='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.chm-trigger:not(:disabled):hover,
		.chm-row:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.chm-list {
		display: flex;
		width: 100%;
		min-width: 264px;
		flex-direction: column;
		gap: 2px;
		outline: none;
	}

	.chm-row {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: center;
		gap: 12px;
		padding: 8px 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
	}

	.chm-row:focus-visible {
		background: var(--nv-surface-2);
	}

	.chm-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.chm-title {
		font-size: 14px;
		font-weight: 500;
		line-height: 1.35;
	}

	.chm-detail {
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.chm-keys {
		flex-shrink: 0;
		font: inherit;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.chm-check {
		display: inline-flex;
		width: 14px;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	@media (pointer: coarse) {
		.chm-keys {
			display: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.chm-trigger {
			transition: none;
		}
	}
</style>
