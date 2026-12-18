<script lang="ts" module>
	export type SplitMobilePane = 'leading' | 'trailing';
</script>

<script lang="ts">
	import type { Snippet } from 'svelte';
	import { m } from '$lib/paraglide/messages';

	type Props = {
		width?: number;
		min?: number;
		max?: number;
		defaultWidth?: number;
		stageMin?: number;
		mobilePane?: SplitMobilePane;
		resizeLabel?: string;
		leadingLabel?: string;
		trailingLabel?: string;
		onResize?: (width: number) => void;
		leading: Snippet;
		trailing: Snippet;
		class?: string;
	};

	let {
		width = $bindable(420),
		min = 270,
		max = 620,
		defaultWidth = 420,
		stageMin = 420,
		mobilePane = 'leading',
		resizeLabel = m.ws_resize(),
		leadingLabel = m.workspace_chat(),
		trailingLabel = m.workspace_preview(),
		onResize,
		leading,
		trailing,
		class: className = '',
	}: Props = $props();

	let available = $state(0);
	let dragging = $state(false);
	let startX = 0;
	let startWidth = 0;

	const effectiveMax = $derived(
		available > 0 ? Math.max(min, Math.min(max, available - stageMin)) : max,
	);

	function clampWidth(wanted: number): number {
		return Math.round(Math.min(effectiveMax, Math.max(min, wanted)));
	}

	const appliedWidth = $derived(clampWidth(width));

	function commit(next: number) {
		const clamped = clampWidth(next);
		width = clamped;
		onResize?.(clamped);
	}

	function handlePointerDown(event: PointerEvent) {
		dragging = true;
		startX = event.clientX;
		startWidth = appliedWidth;
		try {
			(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		} catch {
			return;
		}
	}

	function handlePointerMove(event: PointerEvent) {
		if (!dragging) return;
		commit(startWidth + event.clientX - startX);
	}

	function handlePointerEnd() {
		dragging = false;
	}

	function handleKeyDown(event: KeyboardEvent) {
		const step = event.shiftKey ? 64 : 16;
		if (event.key === 'ArrowLeft') {
			event.preventDefault();
			commit(appliedWidth - step);
		} else if (event.key === 'ArrowRight') {
			event.preventDefault();
			commit(appliedWidth + step);
		} else if (event.key === 'Home') {
			event.preventDefault();
			commit(min);
		} else if (event.key === 'End') {
			event.preventDefault();
			commit(effectiveMax);
		}
	}
	function separatorControl(node: HTMLDivElement) {
		node.tabIndex = 0;
		const onDblClick = () => commit(defaultWidth);
		node.addEventListener('pointerdown', handlePointerDown);
		node.addEventListener('pointermove', handlePointerMove);
		node.addEventListener('pointerup', handlePointerEnd);
		node.addEventListener('pointercancel', handlePointerEnd);
		node.addEventListener('dblclick', onDblClick);
		node.addEventListener('keydown', handleKeyDown);
		return {
			destroy() {
				node.removeEventListener('pointerdown', handlePointerDown);
				node.removeEventListener('pointermove', handlePointerMove);
				node.removeEventListener('pointerup', handlePointerEnd);
				node.removeEventListener('pointercancel', handlePointerEnd);
				node.removeEventListener('dblclick', onDblClick);
				node.removeEventListener('keydown', handleKeyDown);
			},
		};
	}
</script>

<div
	bind:clientWidth={available}
	class={`sp-shell ${className}`.trim()}
	data-split-dragging={dragging ? 'true' : undefined}
	style:--sp-leading-w={`${appliedWidth}px`}
>
	<section
		aria-label={leadingLabel}
		class="sp-pane sp-leading"
		data-pane-active={mobilePane === 'leading' ? 'true' : 'false'}
	>
		{@render leading()}
	</section>

	<div
		role="separator"
		aria-orientation="vertical"
		aria-label={resizeLabel}
		aria-valuenow={appliedWidth}
		aria-valuemin={min}
		aria-valuemax={effectiveMax}
		class="sp-divider"
		data-dragging={dragging ? 'true' : undefined}
		use:separatorControl
	>
		<span class="sp-grip" aria-hidden="true">
			<span class="sp-dot"></span>
			<span class="sp-dot"></span>
			<span class="sp-dot"></span>
		</span>
	</div>

	<section
		aria-label={trailingLabel}
		class="sp-pane sp-trailing"
		data-pane-active={mobilePane === 'trailing' ? 'true' : 'false'}
	>
		{@render trailing()}
	</section>
</div>

<style>
	.sp-shell {
		container-type: inline-size;
		display: flex;
		width: 100%;
		min-width: 0;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.sp-pane {
		display: flex;
		min-width: 0;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
	}

	.sp-shell[data-split-dragging='true'] .sp-pane {
		pointer-events: none;
		user-select: none;
		-webkit-user-select: none;
	}

	.sp-leading {
		width: var(--sp-leading-w);
		flex-shrink: 0;
		background: var(--nv-bg);
	}

	.sp-trailing {
		flex: 1;
		background: var(--nv-rail);
	}

	.sp-divider {
		position: relative;
		display: flex;
		width: 10px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-inline-start: 1px solid var(--nv-border);
		background: var(--nv-bg);
		cursor: col-resize;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	.sp-divider[data-dragging='true'] {
		border-inline-start-color: var(--nv-accent);
		background: var(--nv-accent-soft);
	}

	.sp-divider:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) and (pointer: fine) {
		.sp-divider:hover {
			background: var(--nv-surface);
		}
	}

	.sp-grip {
		display: flex;
		flex-direction: column;
		gap: 3px;
		padding: 6px 2px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		transition: background var(--nv-dur-fast) ease;
	}

	.sp-divider[data-dragging='true'] .sp-grip {
		background: var(--nv-accent);
	}

	.sp-dot {
		width: 3px;
		height: 3px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
	}

	.sp-divider[data-dragging='true'] .sp-dot {
		background: var(--nv-accent-ink);
	}

	@container (max-width: 768px) {
		.sp-divider {
			display: none;
		}

		.sp-leading,
		.sp-trailing {
			width: 100%;
			flex: 1;
		}

		.sp-pane[data-pane-active='false'] {
			display: none;
		}
	}

	@media (max-width: 768px) {
		.sp-divider {
			display: none;
		}

		.sp-leading,
		.sp-trailing {
			width: 100%;
			flex: 1;
		}

		.sp-pane[data-pane-active='false'] {
			display: none;
		}
	}
</style>
