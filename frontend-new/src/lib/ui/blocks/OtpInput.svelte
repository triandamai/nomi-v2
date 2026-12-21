<script lang="ts">
	import { onMount, tick } from 'svelte';

	type Props = {
		label: string;
		digitLabel: (n: number) => string;
		value?: string;
		name?: string;
		length?: 4 | 6;
		error?: string;
		disabled?: boolean;
		autofocus?: boolean;
		oncomplete?: (code: string) => void;
	};

	let { label, digitLabel, value = $bindable(''), name, length = 6, error, disabled = false, autofocus = false, oncomplete }: Props = $props();

	const id = $props.id();
	const errorId = `${id}-error`;
	const split = (code: string) => Array.from({ length }, (_, index) => code[index] ?? '');
	const initial = () => value;
	let boxes = $state(split(initial().replace(/\D/g, '')));
	const inputs: HTMLInputElement[] = [];

	$effect(() => {
		if (value === boxes.join('')) return;
		const typing = inputs.some((input) => input === document.activeElement);
		commit(split(value.replace(/\D/g, '')));
		if (!value && typing) focusAt(0);
	});

	function commit(next: string[]) {
		boxes = next;
		value = next.join('');
		for (let index = 0; index < length; index++) if (inputs[index]) inputs[index].value = next[index];
	}

	function focusAt(index: number) {
		const input = inputs[Math.max(0, Math.min(length - 1, index))];
		input?.focus();
		input?.select();
	}

	function write(from: number, typed: string) {
		const incoming = typed.slice(0, length - from);
		const next = boxes.slice();
		for (let offset = 0; offset < incoming.length; offset++) next[from + offset] = incoming[offset];
		commit(next);
		focusAt(from + incoming.length);
		if (next.every((digit) => digit !== '')) void tick().then(() => oncomplete?.(next.join('')));
	}

	function oninput(index: number, event: Event & { currentTarget: HTMLInputElement }) {
		const typed = event.currentTarget.value.replace(/\D/g, '');
		if (typed.length >= length) return write(0, typed);
		if (typed.length > 1 && boxes[index] && typed.startsWith(boxes[index])) return write(index, typed.slice(1));
		if (typed) return write(index, typed);
		const next = boxes.slice();
		next[index] = '';
		commit(next);
	}

	function onkeydown(index: number, event: KeyboardEvent) {
		const move = { ArrowLeft: index - 1, ArrowRight: index + 1, Home: 0, End: length - 1 }[event.key];
		if (move !== undefined) {
			event.preventDefault();
			focusAt(move);
		} else if (event.key === 'Backspace' && !boxes[index] && index > 0) {
			event.preventDefault();
			const next = boxes.slice();
			next[index - 1] = '';
			commit(next);
			focusAt(index - 1);
		}
	}

	onMount(() => {
		if (!autofocus) return;
		const empty = boxes.findIndex((digit) => !digit);
		focusAt(empty === -1 ? length - 1 : empty);
	});
</script>

<div class="otp-wrap">
	<div class="otp-row" role="group" aria-label={label}>
		{#each boxes as digit, index (index)}
			<input
				{@attach (node) => {
					inputs[index] = node;
				}}
				value={digit}
				type="text"
				inputmode="numeric"
				autocomplete={index === 0 ? 'one-time-code' : 'off'}
				enterkeyhint="done"
				aria-label={digitLabel(index + 1)}
				aria-invalid={error ? 'true' : undefined}
				aria-describedby={error ? errorId : undefined}
				{disabled}
				class="otp-cell"
				data-filled={digit ? 'true' : undefined}
				data-invalid={error ? 'true' : undefined}
				oninput={(event) => oninput(index, event)}
				onkeydown={(event) => onkeydown(index, event)}
				onfocus={(event) => event.currentTarget.select()}
			/>
		{/each}
		{#if name}<input type="hidden" {name} {value} />{/if}
	</div>
	{#if error}
		<p id={errorId} class="otp-err" role="alert">{error}</p>
	{/if}
</div>

<style>
	.otp-wrap {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 8px;
	}

	.otp-row {
		display: flex;
		width: 100%;
		gap: clamp(4px, 2.5%, 8px);
	}

	.otp-cell {
		flex: 1 1 0;
		min-width: 0;
		height: 52px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-input-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: center;
		font-size: 22px;
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		caret-color: var(--nv-accent);
		transition:
			border-color var(--nv-dur-fast) ease,
			box-shadow var(--nv-dur-fast) ease;
	}

	.otp-cell[data-filled='true'] {
		border-color: var(--nv-text-3);
	}

	.otp-cell:focus-visible,
	.otp-cell:focus {
		outline: none;
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 3px var(--nv-accent-soft);
	}

	.otp-cell[data-invalid='true'] {
		border-color: var(--nv-danger);
	}

	.otp-cell:disabled {
		opacity: 0.5;
	}

	.otp-err {
		margin: 0;
		font-size: 13px;
		color: var(--nv-danger);
		text-wrap: pretty;
	}
</style>
