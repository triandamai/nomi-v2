<script lang="ts">
	import { ArrowUpRight, Pen, SquarePlus, Trash2, Undo2 } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';

	type Tool = 'pen' | 'arrow' | 'box';
	type Point = { x: number; y: number };
	type Stroke = { tool: Tool; points: Point[]; colour: string };

	type Props = {
		projectId: string;
		page: string;
		viewport: 'desktop' | 'mobile';
		onsend: (file: File) => void;
	};

	let { projectId, page, viewport, onsend }: Props = $props();

	const TOOLS = [
		{ id: 'pen', icon: Pen, label: m.canvas_draw_pen },
		{ id: 'arrow', icon: ArrowUpRight, label: m.canvas_draw_arrow },
		{ id: 'box', icon: SquarePlus, label: m.canvas_draw_box },
	] as const;
	const LINE_WIDTH = 3;
	const ARROW_HEAD = 12;

	let surface = $state<HTMLCanvasElement>();
	let width = $state(0);
	let height = $state(0);
	let tool = $state<Tool>('pen');
	let strokes = $state.raw<Stroke[]>([]);
	let current = $state.raw<Stroke | null>(null);
	let sending = $state(false);
	let failed = $state(false);

	function trace(context: CanvasRenderingContext2D, { tool, points, colour }: Stroke) {
		const [start, end] = [points[0], points[points.length - 1]];
		context.strokeStyle = colour;
		context.fillStyle = colour;
		context.lineWidth = LINE_WIDTH;
		context.lineCap = 'round';
		context.lineJoin = 'round';
		context.beginPath();
		if (tool === 'box') {
			context.rect(start.x, start.y, end.x - start.x, end.y - start.y);
		} else {
			context.moveTo(start.x, start.y);
			for (const point of points.length === 1 ? [{ x: start.x + 0.5, y: start.y + 0.5 }] : points.slice(1)) context.lineTo(point.x, point.y);
		}
		context.stroke();
		if (tool !== 'arrow') return;
		const angle = Math.atan2(end.y - start.y, end.x - start.x);
		context.beginPath();
		context.moveTo(end.x, end.y);
		for (const side of [-1, 1]) context.lineTo(end.x - ARROW_HEAD * Math.cos(angle + (side * Math.PI) / 6), end.y - ARROW_HEAD * Math.sin(angle + (side * Math.PI) / 6));
		context.fill();
	}

	$effect(() => {
		const context = surface?.getContext('2d');
		if (!surface || !context) return;
		const density = window.devicePixelRatio || 1;
		surface.width = Math.round(width * density);
		surface.height = Math.round(height * density);
		context.scale(density, density);
		for (const stroke of current ? [...strokes, current] : strokes) trace(context, stroke);
	});

	const pointOf = (event: PointerEvent): Point => {
		const box = surface!.getBoundingClientRect();
		return { x: event.clientX - box.left, y: event.clientY - box.top };
	};

	function start(event: PointerEvent) {
		if (sending) return;
		failed = false;
		surface!.setPointerCapture(event.pointerId);
		current = { tool, points: [pointOf(event)], colour: getComputedStyle(surface!).getPropertyValue('--nv-danger').trim() };
	}

	function move(event: PointerEvent) {
		if (!current) return;
		current = { ...current, points: current.tool === 'pen' ? [...current.points, pointOf(event)] : [current.points[0], pointOf(event)] };
	}

	function finish() {
		if (current) strokes = [...strokes, current];
		current = null;
	}

	async function pageBehind(): Promise<ImageBitmap | null> {
		const response = await fetch(`/projects/${encodeURIComponent(projectId)}/preview-screenshot`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ route_path: page, viewport }),
		});
		if (!response.ok || !response.headers.get('content-type')?.includes('image/')) return null;
		return createImageBitmap(await response.blob());
	}

	async function picture(): Promise<Blob | null> {
		const canvas = document.createElement('canvas');
		canvas.width = Math.round(width);
		canvas.height = Math.round(height);
		const context = canvas.getContext('2d');
		if (!context) return null;
		const behind = await pageBehind().catch(() => null);
		if (behind) context.drawImage(behind, 0, 0, canvas.width, canvas.height);
		for (const stroke of strokes) trace(context, stroke);
		return new Promise((resolve) => canvas.toBlob(resolve, 'image/png'));
	}

	async function send() {
		if (sending || strokes.length === 0) return;
		sending = true;
		const blob = await picture().catch(() => null);
		sending = false;
		failed = !blob;
		if (blob) onsend(new File([blob], `${m.canvas_draw().toLowerCase()}-${Date.now()}.png`, { type: 'image/png' }));
	}
</script>

<div class="ps" bind:clientWidth={width} bind:clientHeight={height}>
	<canvas bind:this={surface} onpointerdown={start} onpointermove={move} onpointerup={finish} onpointercancel={finish}></canvas>
	<div class="ps-top">
		<div class="ps-bar" role="toolbar" aria-label={m.canvas_draw()}>
			{#each TOOLS as { id, icon, label } (id)}
				<button type="button" class="ps-tool" aria-pressed={tool === id} aria-label={label()} title={label()} onclick={() => (tool = id)}>
					<Icon {icon} size={15} />
				</button>
			{/each}
			{#if strokes.length > 0}
				<button type="button" class="ps-tool" aria-label={m.canvas_draw_undo()} title={m.canvas_draw_undo()} disabled={sending} onclick={() => (strokes = strokes.slice(0, -1))}>
					<Icon icon={Undo2} size={15} />
				</button>
				<button type="button" class="ps-tool" aria-label={m.canvas_draw_clear()} title={m.canvas_draw_clear()} disabled={sending} onclick={() => (strokes = [])}>
					<Icon icon={Trash2} size={15} />
				</button>
				<Button size="sm" variant="primary" loading={sending} onclick={() => void send()}>{m.canvas_ask_koda()}</Button>
			{/if}
		</div>
		{#if failed}<p class="ps-note" role="alert">{m.canvas_draw_failed()}</p>{/if}
	</div>
</div>

<style>
	.ps {
		position: absolute;
		inset: 0;
		z-index: 20;
		overflow: hidden;
	}

	canvas {
		display: block;
		width: 100%;
		height: 100%;
		cursor: crosshair;
		touch-action: none;
	}

	.ps-top {
		position: absolute;
		top: 12px;
		right: 8px;
		left: 8px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		pointer-events: none;
	}

	.ps-bar {
		display: flex;
		max-width: 100%;
		align-items: center;
		gap: 2px;
		padding: 4px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.ps-bar :global(.nv-btn) {
		margin-left: 4px;
	}

	.ps-tool {
		display: grid;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ps-tool[aria-pressed='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ps-tool:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: 1px;
	}

	@media (hover: hover) {
		.ps-tool:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ps-note {
		margin: 0;
		padding: 8px 12px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-md);
		background: var(--nv-elevated);
		color: var(--nv-danger);
		font-size: var(--nv-text-control);
		line-height: 1.4;
	}

	@media (max-width: 768px), (pointer: coarse) {
		.ps-tool {
			width: 44px;
			height: 44px;
		}

		.ps-bar :global(.nv-btn) {
			min-height: 44px;
			padding-inline: 12px;
		}
	}
</style>
