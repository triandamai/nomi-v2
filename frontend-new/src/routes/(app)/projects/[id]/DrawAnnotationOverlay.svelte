<script lang="ts">
	import { ArrowUpRight, Pen, Send, SquarePlus, Trash2, Undo2, X } from '@lucide/svelte';
	import Button from '$lib/ui/primitives/Button.svelte';

	type DrawTool = 'freehand' | 'arrow' | 'box';
	type Point = { x: number; y: number };
	type Stroke = {
		tool: DrawTool;
		points: Point[];
		color: string;
	};

	type Props = {
		projectId: string;
		routePath: string;
		viewport: 'desktop' | 'mobile';
		onSend: (file: File) => void;
		onClose: () => void;
	};

	let { projectId, routePath, viewport, onSend, onClose }: Props = $props();

	let stageEl = $state<HTMLDivElement | null>(null);
	let canvasEl = $state<HTMLCanvasElement | null>(null);
	let tool = $state<DrawTool>('freehand');
	let strokes = $state<Stroke[]>([]);
	let activeStroke = $state<Stroke | null>(null);
	let sending = $state(false);
	let sendNote = $state<string | null>(null);
	let width = $state(1);
	let height = $state(1);

	function resolveStrokeColor(): string {
		if (!canvasEl || typeof getComputedStyle !== 'function') return 'rgb(220, 38, 38)';
		const value = getComputedStyle(canvasEl).getPropertyValue('--nv-danger').trim();
		return value || 'rgb(220, 38, 38)';
	}

	function drawStroke(ctx: CanvasRenderingContext2D, stroke: Stroke) {
		if (stroke.points.length === 0) return;
		ctx.save();
		ctx.strokeStyle = stroke.color;
		ctx.fillStyle = stroke.color;
		ctx.lineWidth = 3;
		ctx.lineCap = 'round';
		ctx.lineJoin = 'round';

		const start = stroke.points[0];
		const end = stroke.points[stroke.points.length - 1];

		if (stroke.tool === 'freehand') {
			ctx.beginPath();
			ctx.moveTo(start.x, start.y);
			if (stroke.points.length === 1) {
				ctx.lineTo(start.x + 0.5, start.y + 0.5);
			} else {
				for (let i = 1; i < stroke.points.length; i += 1) {
					ctx.lineTo(stroke.points[i].x, stroke.points[i].y);
				}
			}
			ctx.stroke();
		} else if (stroke.tool === 'box') {
			ctx.strokeRect(start.x, start.y, end.x - start.x, end.y - start.y);
		} else if (stroke.tool === 'arrow') {
			ctx.beginPath();
			ctx.moveTo(start.x, start.y);
			ctx.lineTo(end.x, end.y);
			ctx.stroke();
			const angle = Math.atan2(end.y - start.y, end.x - start.x);
			const head = 12;
			ctx.beginPath();
			ctx.moveTo(end.x, end.y);
			ctx.lineTo(end.x - head * Math.cos(angle - Math.PI / 6), end.y - head * Math.sin(angle - Math.PI / 6));
			ctx.lineTo(end.x - head * Math.cos(angle + Math.PI / 6), end.y - head * Math.sin(angle + Math.PI / 6));
			ctx.closePath();
			ctx.fill();
		}

		ctx.restore();
	}

	function redraw() {
		if (!canvasEl) return;
		const ctx = canvasEl.getContext('2d');
		if (!ctx) return;
		const dpr = typeof window !== 'undefined' ? Math.max(1, window.devicePixelRatio || 1) : 1;
		canvasEl.width = Math.max(1, Math.round(width * dpr));
		canvasEl.height = Math.max(1, Math.round(height * dpr));
		ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
		ctx.clearRect(0, 0, width, height);
		for (const stroke of strokes) drawStroke(ctx, stroke);
		if (activeStroke) drawStroke(ctx, activeStroke);
	}

	$effect(() => {
		if (!stageEl || typeof ResizeObserver === 'undefined') return;
		const ro = new ResizeObserver((entries) => {
			const rect = entries[0]?.contentRect;
			if (!rect) return;
			width = Math.max(1, rect.width);
			height = Math.max(1, rect.height);
		});
		ro.observe(stageEl);
		return () => ro.disconnect();
	});

	$effect(() => {
		void width;
		void height;
		void strokes;
		void activeStroke;
		redraw();
	});

	function pointFromEvent(event: PointerEvent): Point {
		const rect = canvasEl?.getBoundingClientRect();
		if (!rect) return { x: 0, y: 0 };
		return {
			x: Math.min(rect.width, Math.max(0, event.clientX - rect.left)),
			y: Math.min(rect.height, Math.max(0, event.clientY - rect.top)),
		};
	}

	function onPointerDown(event: PointerEvent) {
		if (sending) return;
		sendNote = null;
		const target = event.currentTarget as HTMLElement;
		target.setPointerCapture?.(event.pointerId);
		const pt = pointFromEvent(event);
		activeStroke = { tool, points: [pt], color: resolveStrokeColor() };
	}

	function onPointerMove(event: PointerEvent) {
		if (!activeStroke) return;
		const pt = pointFromEvent(event);
		if (activeStroke.tool === 'freehand') {
			activeStroke = { ...activeStroke, points: [...activeStroke.points, pt] };
		} else {
			activeStroke = { ...activeStroke, points: [activeStroke.points[0], pt] };
		}
	}

	function onPointerUp(event: PointerEvent) {
		if (!activeStroke) return;
		const target = event.currentTarget as HTMLElement;
		if (target.hasPointerCapture?.(event.pointerId)) {
			target.releasePointerCapture(event.pointerId);
		}
		strokes = [...strokes, activeStroke];
		activeStroke = null;
	}

	function undo() {
		if (!strokes.length) return;
		strokes = strokes.slice(0, -1);
	}

	function clearAll() {
		strokes = [];
		activeStroke = null;
		sendNote = null;
	}

	async function loadBackgroundBitmap(): Promise<ImageBitmap | null> {
		try {
			const response = await fetch(`/projects/${encodeURIComponent(projectId)}/preview-screenshot`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ route_path: routePath, viewport }),
			});
			if (!response.ok) return null;
			const contentType = response.headers.get('content-type') ?? '';
			if (!contentType.includes('image/')) return null;
			const blob = await response.blob();
			if (typeof createImageBitmap !== 'function') return null;
			return await createImageBitmap(blob);
		} catch {
			return null;
		}
	}

	async function exportComposite(): Promise<Blob | null> {
		const out = document.createElement('canvas');
		const targetW = Math.max(1, Math.round(width));
		const targetH = Math.max(1, Math.round(height));
		out.width = targetW;
		out.height = targetH;
		const ctx = out.getContext('2d');
		if (!ctx) return null;

		const bitmap = await loadBackgroundBitmap();
		if (bitmap) {
			ctx.drawImage(bitmap, 0, 0, targetW, targetH);
			bitmap.close?.();
		}

		for (const stroke of strokes) drawStroke(ctx, stroke);

		return await new Promise<Blob | null>((resolve) => {
			out.toBlob((blob) => resolve(blob), 'image/png');
		});
	}

	async function handleSend() {
		if (sending || strokes.length === 0) return;
		sending = true;
		sendNote = null;
		try {
			const blob = await exportComposite();
			if (!blob) {
				sendNote = 'Could not capture your sketch. Try again.';
				return;
			}
			const file = new File([blob], `annotation-${Date.now()}.png`, { type: 'image/png' });
			onSend(file);
		} finally {
			sending = false;
		}
	}
</script>

<div class="da-overlay" bind:this={stageEl} aria-label="Draw annotations over preview">
	<canvas
		bind:this={canvasEl}
		class="da-canvas"
		style={`width: ${width}px; height: ${height}px;`}
		onpointerdown={onPointerDown}
		onpointermove={onPointerMove}
		onpointerup={onPointerUp}
		onpointercancel={onPointerUp}
	></canvas>

	<div class="da-controls-host">
		<div class="da-controls" role="toolbar" aria-label="Drawing tools">
			<div class="da-tools">
				<button type="button" class="da-tool" data-active={tool === 'freehand' ? 'true' : undefined} aria-pressed={tool === 'freehand'} aria-label="Freehand" onclick={() => (tool = 'freehand')}>
					<Pen size={15} strokeWidth={1.9} aria-hidden="true" />
				</button>
				<button type="button" class="da-tool" data-active={tool === 'arrow' ? 'true' : undefined} aria-pressed={tool === 'arrow'} aria-label="Arrow" onclick={() => (tool = 'arrow')}>
					<ArrowUpRight size={15} strokeWidth={1.9} aria-hidden="true" />
				</button>
				<button type="button" class="da-tool" data-active={tool === 'box' ? 'true' : undefined} aria-pressed={tool === 'box'} aria-label="Box" onclick={() => (tool = 'box')}>
					<SquarePlus size={15} strokeWidth={1.9} aria-hidden="true" />
				</button>
				<span class="da-sep" aria-hidden="true"></span>
				<button type="button" class="da-tool" aria-label="Undo" disabled={strokes.length === 0 || sending} onclick={undo}>
					<Undo2 size={15} strokeWidth={1.9} aria-hidden="true" />
				</button>
				<button type="button" class="da-tool" aria-label="Clear" disabled={strokes.length === 0 || sending} onclick={clearAll}>
					<Trash2 size={15} strokeWidth={1.9} aria-hidden="true" />
				</button>
			</div>

			<div class="da-actions">
				<Button variant="ghost" size="sm" ariaLabel="Cancel drawing" onclick={onClose}>
					<X size={14} strokeWidth={2} aria-hidden="true" />
					<span>Cancel</span>
				</Button>
				<Button variant="primary" size="sm" loading={sending} disabled={strokes.length === 0} onclick={handleSend}>
					<Send size={14} strokeWidth={2} aria-hidden="true" />
					<span>Send to Koda</span>
				</Button>
			</div>
		</div>
		{#if sendNote}
			<p class="da-note" role="alert">{sendNote}</p>
		{/if}
	</div>
</div>

<style>
	.da-overlay {
		position: absolute;
		inset: 0;
		z-index: 20;
		pointer-events: auto;
	}

	.da-canvas {
		display: block;
		width: 100%;
		height: 100%;
		cursor: crosshair;
		touch-action: none;
	}

	.da-controls-host {
		container-type: inline-size;
		position: absolute;
		top: 12px;
		left: 12px;
		right: 12px;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 8px;
		pointer-events: none;
	}

	.da-controls {
		pointer-events: auto;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 6px;
		border-radius: var(--nv-r-lg);
		background: color-mix(in oklab, var(--nv-elevated) 94%, transparent);
		backdrop-filter: blur(16px);
		border: 1px solid var(--nv-border-strong);
		box-shadow: var(--nv-shadow-float), var(--nv-specular);
	}

	.da-tools {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.da-actions {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.da-sep {
		width: 1px;
		height: 20px;
		background: var(--nv-border-strong);
		margin-inline: 2px;
	}

	.da-tool {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			opacity var(--nv-dur-fast) ease;
	}

	.da-tool[data-active='true'] {
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		border-color: color-mix(in oklab, var(--nv-danger) 35%, transparent);
	}

	.da-tool:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	@media (hover: hover) {
		.da-tool:hover:not(:disabled, [data-active='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.da-note {
		pointer-events: auto;
		margin: 0;
		padding: 6px 12px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
		font-size: var(--nv-text-meta);
		font-weight: 500;
	}

	@container (max-width: 440px) {
		.da-controls {
			width: 100%;
			flex-direction: column;
			align-items: stretch;
			padding: 8px;
		}

		.da-tools {
			justify-content: space-between;
		}

		.da-tool {
			width: 44px;
			height: 44px;
			border-radius: var(--nv-r-md);
		}

		.da-actions {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
			width: 100%;
		}

		.da-actions :global(.nv-btn) {
			min-height: 44px;
			width: 100%;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}
	}
</style>
