<script lang="ts">
	import { ChevronDown } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type SelectOption = {
		value: string;
		label: string;
	};

	type Props = {
		id?: string;
		name?: string;
		label?: string;
		ariaLabel?: string;
		options: SelectOption[];
		value?: string;
		error?: string;
		disabled?: boolean;
		class?: string;
		onchange?: (value: string) => void;
	};

	let {
		id,
		name,
		label,
		ariaLabel,
		options,
		value = $bindable(''),
		error,
		disabled = false,
		class: className = '',
		onchange,
	}: Props = $props();

	const fallbackId = $props.id();
	const fieldId = $derived(id ?? fallbackId);
	const errorId = $derived(`${fieldId}-err`);
</script>

<div class={`nv-sel-field ${className}`.trim()}>
	{#if label}
		<label class="nv-sel-label" for={fieldId}>{label}</label>
	{/if}
	<div class="nv-sel-wrap">
		<select
			id={fieldId}
			{name}
			{disabled}
			bind:value
			aria-label={ariaLabel}
			aria-invalid={error ? 'true' : undefined}
			aria-describedby={error ? errorId : undefined}
			class="nv-sel"
			onchange={(e) => onchange?.(e.currentTarget.value)}
		>
			{#each options as opt (opt.value)}
				<option value={opt.value}>{opt.label}</option>
			{/each}
		</select>
		<span class="nv-sel-icon" aria-hidden="true">
			<Icon icon={ChevronDown} size={14} />
		</span>
	</div>
	{#if error}
		<span id={errorId} class="nv-sel-error">{error}</span>
	{/if}
</div>

<style>
	.nv-sel-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
		width: 100%;
	}

	.nv-sel-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.nv-sel-wrap {
		position: relative;
		width: 100%;
	}

	.nv-sel {
		width: 100%;
		min-height: 36px;
		padding: 0 34px 0 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 13.5px;
		-webkit-appearance: none;
		appearance: none;
		background-image: none;
		cursor: pointer;
	}

	.nv-sel:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.nv-sel-icon {
		position: absolute;
		top: 50%;
		right: 10px;
		transform: translateY(-50%);
		color: var(--nv-text-3);
		pointer-events: none;
		display: inline-flex;
	}

	.nv-sel-error {
		font-size: 12px;
		color: var(--nv-danger);
	}

	@media (max-width: 768px) {
		.nv-sel {
			min-height: 44px;
			font-size: 16px;
		}
	}
</style>
