<script lang="ts">
	import { getSceneBounds } from '$lib/flows/document';
	import type { RoutedEdge } from '$lib/flows/routing';
	import type { FlowFrame } from '$lib/flows/types';

	type Props = {
		frames: FlowFrame[];
		routedEdges: RoutedEdge[];
		panX: number;
		panY: number;
		zoom: number;
		viewportW: number;
		viewportH: number;
		onpan: (nextPanX: number, nextPanY: number) => void;
	};

	let {
		frames,
		routedEdges,
		panX,
		panY,
		zoom,
		viewportW,
		viewportH,
		onpan,
	}: Props = $props();

	const MAP_W = 176;
	const MAP_H = 112;
	const PAD = 10;

	let boxEl = $state<HTMLDivElement>();
	let dragging = $state(false);

	const bounds = $derived.by(() => {
		const b = getSceneBounds(frames);
		const padX = Math.max(120, b.width * 0.12);
		const padY = Math.max(120, b.height * 0.12);
		return {
			x: b.x - padX,
			y: b.y - padY,
			width: b.width + padX * 2,
			height: b.height + padY * 2,
		};
	});

	const scale = $derived(
		Math.min((MAP_W - PAD * 2) / Math.max(1, bounds.width), (MAP_H - PAD * 2) / Math.max(1, bounds.height)),
	);

	const offsetX = $derived((MAP_W - bounds.width * scale) / 2 - bounds.x * scale);
	const offsetY = $derived((MAP_H - bounds.height * scale) / 2 - bounds.y * scale);

	const viewRect = $derived.by(() => {
		const worldLeft = -panX / zoom;
		const worldTop = -panY / zoom;
		const worldW = viewportW / zoom;
		const worldH = viewportH / zoom;
		return {
			x: worldLeft * scale + offsetX,
			y: worldTop * scale + offsetY,
			width: Math.max(12, worldW * scale),
			height: Math.max(10, worldH * scale),
		};
	});

	function moveToClient(clientX: number, clientY: number) {
		if (!boxEl) return;
		const rect = boxEl.getBoundingClientRect();
		const mx = clientX - rect.left;
		const my = clientY - rect.top;
		const worldX = (mx - offsetX) / scale;
		const worldY = (my - offsetY) / scale;
		onpan(viewportW / 2 - worldX * zoom, viewportH / 2 - worldY * zoom);
	}

	function onPointerDown(event: PointerEvent) {
		dragging = true;
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		moveToClient(event.clientX, event.clientY);
	}

	function onPointerMove(event: PointerEvent) {
		if (!dragging) return;
		moveToClient(event.clientX, event.clientY);
	}

	function onPointerUp(event: PointerEvent) {
		dragging = false;
		if ((event.currentTarget as HTMLElement).hasPointerCapture(event.pointerId)) {
			(event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
		}
	}
</script>

<div
	bind:this={boxEl}
	class="mm-wrap"
	role="region"
	aria-label="Canvas minimap"
	onpointerdown={onPointerDown}
	onpointermove={onPointerMove}
	onpointerup={onPointerUp}
>
	<svg width={MAP_W} height={MAP_H} viewBox={`0 0 ${MAP_W} ${MAP_H}`} class="mm-svg" aria-hidden="true">
		{#each routedEdges as re (re.edge.id)}
			<line
				x1={re.start.x * scale + offsetX}
				y1={re.start.y * scale + offsetY}
				x2={re.end.x * scale + offsetX}
				y2={re.end.y * scale + offsetY}
				class="mm-edge"
			/>
		{/each}

		{#each frames as frame (frame.id)}
			<rect
				x={frame.x * scale + offsetX}
				y={frame.y * scale + offsetY}
				width={Math.max(4, frame.width * scale)}
				height={Math.max(4, frame.height * scale)}
				rx="2"
				class="mm-frame"
				data-captured={Boolean(frame.captures?.dark || frame.captures?.light)}
			/>
		{/each}

		<rect
			x={viewRect.x}
			y={viewRect.y}
			width={viewRect.width}
			height={viewRect.height}
			rx="3"
			class="mm-view"
		/>
	</svg>
</div>

<style>
	.mm-wrap {
		position: absolute;
		right: 16px;
		bottom: 16px;
		z-index: 20;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-rail);
		box-shadow: var(--nv-shadow-float);
		overflow: hidden;
		cursor: grab;
		touch-action: none;
	}

	.mm-wrap:active {
		cursor: grabbing;
	}

	.mm-svg {
		display: block;
	}

	.mm-frame {
		fill: var(--nv-surface-2);
		stroke: var(--nv-border-strong);
		stroke-width: 0.75;
	}

	.mm-frame[data-captured='true'] {
		fill: var(--nv-surface);
		stroke: var(--nv-accent);
		stroke-opacity: 0.7;
	}

	.mm-edge {
		stroke: var(--nv-accent);
		stroke-opacity: 0.55;
		stroke-width: 1;
	}

	.mm-view {
		fill: var(--nv-accent-soft);
		stroke: var(--nv-accent);
		stroke-width: 1.4;
	}

	@media (max-width: 767px) {
		.mm-wrap {
			display: none;
		}
	}
</style>
