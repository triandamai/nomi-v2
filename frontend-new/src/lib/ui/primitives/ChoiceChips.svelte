<script lang="ts">
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Choice = { value: string; label: string };

	type Props = {
		name: string;
		label: string;
		options: Choice[];
		value?: string;
		labelVisibility?: 'shown' | 'hidden';
		error?: string;
		class?: string;
		onchange?: (value: string) => void;
	};

	let { name, label, options, value = $bindable(''), labelVisibility = 'shown', error, class: className = '', onchange }: Props = $props();

	const uid = $props.id();
	const errorId = `${uid}-error`;

	function pick(next: string) {
		value = next;
		onchange?.(next);
	}
</script>

<fieldset class={`nv-cc ${className}`.trim()} aria-describedby={error ? errorId : undefined}>
	<legend class="nv-cc-legend" data-visibility={labelVisibility}>{label}</legend>
	<div class="nv-cc-list">
		{#each options as option (option.value)}
			<label class="nv-cc-chip" data-checked={value === option.value}>
				<input class="nv-cc-input" type="radio" {name} value={option.value} checked={value === option.value} onchange={() => pick(option.value)} />
				<span class="nv-cc-check" aria-hidden="true"><Icon icon={Check} size={14} /></span>
				<span>{option.label}</span>
			</label>
		{/each}
	</div>
	{#if error}
		<p id={errorId} class="nv-cc-error" role="alert">{error}</p>
	{/if}
</fieldset>

<style>
	.nv-cc {
		display: grid;
		gap: 10px;
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	.nv-cc-legend {
		margin-bottom: 10px;
		padding: 0;
		color: var(--nv-text);
		font-size: 14px;
		font-weight: 500;
	}

	.nv-cc-legend[data-visibility='hidden'] {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}

	.nv-cc-list {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.nv-cc-chip {
		position: relative;
		display: inline-flex;
		min-height: 40px;
		align-items: center;
		gap: 6px;
		padding-inline: 16px;
		border: 1px solid var(--nv-border-strong);
		border-radius: 999px;
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		user-select: none;
		transition:
			background-color var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			scale var(--nv-dur-fast) ease-out;
	}

	.nv-cc-chip:active {
		scale: 0.96;
	}

	@media (hover: hover) {
		.nv-cc-chip:hover {
			border-color: var(--nv-text-3);
		}
	}

	.nv-cc-chip[data-checked='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		padding-inline-start: 12px;
	}

	.nv-cc-chip:has(.nv-cc-input:focus-visible) {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.nv-cc-input {
		position: absolute;
		inset: 0;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}

	.nv-cc-check {
		display: none;
		flex-shrink: 0;
	}

	.nv-cc-chip[data-checked='true'] .nv-cc-check {
		display: inline-flex;
	}

	.nv-cc-error {
		margin: 0;
		color: var(--nv-danger);
		font-size: 12px;
	}

	@media (pointer: coarse) {
		.nv-cc-chip {
			min-height: 44px;
		}
	}
</style>
