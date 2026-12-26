<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		tone?: 'neutral' | 'accent' | 'warn' | 'danger' | 'violet';
		dot?: boolean;
		class?: string;
		children: Snippet;
	};

	let { tone = 'neutral', dot = false, class: className = '', children }: Props = $props();
</script>

<span class={`nv-badge ${className}`.trim()} data-tone={tone}>
	{#if dot}
		<span class="nv-dot" aria-hidden="true"></span>
	{/if}
	{@render children()}
</span>

<style>
	.nv-badge {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		height: 24px;
		padding-inline: 8px;
		border-radius: var(--nv-r-pill);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.nv-badge[data-tone='neutral'] {
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.nv-badge[data-tone='accent'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.nv-badge[data-tone='warn'] {
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
	}

	.nv-badge[data-tone='danger'] {
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
	}

	.nv-badge[data-tone='violet'] {
		background: var(--nv-violet-soft);
		color: var(--nv-violet);
	}

	.nv-dot {
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: currentColor;
	}
</style>
