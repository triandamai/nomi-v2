<script lang="ts">
	import '$lib/ui/scrim.css';
	import type { Snippet } from 'svelte';
	import { quintOut } from 'svelte/easing';
	import ShellMain from './ShellMain.svelte';

	type Props = {
		railOpen?: boolean;
		skipLabel?: string;
		spineLabel?: string;
		railLabel?: string;
		onBackdropClick?: () => void;
		spine?: Snippet;
		rail?: Snippet;
		topbar?: Snippet;
		bottomBar?: Snippet;
		stage?: Snippet;
		children?: Snippet;
	};

	let {
		railOpen = true,
		skipLabel = 'Skip to main content',
		spineLabel = 'Primary navigation',
		railLabel = 'Workspace navigation',
		onBackdropClick,
		spine,
		rail,
		topbar,
		bottomBar,
		stage,
		children,
	}: Props = $props();

	const RAIL_MS = 280;

	function slideRail(node: HTMLElement) {
		const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		const width = node.offsetWidth;
		const floats = getComputedStyle(node).position === 'fixed';
		return {
			duration: still ? 0 : RAIL_MS,
			easing: quintOut,
			css: (shown: number) => (floats ? `opacity: ${shown}; transform: translateX(${(shown - 1) * 24}px)` : `width: ${shown * width}px`),
		};
	}
</script>

<div class="as-root">
	<a href="#nv-shell-main" class="as-skip">{skipLabel}</a>
	{#if spine}
		<aside class="as-spine" aria-label={spineLabel}>
			{@render spine()}
		</aside>
	{/if}
	{#if rail && railOpen}
		<div class="as-scrim" role="presentation" onpointerdown={() => onBackdropClick?.()}></div>
		<nav class="as-rail" aria-label={railLabel} transition:slideRail>
			<div class="as-rail-body">{@render rail()}</div>
		</nav>
	{/if}
	<div class="as-stage" data-rail={railOpen}>
		{#if stage}
			{@render stage()}
		{:else if children}
			<ShellMain {topbar}>{@render children()}</ShellMain>
		{/if}
	</div>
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
		font-weight: var(--nv-weight-medium, 500);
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
		width: 256px;
		flex-shrink: 0;
		overflow: clip;
	}

	.as-rail-body {
		display: flex;
		width: 256px;
		height: 100%;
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
		border: 0;
		background: var(--nv-bg);
		box-shadow: var(--nv-panel-shadow);
	}

	@media (forced-colors: active) {
		.as-stage {
			border: 1px solid CanvasText;
		}
	}

	.as-stage[data-rail='false'] {
		margin-inline-start: var(--nv-shell-inset);
	}

	@media (prefers-reduced-motion: no-preference) {
		.as-stage {
			transition: margin-inline-start var(--nv-dur-menu) var(--nv-ease-out);
		}
	}

	.as-bottom,
	.as-scrim {
		display: none;
	}

	@media (max-width: 1023px) and (min-width: 769px) {
		.as-scrim {
			display: block;
			position: fixed;
			inset: 0;
			left: 54px;
			z-index: 55;
			background: var(--nv-scrim);
		}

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
