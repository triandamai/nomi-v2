<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
		size?: 'sm' | 'md';
		iconOnly?: boolean;
		disabled?: boolean;
		type?: 'button' | 'submit' | 'reset';
		ariaLabel?: string;
		class?: string;
		onclick?: (event: MouseEvent) => void;
		children: Snippet;
	};

	let {
		variant = 'secondary',
		size = 'md',
		iconOnly = false,
		disabled = false,
		type = 'button',
		ariaLabel,
		class: className = '',
		onclick,
		children,
	}: Props = $props();
</script>

<button
	{type}
	{disabled}
	aria-label={ariaLabel}
	class={`nv-btn ${className}`.trim()}
	data-variant={variant}
	data-size={size}
	data-icon-only={iconOnly ? 'true' : undefined}
	{onclick}
>
	{@render children()}
</button>

<style>
	.nv-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease,
			opacity var(--nv-dur-fast) ease;
	}

	.nv-btn[data-size='sm'] {
		height: 30px;
		padding-inline: 10px;
		font-size: 12px;
	}

	.nv-btn[data-size='md'] {
		height: 34px;
		padding-inline: 13px;
		font-size: 13px;
	}

	.nv-btn[data-icon-only='true'][data-size='sm'] {
		width: 30px;
		padding-inline: 0;
	}

	.nv-btn[data-icon-only='true'][data-size='md'] {
		width: 34px;
		padding-inline: 0;
	}

	.nv-btn[data-variant='primary'] {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.nv-btn[data-variant='secondary'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.nv-btn[data-variant='ghost'] {
		background: transparent;
		color: var(--nv-text-2);
		font-weight: 500;
	}

	.nv-btn[data-variant='danger'] {
		background: var(--nv-danger-soft);
		border-color: color-mix(in oklab, var(--nv-danger) 30%, transparent);
		color: var(--nv-danger);
	}

	@media (hover: hover) {
		.nv-btn[data-variant='primary']:hover:not(:disabled) {
			filter: brightness(1.06);
		}

		.nv-btn[data-variant='secondary']:hover:not(:disabled) {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}

		.nv-btn[data-variant='ghost']:hover:not(:disabled) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}

		.nv-btn[data-variant='danger']:hover:not(:disabled) {
			background: color-mix(in oklab, var(--nv-danger) 22%, transparent);
		}
	}

	.nv-btn:active:not(:disabled) {
		transform: scale(0.97);
	}

	.nv-btn:disabled {
		opacity: 0.42;
		cursor: not-allowed;
	}
</style>
