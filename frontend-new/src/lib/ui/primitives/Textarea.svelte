<script lang="ts">
	type Props = {
		id?: string;
		name?: string;
		label?: string;
		value?: string;
		placeholder?: string;
		rows?: number;
		maxlength?: number;
		error?: string;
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
		rows = 3,
		maxlength,
		error,
		disabled = false,
		class: className = '',
		oninput,
	}: Props = $props();

	const fallbackId = $props.id();
	const fieldId = $derived(id ?? fallbackId);
	const errorId = $derived(`${fieldId}-err`);
</script>

<div class={`nv-ta-field ${className}`.trim()}>
	{#if label}
		<label class="nv-ta-label" for={fieldId}>{label}</label>
	{/if}
	<textarea
		id={fieldId}
		{name}
		{rows}
		{maxlength}
		{placeholder}
		{disabled}
		bind:value
		aria-invalid={error ? 'true' : undefined}
		aria-describedby={error ? errorId : undefined}
		class="nv-ta"
		data-invalid={error ? 'true' : undefined}
		oninput={(e) => oninput?.(e.currentTarget.value)}
	></textarea>
	{#if error}
		<span id={errorId} class="nv-ta-error">{error}</span>
	{/if}
</div>

<style>
	.nv-ta-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
		width: 100%;
	}

	.nv-ta-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.nv-ta {
		width: 100%;
		padding: 10px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 14px;
		line-height: 1.5;
		resize: vertical;
		transition: border-color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.nv-ta::placeholder {
		color: var(--nv-text-3);
	}

	.nv-ta:focus-visible {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.nv-ta[data-invalid='true'] {
		border-color: var(--nv-danger);
	}

	.nv-ta:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.nv-ta-error {
		font-size: 12px;
		color: var(--nv-danger);
	}

	@media (max-width: 768px) {
		.nv-ta {
			font-size: 16px;
		}
	}
</style>
