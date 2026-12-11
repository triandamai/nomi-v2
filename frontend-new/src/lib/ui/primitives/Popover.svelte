<script lang="ts">
	import type { Snippet } from 'svelte';

	type Props = {
		open?: boolean;
		align?: 'start' | 'end';
		ariaLabel: string;
		trigger: Snippet;
		content: Snippet;
	};

	let {
		open = $bindable(false),
		align = 'start',
		ariaLabel,
		trigger,
		content,
	}: Props = $props();

	let wrapEl = $state<HTMLDivElement>();

	$effect(() => {
		if (!open) return;
		const onDown = (event: PointerEvent) => {
			if (wrapEl && !wrapEl.contains(event.target as Node)) open = false;
		};
		const onKey = (event: KeyboardEvent) => {
			if (event.key === 'Escape') open = false;
		};
		document.addEventListener('pointerdown', onDown, true);
		document.addEventListener('keydown', onKey);
		return () => {
			document.removeEventListener('pointerdown', onDown, true);
			document.removeEventListener('keydown', onKey);
		};
	});
</script>

<div bind:this={wrapEl} class="nv-pop-wrap">
	{@render trigger()}

	{#if open}
		<div class="nv-pop-scrim" role="presentation" onpointerdown={() => (open = false)}></div>
		<div class="nv-pop-panel" data-align={align} role="dialog" aria-label={ariaLabel}>
			<span class="nv-pop-grab" aria-hidden="true"></span>
			{@render content()}
		</div>
	{/if}
</div>

<style>
	.nv-pop-wrap {
		position: relative;
		display: inline-flex;
	}

	.nv-pop-panel {
		position: absolute;
		top: calc(100% + 8px);
		inset-inline-start: 0;
		z-index: 50;
		min-width: 220px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid transparent;
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-panel-shadow), var(--nv-shadow-float);
	}

	.nv-pop-panel[data-align='end'] {
		inset-inline-start: auto;
		inset-inline-end: 0;
	}

	.nv-pop-scrim,
	.nv-pop-grab {
		display: none;
	}

	@media (max-width: 640px) {
		.nv-pop-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 75;
			background: oklch(0 0 0 / 0.45);
			backdrop-filter: blur(4px);
		}

		.nv-pop-grab {
			display: block;
			width: 36px;
			height: 4px;
			margin: 4px auto 8px;
			border-radius: 999px;
			background: var(--nv-border-strong);
		}

		.nv-pop-panel,
		.nv-pop-panel[data-align='end'] {
			position: fixed;
			top: auto;
			bottom: max(10px, env(safe-area-inset-bottom, 0px));
			inset-inline: 10px;
			z-index: 80;
			min-width: 0;
			padding: 10px;
			border-radius: 20px;
		}
	}
</style>
