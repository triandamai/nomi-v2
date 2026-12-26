<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
		size?: 'sm' | 'md' | 'lg';
		width?: 'auto' | 'full';
		iconOnly?: boolean;
		disabled?: boolean;
		loading?: boolean;
		type?: 'button' | 'submit' | 'reset';
		href?: string;
		target?: '_self' | '_blank';
		download?: boolean;
		name?: string;
		value?: string;
		form?: string;
		ariaLabel?: string;
		class?: string;
		onclick?: (event: MouseEvent) => void;
		children: Snippet;
	};

	let {
		variant = 'secondary',
		size = 'md',
		width = 'auto',
		iconOnly = false,
		disabled = false,
		loading = false,
		type = 'button',
		href,
		target,
		download = false,
		name,
		value,
		form,
		ariaLabel,
		class: className = '',
		onclick,
		children,
	}: Props = $props();

	function press(event: MouseEvent) {
		if (loading) {
			event.preventDefault();
			return;
		}
		onclick?.(event);
	}
</script>

{#if href}
	<a
		{href}
		{target}
		download={download ? '' : undefined}
		rel={target === '_blank' ? 'noopener noreferrer' : undefined}
		aria-label={ariaLabel}
		class={`nv-btn ${className}`.trim()}
		data-variant={variant}
		data-size={size}
		data-width={width}
		data-icon-only={iconOnly ? 'true' : undefined}
		onclick={press}
	>
		{@render children()}
	</a>
{:else}
	<button
		{type}
		{disabled}
		{name}
		{value}
		{form}
		aria-label={ariaLabel}
		aria-busy={loading ? 'true' : undefined}
		aria-disabled={loading ? 'true' : undefined}
		class={`nv-btn ${className}`.trim()}
		data-variant={variant}
		data-size={size}
		data-width={width}
		data-icon-only={iconOnly ? 'true' : undefined}
		onclick={press}
	>
		{#if loading}<span class="nv-spin" aria-hidden="true"></span>{/if}
		{@render children()}
	</button>
{/if}

<style>
	.nv-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		font: inherit;
		font-weight: var(--nv-weight-medium, 500);
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-touch-callout: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease,
			opacity var(--nv-dur-fast) ease;
	}

	.nv-btn[data-width='full'] {
		width: 100%;
	}

	.nv-btn[data-size='sm'] {
		height: 32px;
		padding-inline: 12px;
		font-size: 12px;
	}

	.nv-btn[data-size='md'] {
		height: 34px;
		padding-inline: 13px;
		font-size: 13px;
	}

	.nv-btn[data-size='lg'] {
		min-height: 44px;
		padding-inline: 16px;
		font-size: 14px;
	}

	.nv-btn[data-icon-only='true'][data-size='sm'] {
		width: 30px;
		padding-inline: 0;
	}

	.nv-btn[data-icon-only='true'][data-size='md'] {
		width: 34px;
		padding-inline: 0;
	}

	.nv-btn[data-icon-only='true'][data-size='lg'] {
		width: 44px;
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
		.nv-btn[data-variant='primary']:hover:not(:disabled, [aria-busy='true']) {
			filter: brightness(1.06);
		}

		.nv-btn[data-variant='secondary']:hover:not(:disabled, [aria-busy='true']) {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}

		.nv-btn[data-variant='ghost']:hover:not(:disabled, [aria-busy='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}

		.nv-btn[data-variant='danger']:hover:not(:disabled, [aria-busy='true']) {
			background: color-mix(in oklab, var(--nv-danger) 22%, transparent);
		}
	}

	.nv-btn:active:not(:disabled, [aria-busy='true']) {
		transform: scale(0.97);
	}

	.nv-btn:disabled {
		opacity: 0.42;
		cursor: not-allowed;
	}

	.nv-btn[aria-busy='true'] {
		cursor: progress;
	}

	.nv-spin {
		width: 14px;
		height: 14px;
		flex-shrink: 0;
		border-radius: 50%;
		border: 2px solid currentColor;
		border-inline-end-color: transparent;
		opacity: 0.8;
	}

	@media (prefers-reduced-motion: no-preference) {
		.nv-spin {
			animation: nv-spin 0.8s linear infinite;
		}
	}

	@keyframes nv-spin {
		to {
			rotate: 1turn;
		}
	}

	@media (pointer: coarse) {
		.nv-btn[data-size='md'] {
			height: auto;
			min-height: 44px;
		}

		.nv-btn[data-icon-only='true'][data-size='md'] {
			width: 44px;
		}
	}
</style>
