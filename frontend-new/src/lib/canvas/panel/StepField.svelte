<script lang="ts">
	import { Minus, Plus } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';

	type Props = { label: string; choices: string[]; value: string | null; say: (value: string) => string; onpick: (value: string) => void };

	let { label, choices, value, say, onpick }: Props = $props();
	const at = $derived(value === null ? -1 : choices.indexOf(value));

	function step(by: number) {
		const next = choices[at + by];
		if (next !== undefined) onpick(next);
	}
</script>

<div class="sf">
	<span class="sf-label">{label}</span>
	<div class="sf-steps">
		<button type="button" aria-label={m.canvas_less({ what: label })} disabled={at <= 0} onclick={() => step(-1)}><Icon icon={Minus} size={14} /></button>
		<output>{value === null ? '' : say(value)}</output>
		<button type="button" aria-label={m.canvas_more({ what: label })} disabled={at >= choices.length - 1} onclick={() => step(1)}><Icon icon={Plus} size={14} /></button>
	</div>
</div>

<style>
	.sf {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.sf-label {
		min-width: 0;
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	.sf-steps {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		background: var(--nv-bg);
	}

	.sf-steps output {
		min-width: 56px;
		color: var(--nv-text);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		text-align: center;
	}

	.sf-steps button {
		display: grid;
		width: 32px;
		height: 32px;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: calc(var(--nv-r-sm) - 1px);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
	}

	.sf-steps button:disabled {
		cursor: default;
		opacity: 0.4;
	}

	.sf-steps button:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.sf-steps button:active:not(:disabled) {
		background: var(--nv-surface-2);
	}

	@media (hover: hover) {
		.sf-steps button:hover:not(:disabled) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse), (max-width: 768px) {
		.sf-steps button {
			width: 44px;
			height: 44px;
		}
	}
</style>
