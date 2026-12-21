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
		leadingCollapsed?: boolean;
		resizeLabel?: string;
		leadingLabel?: string;
		trailingLabel?: string;
		onResize?: (width: number) => void;
		onActiveChange?: (active: boolean) => void;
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
		leadingCollapsed = false,
		resizeLabel = m.ws_resize(),
		leadingLabel = m.workspace_chat(),
		trailingLabel = m.workspace_preview(),
		onResize,
		onActiveChange,
		leading,
		trailing,
		class: className = '',
	}: Props = $props();

	let available = $state(0);
	let dragging = $state(false);
	let hovered = $state(false);
	let focused = $state(false);
	let startX = 0;
	let startWidth = 0;

	$effect(() => {
		onActiveChange?.(dragging || hovered || focused);
	});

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
		const onEnter = () => (hovered = true);
		const onLeave = () => (hovered = false);
		const onFocus = () => (focused = true);
		const onBlur = () => (focused = false);
		node.addEventListener('pointerdown', handlePointerDown);
		node.addEventListener('pointermove', handlePointerMove);
		node.addEventListener('pointerup', handlePointerEnd);
		node.addEventListener('pointercancel', handlePointerEnd);
		node.addEventListener('pointerenter', onEnter);
		node.addEventListener('pointerleave', onLeave);
		node.addEventListener('focus', onFocus);
		node.addEventListener('blur', onBlur);
		node.addEventListener('dblclick', onDblClick);
		node.addEventListener('keydown', handleKeyDown);
		return {
			destroy() {
				node.removeEventListener('pointerdown', handlePointerDown);
				node.removeEventListener('pointermove', handlePointerMove);
				node.removeEventListener('pointerup', handlePointerEnd);
				node.removeEventListener('pointercancel', handlePointerEnd);
				node.removeEventListener('pointerenter', onEnter);
				node.removeEventListener('pointerleave', onLeave);
				node.removeEventListener('focus', onFocus);
				node.removeEventListener('blur', onBlur);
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
	data-leading-collapsed={leadingCollapsed ? 'true' : undefined}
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
		<span class="sp-rail" aria-hidden="true"></span>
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

	.sp-shell[data-leading-collapsed='true'] .sp-leading,
	.sp-shell[data-leading-collapsed='true'] .sp-divider {
		display: none;
	}

	.sp-divider {
		position: relative;
		z-index: 6;
		display: flex;
		width: 1px;
		flex-shrink: 0;
		align-items: stretch;
		justify-content: flex-start;
		border-inline-start: 1px solid var(--nv-border);
		background: transparent;
		cursor: col-resize;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;
		-webkit-tap-highlight-color: transparent;
		transition: border-color var(--nv-dur-fast) ease;
	}

	.sp-divider::before {
		position: absolute;
		inset-block: 0;
		inset-inline: -4px;
		content: '';
		cursor: col-resize;
	}

	.sp-rail {
		position: absolute;
		inset-block: 0;
		inset-inline-start: -1px;
		width: 2px;
		background: transparent;
		pointer-events: none;
		transition: background var(--nv-dur-fast) ease;
	}

	.sp-divider[data-dragging='true'] {
		border-inline-start-color: var(--nv-accent);
	}

	.sp-divider[data-dragging='true'] .sp-rail {
		background: var(--nv-accent);
	}

	.sp-divider:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) and (pointer: fine) {
		.sp-divider:hover .sp-rail {
			background: var(--nv-accent);
		}
	}

	@container (max-width: 680px) {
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
