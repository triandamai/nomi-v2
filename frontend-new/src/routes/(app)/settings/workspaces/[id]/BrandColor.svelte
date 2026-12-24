<script lang="ts">
	import { m } from '$lib/paraglide/messages';
	import { normalizeHex, validateHex } from './brandKits';

	let { label, value = $bindable() }: { label: string; value: string } = $props();

	const solid = $derived(validateHex(value));
</script>

<div class="bc">
	<label class="bc-swatch" style:background={solid}>
		<input type="color" aria-label={label} value={solid ?? '#000000'} oninput={(event) => (value = normalizeHex(event.currentTarget.value))} />
	</label>
	<div class="bc-text">
		<span>{label}</span>
		<input
			aria-label={m.brand_kit_hex({ color: label })}
			aria-invalid={solid ? undefined : 'true'}
			autocomplete="off"
			spellcheck="false"
			maxlength={7}
			bind:value
			onblur={() => (value = normalizeHex(value))}
		/>
	</div>
</div>

<style>
	.bc {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 10px;
	}

	.bc-swatch {
		position: relative;
		width: 40px;
		height: 40px;
		flex-shrink: 0;
		overflow: hidden;
		border-radius: 50%;
		background: var(--nv-surface-2);
		box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--nv-text) 18%, transparent);
		cursor: pointer;
	}

	.bc-swatch:focus-within {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.bc-swatch input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		opacity: 0;
		cursor: pointer;
	}

	.bc-text {
		display: flex;
		min-width: 0;
		flex-direction: column;
	}

	.bc-text span {
		font-size: 13px;
		color: var(--nv-text);
	}

	.bc-text input {
		width: 9ch;
		padding: 0;
		border: 0;
		border-bottom: 1px solid transparent;
		background: transparent;
		font-family: var(--nv-font-mono);
		font-size: 12px;
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.bc-text input:hover {
		border-bottom-color: var(--nv-border-strong);
	}

	.bc-text input:focus {
		outline: none;
		border-bottom-color: var(--nv-accent);
		color: var(--nv-text);
	}

	.bc-text input[aria-invalid='true'] {
		border-bottom-color: var(--nv-danger);
		color: var(--nv-danger);
	}

	@media (max-width: 640px) {
		.bc {
			flex-direction: column;
			align-items: flex-start;
			gap: 6px;
		}

		.bc-swatch {
			width: 44px;
			height: 44px;
		}

		.bc-text input {
			font-size: 16px;
		}
	}
</style>
