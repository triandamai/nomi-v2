<script lang="ts" generics="Value extends string">
	type Props = { label: string; options: { value: Value; label: string; count: number }[]; value: Value; onchange: (value: Value) => void };

	let { label, options, value, onchange }: Props = $props();

	const buttons = $state<HTMLButtonElement[]>([]);
	const STEP: Record<string, number> = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };

	function move(event: KeyboardEvent) {
		const step = STEP[event.key];
		if (!step) return;
		event.preventDefault();
		const next = (options.findIndex((option) => option.value === value) + step + options.length) % options.length;
		onchange(options[next].value);
		buttons[next]?.focus();
	}
</script>

<div class="filter-pills" role="radiogroup" aria-label={label} tabindex="-1" onkeydown={move}>
	{#each options as option, index (option.value)}
		<button
			bind:this={buttons[index]}
			type="button"
			role="radio"
			aria-checked={value === option.value}
			tabindex={value === option.value ? 0 : -1}
			class="f-pill"
			data-active={value === option.value}
			onclick={() => onchange(option.value)}
		>
			<span>{option.label}</span>
			<span class="f-count">{option.count}</span>
		</button>
	{/each}
</div>

<style>
	.filter-pills {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		min-height: 34px;
	}

	.f-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		flex-shrink: 0;
		height: 32px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.f-pill[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.f-count {
		font-size: 11.5px;
		opacity: 0.78;
		font-variant-numeric: tabular-nums;
	}

	@media (hover: hover) and (pointer: fine) {
		.f-pill:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px) {
		.filter-pills {
			max-width: 100%;
			flex-wrap: nowrap;
			overflow-x: auto;
			overscroll-behavior-x: contain;
			scrollbar-width: none;
		}

		.filter-pills::-webkit-scrollbar {
			display: none;
		}

		.f-pill {
			height: 36px;
		}
	}
</style>
