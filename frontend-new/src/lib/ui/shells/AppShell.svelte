<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		railOpen?: boolean;
		spine?: Snippet;
		rail?: Snippet;
		bottomBar?: Snippet;
		children: Snippet;
	};

	let { railOpen = true, spine, rail, bottomBar, children }: Props = $props();
</script>

<div class="as-root">
	<a href="#nv-shell-main" class="as-skip">Skip to main content</a>
	{#if spine}
		<aside class="as-spine" aria-label="Primary navigation">
			{@render spine()}
		</aside>
	{/if}
	{#if rail && railOpen}
		<nav class="as-rail" aria-label="Workspace navigation">
			{@render rail()}
		</nav>
	{/if}
	<main id="nv-shell-main" tabindex="-1" class="as-stage" data-rail={railOpen}>
		{@render children()}
	</main>
	{#if bottomBar}
		<div class="as-bottom">
			{@render bottomBar()}
		</div>
	{/if}
</div>

<style>
	.as-root {
		display: flex;
		height: 100dvh;
		width: 100%;
		overflow: hidden;
		background: var(--nv-rail);
		color: var(--nv-text);
	}

	.as-skip {
		position: fixed;
		top: 8px;
		left: 8px;
		z-index: 100;
		padding: 8px 14px;
		border-radius: 9px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		text-decoration: none;
		transform: translateY(-200%);
	}

	.as-skip:focus-visible {
		transform: translateY(0);
	}

	.as-spine {
		display: flex;
		width: 54px;
		flex-shrink: 0;
		flex-direction: column;
		align-items: center;
		justify-content: space-between;
		padding: 12px 0;
		border-inline-end: 1px solid var(--nv-border);
	}

	.as-rail {
		display: flex;
		width: 256px;
		flex-shrink: 0;
		flex-direction: column;
		padding-block: var(--nv-shell-inset);
		padding-inline-end: 6px;
	}

	.as-stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
		margin-block: var(--nv-shell-inset);
		margin-inline-end: var(--nv-shell-inset);
		border-radius: var(--nv-r-lg);
		border: 1px solid transparent;
		background: var(--nv-bg);
		box-shadow: var(--nv-panel-shadow);
	}

	.as-stage[data-rail='false'] {
		margin-inline-start: var(--nv-shell-inset);
	}

	.as-bottom {
		display: none;
	}

	@media (max-width: 1023px) and (min-width: 769px) {
		.as-rail {
			position: fixed;
			top: 0;
			bottom: 0;
			left: 54px;
			z-index: 60;
			background: var(--nv-rail);
			border-inline-end: 1px solid var(--nv-border-strong);
			box-shadow: var(--nv-shadow-float);
		}

		.as-stage {
			margin-inline-start: var(--nv-shell-inset);
		}
	}

	@media (max-width: 768px) {
		.as-root {
			flex-direction: column;
			background: var(--nv-bg);
		}

		.as-spine,
		.as-rail {
			display: none;
		}

		.as-stage,
		.as-stage[data-rail='false'] {
			margin: 0;
			border: 0;
			border-radius: 0;
			box-shadow: none;
		}

		.as-bottom {
			display: block;
			flex-shrink: 0;
		}
	}
</style>
