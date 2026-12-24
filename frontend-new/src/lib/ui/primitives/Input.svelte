<script lang="ts">
	type Props = {
		id?: string;
		name?: string;
		label?: string;
		value?: string;
		placeholder?: string;
		type?: 'text' | 'search' | 'email' | 'password' | 'date' | 'time';
		inputmode?: 'text' | 'search' | 'email' | 'numeric' | 'url';
		autocomplete?: HTMLInputElement['autocomplete'];
		size?: 'sm' | 'md';
		error?: string;
		helper?: string;
		required?: boolean;
		maxlength?: number;
		enterkeyhint?: 'enter' | 'done' | 'go' | 'next' | 'send';
		disabled?: boolean;
		class?: string;
		oninput?: (value: string) => void;
	};

	let {
		id,
		name,
		label,
		value = $bindable(''),
		placeholder = '',
		type = 'text',
		inputmode,
		autocomplete,
		size = 'md',
		error,
		helper,
		required = false,
		maxlength,
		enterkeyhint,
		disabled = false,
		class: className = '',
		oninput,
	}: Props = $props();

	const fallbackId = $props.id();
	const fieldId = $derived(id ?? fallbackId);
	const errorId = $derived(`${fieldId}-err`);
	const helperId = $derived(`${fieldId}-help`);
	const describedBy = $derived([helper ? helperId : '', error ? errorId : ''].filter(Boolean).join(' ') || undefined);
</script>

<div class={`nv-field ${className}`.trim()}>
	{#if label}
		<label class="nv-label" for={fieldId}>{label}</label>
	{/if}
	<input
		id={fieldId}
		{name}
		{type}
		{inputmode}
		{autocomplete}
		{placeholder}
		{disabled}
		{required}
		{maxlength}
		{enterkeyhint}
		bind:value
		aria-invalid={error ? 'true' : undefined}
		aria-describedby={describedBy}
		class="nv-input"
		data-size={size}
		data-invalid={error ? 'true' : undefined}
		oninput={(e) => oninput?.(e.currentTarget.value)}
	/>
	{#if helper}
		<span id={helperId} class="nv-helper">{helper}</span>
	{/if}
	{#if error}
		<span id={errorId} class="nv-error">{error}</span>
	{/if}
</div>

<style>
	.nv-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
		width: 100%;
	}

	.nv-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.nv-input {
		width: 100%;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-input-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		transition: border-color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.nv-input[data-size='sm'] {
		min-height: 32px;
		padding-inline: 10px;
		font-size: 12.5px;
	}

	.nv-input[data-size='md'] {
		min-height: 36px;
		padding-inline: 12px;
		font-size: 13.5px;
	}

	.nv-input::placeholder {
		color: var(--nv-text-3);
	}

	.nv-input:focus-visible {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.nv-input[data-invalid='true'] {
		border-color: var(--nv-danger);
	}

	.nv-input:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.nv-helper {
		font-size: 12px;
		color: var(--nv-text-3);
		text-wrap: pretty;
	}

	.nv-error {
		font-size: 12px;
		color: var(--nv-danger);
	}

	@media (max-width: 768px) {
		.nv-input[data-size='sm'],
		.nv-input[data-size='md'] {
			min-height: 44px;
			font-size: 16px;
		}
	}
</style>
