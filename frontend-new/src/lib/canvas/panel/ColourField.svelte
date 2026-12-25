<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';

	type Swatch = { value: string; hex: string; label: string };
	type Props = { label: string; value: string | null; shown: string; swatches: Swatch[]; clearable?: boolean; onpick: (value: string) => void };

	let { label, value, shown, swatches, clearable = false, onpick }: Props = $props();
	const isOwn = $derived(value !== null && value.startsWith('#') && !swatches.some((swatch) => swatch.value === value));
</script>

<div class="cf" role="group" aria-label={label}>
	<span class="cf-label">{label}</span>
	<div class="cf-row">
		{#if clearable}
			<button type="button" class="cf-dot cf-none" aria-label={m.canvas_no_colour()} title={m.canvas_no_colour()} aria-pressed={value === 'transparent'} onclick={() => onpick('transparent')}></button>
		{/if}
		{#each swatches as swatch (swatch.value)}
			<button type="button" class="cf-dot" style:--dot={swatch.hex} aria-label={swatch.label} title={swatch.label} aria-pressed={value === swatch.value} onclick={() => onpick(swatch.value)}></button>
		{/each}
		<label class="cf-dot cf-own" data-on={isOwn ? '' : undefined} style:--dot={isOwn ? value : undefined} title={m.canvas_own_colour()}>
			{#if !isOwn}<Icon icon={Plus} size={13} />{/if}
			<input type="color" aria-label={m.canvas_own_colour()} value={shown} oninput={(event) => onpick(event.currentTarget.value)} />
		</label>
	</div>
</div>

<style>
	.cf {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.cf-label {
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	.cf-row {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.cf-dot {
		position: relative;
		display: inline-grid;
		width: 26px;
		height: 26px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 1px solid var(--nv-input-border);
		border-radius: var(--nv-r-sm);
		background: var(--dot, transparent);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cf-dot[aria-pressed='true'],
	.cf-dot[data-on] {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.cf-dot:active {
		transform: scale(0.97);
	}

	.cf-dot:focus-visible,
	.cf-own:focus-within {
		outline: 2px solid var(--nv-text);
		outline-offset: 2px;
	}

	.cf-none {
		background: linear-gradient(to top right, transparent calc(50% - 1px), var(--nv-danger) calc(50% - 1px), var(--nv-danger) calc(50% + 1px), transparent calc(50% + 1px));
	}

	.cf-own input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		padding: 0;
		border: 0;
		cursor: pointer;
		opacity: 0;
	}

	@media (pointer: coarse), (max-width: 768px) {
		.cf-row {
			gap: 10px;
		}

		.cf-dot {
			width: 36px;
			height: 36px;
		}

		.cf-dot::after {
			position: absolute;
			inset: -5px;
			content: '';
		}

		.cf-own::after {
			pointer-events: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.cf-dot {
			transition: none;
		}
	}
</style>
