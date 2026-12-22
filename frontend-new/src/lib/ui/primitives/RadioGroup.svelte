<script lang="ts">
	import Badge from './Badge.svelte';

	type RadioOption = {
		value: string;
		label: string;
		hint?: string;
		badge?: string;
		disabled?: boolean;
	};

	type Props = {
		name?: string;
		ariaLabel?: string;
		ariaLabelledby?: string;
		options: RadioOption[];
		value: string;
		orientation?: 'horizontal' | 'vertical';
		disabled?: boolean;
		class?: string;
		onchange?: (value: string) => void;
	};

	let {
		name,
		ariaLabel,
		ariaLabelledby,
		options,
		value = $bindable(),
		orientation = 'vertical',
		disabled = false,
		class: className = '',
		onchange,
	}: Props = $props();

	const groupName = $props.id();
</script>

<fieldset
	class={`nv-rg ${className}`.trim()}
	data-orientation={orientation}
	aria-labelledby={ariaLabelledby}
>
	{#if ariaLabel && !ariaLabelledby}
		<legend class="nv-rg-legend">{ariaLabel}</legend>
	{/if}
	{#each options as opt (opt.value)}
		{@const isDisabled = disabled || Boolean(opt.disabled)}
		<label class="nv-rg-opt" data-active={value === opt.value} data-disabled={isDisabled ? 'true' : undefined}>
			<span class="nv-rg-dot" data-checked={value === opt.value}>
				<input
					type="radio"
					name={name ?? groupName}
					value={opt.value}
					checked={value === opt.value}
					disabled={isDisabled}
					class="nv-rg-native"
					onchange={() => {
						value = opt.value;
						onchange?.(opt.value);
					}}
				/>
			</span>
			<span class="nv-rg-copy">
				<span class="nv-rg-label-row">
					<span class="nv-rg-label">{opt.label}</span>
					{#if opt.badge}
						<Badge tone="accent">{opt.badge}</Badge>
					{/if}
				</span>
				{#if opt.hint}
					<span class="nv-rg-hint">{opt.hint}</span>
				{/if}
			</span>
		</label>
	{/each}
</fieldset>

<style>
	.nv-rg {
		display: flex;
		margin: 0;
		padding: 0;
		border: 0;
		gap: 8px;
	}

	.nv-rg[data-orientation='vertical'] {
		flex-direction: column;
	}

	.nv-rg[data-orientation='horizontal'] {
		flex-direction: row;
		flex-wrap: wrap;
	}

	.nv-rg-legend {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
	}

	.nv-rg-opt {
		display: inline-flex;
		min-height: 40px;
		align-items: center;
		gap: 10px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.nv-rg-opt[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
	}

	.nv-rg-dot {
		position: relative;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		border: 1.5px solid var(--nv-border-strong);
		background: var(--nv-bg);
	}

	.nv-rg-dot[data-checked='true'] {
		border-color: var(--nv-accent);
		box-shadow: inset 0 0 0 4px var(--nv-accent);
	}

	.nv-rg-native {
		position: absolute;
		inset: -10px;
		margin: 0;
		opacity: 0;
		cursor: inherit;
	}

	.nv-rg-opt:has(.nv-rg-native:focus-visible) {
		outline: 2px solid var(--nv-accent);
		outline-offset: 2px;
	}

	.nv-rg-opt[data-disabled='true'] {
		opacity: 0.55;
		cursor: not-allowed;
	}

	.nv-rg-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.nv-rg-label-row {
		display: inline-flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 8px;
	}

	.nv-rg-label {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
	}

	.nv-rg-hint {
		font-size: 12px;
		color: var(--nv-text-3);
	}
</style>
