<script lang="ts">
	import { Check } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type Props = {
		checked?: boolean;
		label: string;
		disabled?: boolean;
		class?: string;
		onchange?: (checked: boolean) => void;
	};

	let {
		checked = $bindable(false),
		label,
		disabled = false,
		class: className = '',
		onchange,
	}: Props = $props();

	const inputId = $props.id();
</script>

<label class={`nv-check-row ${className}`.trim()} for={inputId} data-disabled={disabled ? 'true' : undefined}>
	<span class="nv-check-box" data-checked={checked}>
		<input
			id={inputId}
			type="checkbox"
			{disabled}
			bind:checked
			class="nv-check-native"
			onchange={(e) => onchange?.(e.currentTarget.checked)}
		/>
		{#if checked}
			<Icon icon={Check} size={12} />
		{/if}
	</span>
	<span class="nv-check-label">{label}</span>
</label>

<style>
	.nv-check-row {
		display: inline-flex;
		min-height: 32px;
		align-items: center;
		gap: 9px;
		cursor: pointer;
		color: var(--nv-text);
		font-size: 13.5px;
		user-select: none;
		-webkit-tap-highlight-color: transparent;
	}

	.nv-check-row[data-disabled='true'] {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.nv-check-box {
		position: relative;
		display: inline-flex;
		width: 18px;
		height: 18px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 5px;
		border: 1.5px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-accent-ink);
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.nv-check-box[data-checked='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.nv-check-native {
		position: absolute;
		inset: -11px;
		margin: 0;
		opacity: 0;
		cursor: inherit;
	}

	.nv-check-box:has(.nv-check-native:focus-visible) {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.nv-check-label {
		line-height: 1.4;
	}

	@media (max-width: 768px) {
		.nv-check-row {
			min-height: 44px;
		}
	}
</style>
