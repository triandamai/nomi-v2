<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		elevation?: 'flat' | 'panel' | 'floating';
		padding?: 'none' | 'sm' | 'md';
		class?: string;
		children: Snippet;
	};

	let {
		elevation = 'flat',
		padding = 'md',
		class: className = '',
		children,
	}: Props = $props();
</script>

<div class={`nv-card ${className}`.trim()} data-elevation={elevation} data-pad={padding}>
	{@render children()}
</div>

<style>
	.nv-card {
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.nv-card[data-elevation='panel'] {
		border-color: transparent;
		box-shadow: var(--nv-panel-shadow);
	}

	.nv-card[data-elevation='floating'] {
		background: var(--nv-elevated);
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-shadow-float);
	}

	.nv-card[data-pad='none'] {
		padding: 0;
	}

	.nv-card[data-pad='sm'] {
		padding: 12px;
	}

	.nv-card[data-pad='md'] {
		padding: 16px;
	}
</style>
