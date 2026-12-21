<script lang="ts">
	import type { ComponentProps } from 'svelte';
	import { Lock } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';

	type IconComponent = ComponentProps<typeof Icon>['icon'];

	export type SegmentedOption = {
		value: string;
		label: string;
		icon?: IconComponent;
		iconOnly?: boolean;
		locked?: boolean;
	};

	type Props = {
		options: SegmentedOption[];
		value: string;
		ariaLabel: string;
		size?: 'sm' | 'md';
		role?: 'radiogroup' | 'group';
		class?: string;
		onchange?: (value: string) => void;
	};

	let {
		options,
		value = $bindable(),
		ariaLabel,
		size = 'md',
		role = 'radiogroup',
		class: className = '',
		onchange,
	}: Props = $props();

	const hasCustomSizing = $derived(options.some((opt) => opt.iconOnly || opt.locked));
</script>

<div
	class={`nv-seg ${className}`.trim()}
	role={role}
	aria-label={ariaLabel}
	data-size={size}
	data-flow={hasCustomSizing ? 'auto' : 'equal'}
>
	{#each options as opt (opt.value)}
		{@const active = value === opt.value}
		<button
			type="button"
			role={role === 'radiogroup' ? 'radio' : undefined}
			aria-checked={role === 'radiogroup' ? active : undefined}
			aria-pressed={role === 'group' ? active : undefined}
			aria-label={opt.iconOnly ? opt.label : undefined}
			class="nv-seg-opt"
			data-active={active}
			data-icon-only={opt.iconOnly ? 'true' : undefined}
			data-locked={opt.locked ? 'true' : undefined}
			onclick={() => {
				value = opt.value;
				onchange?.(opt.value);
			}}
		>
			{#if opt.icon}
				<Icon icon={opt.icon} size={14} />
			{/if}
			{#if !opt.iconOnly}
				<span>{opt.label}</span>
			{/if}
			{#if opt.locked}
				<Icon icon={Lock} size={12} />
			{/if}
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

	.nv-seg[data-flow='auto'] {
		display: inline-flex;
		align-items: center;
	}

	.nv-seg-opt {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 4px;
		border-radius: calc(var(--nv-r-md) - 3px);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-family: var(--nv-font-sans);
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.nv-seg[data-size='sm'] .nv-seg-opt {
		height: 26px;
		padding-inline: 10px;
		font-size: 12px;
	}

	.nv-seg[data-size='md'] .nv-seg-opt {
		height: 28px;
		padding-inline: 12px;
		font-size: 12px;
	}

	.nv-seg-opt[data-icon-only='true'] {
		padding-inline: 0;
		width: 28px;
	}

	.nv-seg[data-size='sm'] .nv-seg-opt[data-icon-only='true'] {
		width: 26px;
	}

	.nv-seg-opt[data-locked='true'] {
		color: var(--nv-text-3);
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
