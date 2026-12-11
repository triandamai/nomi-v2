<script lang="ts">
	type Props = {
		value?: string;
		length?: 4 | 6;
		error?: string;
		oncomplete?: (code: string) => void;
	};

	let { value = $bindable(''), length = 6, error, oncomplete }: Props = $props();

	let inputs = $state<(HTMLInputElement | null)[]>([]);
	const slots = $derived(Array.from({ length }, (_, idx) => value[idx] ?? ''));

	function setDigit(idx: number, raw: string) {
		const digits = raw.replace(/\D/g, '');
		if (!digits) {
			const next = [...slots];
			next[idx] = '';
			value = next.join('');
			return;
		}
		const next = [...slots];
		for (let i = 0; i < digits.length && idx + i < length; i++) {
			next[idx + i] = digits[i];
		}
		value = next.join('');
		const nextFocus = Math.min(length - 1, idx + digits.length);
		inputs[nextFocus]?.focus();
		if (value.length === length) oncomplete?.(value);
	}

	function onkeydown(idx: number, event: KeyboardEvent) {
		if (event.key === 'Backspace' && !slots[idx] && idx > 0) {
			inputs[idx - 1]?.focus();
		} else if (event.key === 'ArrowLeft' && idx > 0) {
			inputs[idx - 1]?.focus();
		} else if (event.key === 'ArrowRight' && idx < length - 1) {
			inputs[idx + 1]?.focus();
		}
	}
</script>

<div class="otp-wrap">
	<div class="otp-row" role="group" aria-label="Verification code">
		{#each slots as digit, idx (idx)}
			<input
				bind:this={inputs[idx]}
				type="text"
				inputmode="numeric"
				autocomplete={idx === 0 ? 'one-time-code' : 'off'}
				maxlength={length}
				value={digit}
				aria-label="Digit {idx + 1} of {length}"
				aria-invalid={error ? 'true' : undefined}
				class="otp-cell"
				data-invalid={error ? 'true' : undefined}
				oninput={(e) => setDigit(idx, e.currentTarget.value)}
				onkeydown={(e) => onkeydown(idx, e)}
			/>
		{/each}
	</div>
	{#if error}
		<span class="otp-err">{error}</span>
	{/if}
</div>

<style>
	.otp-wrap {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
	}

	.otp-row {
		display: flex;
		gap: 8px;
	}

	.otp-cell {
		width: 44px;
		height: 48px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: center;
		font-size: 18px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.otp-cell[data-invalid='true'] {
		border-color: var(--nv-danger);
	}

	.otp-err {
		font-size: 12px;
		color: var(--nv-danger);
	}
</style>
