<script lang="ts">
	type Option = {
		value: string;
		label: string;
	};

	type Props = {
		options: Option[];
		value: string;
		ariaLabel: string;
		size?: 'sm' | 'md';
		class?: string;
		onchange?: (value: string) => void;
	};

	let {
		options,
		value = $bindable(),
		ariaLabel,
		size = 'md',
		class: className = '',
		onchange,
	}: Props = $props();
</script>

<div class={`nv-seg ${className}`.trim()} role="radiogroup" aria-label={ariaLabel} data-size={size}>
	{#each options as opt (opt.value)}
		<button
			type="button"
			role="radio"
			aria-checked={value === opt.value}
			class="nv-seg-opt"
			data-active={value === opt.value}
			onclick={() => {
				value = opt.value;
				onchange?.(opt.value);
			}}
		>
			{opt.label}
		</button>
	{/each}
</div>

<style>
	.nv-seg {
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: minmax(0, 1fr);
		gap: 3px;
		padding: 3px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.nv-seg-opt {
		border-radius: calc(var(--nv-r-md) - 3px);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-weight: 500;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.nv-seg[data-size='sm'] .nv-seg-opt {
		height: 26px;
		padding-inline: 10px;
		font-size: 11.5px;
	}

	.nv-seg[data-size='md'] .nv-seg-opt {
		height: 28px;
		padding-inline: 12px;
		font-size: 12px;
	}

	@media (hover: hover) {
		.nv-seg-opt:hover {
			color: var(--nv-text);
		}
	}

	.nv-seg-opt[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular);
	}
</style>
