<script lang="ts">
	import { Check, Copy, Download, Moon, Palette, ShieldAlert, Sun, X } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import { m } from '$lib/paraglide/messages';
	import { MAX_ZOOM, MIN_ZOOM, type CanvasTool } from '$lib/design/designStudio';
	import {
		exportStudioSceneToSVG,
		getStudioTargetBounds,
		hitTestStudioScene,
		paintOpenPencilSceneCanvas,
		type StudioHitResult,
		type StudioSceneModel,
	} from '$lib/design/openPencilCanvas';
	import { loadStudioFonts } from '$lib/design/studioFonts';
	import { labelForElement, type SoraCanvasActivity } from '$lib/design/soraActivity';
	import { newestElement } from '$lib/design/liveDrawing';

	export type CanvasPin = {
		number: number;
		pagePath: string | null;
		elementId: string | null;
		x: number;
		y: number;
	};

	export type CanvasDirectionSlot = {
		id: string;
		slot: number;
		name: string;
	};

	type Props = {
		model: StudioSceneModel;
		sessionId?: string;
		tool?: CanvasTool;
		zoom?: number;
		panX?: number;
		panY?: number;
		selectedNodeId?: string | null;
		pins?: CanvasPin[];
		inspectorOpen?: boolean;
		soraActivity?: SoraCanvasActivity | null;
		themeOverride?: string | null;
		onThemeOverride?: (next: string | null) => void;
		directionSlots?: CanvasDirectionSlot[];
		selectedDirectionId?: string | null;
		showInlineRadios?: boolean;
		onSelectDirection?: (directionId: string) => void;
		singleArtboard?: boolean;
		activeFrameIndex?: number;
		loading?: boolean;
		errorTitle?: string;
		errorDetail?: string;
		onretry?: () => void;
		onhit?: (hit: StudioHitResult, at: { x: number; y: number }) => void;
		onpickDirection?: (directionId: string) => void;
		onpinclick?: (pin: CanvasPin) => void;
		onemptyclick?: () => void;
		onfontsready?: () => void;
	};

	let {
		model,
		sessionId,
		tool = 'select',
		zoom = $bindable(1),
		panX = $bindable(0),
		panY = $bindable(0),
		selectedNodeId = null,
		pins = [],
		inspectorOpen = $bindable(false),
		soraActivity = null,
		themeOverride = null,
		onThemeOverride,
		directionSlots = [],
		selectedDirectionId = null,
		showInlineRadios = false,
		onSelectDirection,
		singleArtboard = false,
		activeFrameIndex = 0,
		loading = false,
		errorTitle,
		errorDetail,
		onretry,
		onhit,
		onpickDirection,
		onpinclick,
		onemptyclick,
		onfontsready,
	}: Props = $props();

	const DRAG_THRESHOLD = 4;
	const WHEEL_ZOOM_FACTOR = 1.1;
	const FRAME_LABEL_GAP = 10;

	let canvasEl = $state<HTMLCanvasElement | null>(null);
	let hostEl = $state<HTMLElement | null>(null);
	let hoveredNodeId = $state<string | null>(null);
	let inspectorTab = $state<'layers' | 'tokens' | 'lint'>('layers');
	let copiedSvg = $state(false);
	let spaceHeld = $state(false);
	let size = $state({ w: 0, h: 0 });
	let soraDrift = $state(0);
	let assetTick = $state(0);
	let themeTick = $state(0);
	let isCompact = $state(false);
	let radioButtons = $state<Record<string, HTMLButtonElement | null>>({});
	const imageCache = new Map<string, HTMLImageElement>();

	const activePointers = new Map<number, { x: number; y: number }>();
	let pinchState: { dist: number; midX: number; midY: number; zoom: number; panX: number; panY: number } | null = null;
	let pointerDown = $state<{
		pointerId: number;
		x: number;
		y: number;
		originPanX: number;
		originPanY: number;
		moved: boolean;
	} | null>(null);

	let hoveredDirectionId = $state<string | null>(null);
	const panning = $derived(tool === 'move' || spaceHeld);
	const cursor = $derived(
		pointerDown?.moved
			? 'grabbing'
			: panning
				? 'grab'
				: tool === 'comment'
					? 'crosshair'
					: hoveredDirectionId
						? 'pointer'
						: 'default',
	);

	const hasThemeToggle = $derived(
		model.themes.some((t) => t.toLowerCase() === 'light') && model.themes.some((t) => t.toLowerCase() === 'dark'),
	);

	const inspectorTabs = $derived([
		{ value: 'layers', label: m.studio_inspector_frames({ count: model.frames.length }) },
		{ value: 'tokens', label: `${m.studio_openpencil_tokens()} (${model.variables.length})` },
		{ value: 'lint', label: m.studio_inspector_checks({ count: model.lintIssues.length }) },
	]);

	const singleFrameMode = $derived(singleArtboard || (size.w > 0 && size.w < 520));
	const clampedFrameIndex = $derived(
		model.frames.length > 0 ? Math.max(0, Math.min(activeFrameIndex, model.frames.length - 1)) : 0,
	);
	const activeFrame = $derived(
		singleFrameMode && model.frames.length > 1 ? (model.frames[clampedFrameIndex] ?? null) : null,
	);

	const useFrameRadios = $derived(
		showInlineRadios && !singleFrameMode && directionSlots.length >= 2 && model.frames.length >= directionSlots.length,
	);

	$effect(() => {
		if (typeof window === 'undefined') return;
		const mq = window.matchMedia('(max-width: 640px)');
		const sync = () => {
			isCompact = mq.matches;
		};
		sync();
		mq.addEventListener('change', sync);
		return () => mq.removeEventListener('change', sync);
	});

	$effect(() => {
		if (typeof document === 'undefined') return;
		const root = hostEl?.closest('[data-nv-root]') ?? document.documentElement;
		const observer = new MutationObserver(() => {
			themeTick += 1;
		});
		observer.observe(root, { attributes: true, attributeFilter: ['data-theme'] });
		return () => observer.disconnect();
	});

	const wantedFonts = $derived(JSON.stringify({ families: model.fontFamilies, faces: model.fontFaces }));

	$effect(() => {
		let stale = false;
		void loadStudioFonts(JSON.parse(wantedFonts)).then((loaded) => {
			if (!loaded || stale) return;
			onfontsready?.();
			assetTick += 1;
		});
		return () => {
			stale = true;
		};
	});

	$effect(() => {
		if (!soraActivity?.active) return;
		const timer = setInterval(() => {
			soraDrift += 1;
		}, 1400);
		return () => clearInterval(timer);
	});

	const FADE_MS = 280;
	const liveScreens = $derived(Object.keys(soraActivity?.drawing?.artboards ?? {}));
	let shownElements: Set<string> | null = null;
	const arrivedAt = new Map<string, number>();
	let fadeTick = $state(0);

	function elementsOnLiveScreens(): Array<{ id: string; parentId: string | null }> {
		return model.frames
			.filter((frame) => liveScreens.includes(frame.id))
			.flatMap((frame) => model.graph.flattenTree(frame.nodeId).map(({ node }) => ({ id: node.id, parentId: node.parentId })));
	}

	$effect(() => {
		if (liveScreens.length === 0) {
			shownElements = null;
			arrivedAt.clear();
			return;
		}
		const elements = elementsOnLiveScreens();
		const before = shownElements;
		shownElements = new Set(elements.map((element) => element.id));
		if (!before || window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		const now = performance.now();
		for (const { id, parentId } of elements) {
			const arrivesWithParent = parentId !== null && !before.has(parentId);
			if (!before.has(id) && !arrivesWithParent) arrivedAt.set(id, now);
		}
		if (arrivedAt.size === 0) return;
		let frame = requestAnimationFrame(function fade() {
			fadeTick = performance.now();
			if (arrivedAt.size > 0) frame = requestAnimationFrame(fade);
		});
		return () => cancelAnimationFrame(frame);
	});

	function fadeArrivals(): Array<{ node: { opacity: number }; prev: number }> {
		const faded: Array<{ node: { opacity: number }; prev: number }> = [];
		const now = performance.now();
		for (const [id, start] of arrivedAt) {
			const node = model.graph.getNode(id);
			const progress = (now - start) / FADE_MS;
			if (!node || progress >= 1) {
				arrivedAt.delete(id);
				continue;
			}
			faded.push({ node, prev: node.opacity });
			node.opacity *= 1 - (1 - progress) ** 3;
		}
		return faded;
	}

	function paint() {
		if (!canvasEl) return;
		const savedOpacity = fadeArrivals();
		const styles = hostEl ? getComputedStyle(hostEl) : null;
		const accentCss = styles?.getPropertyValue('--nv-accent').trim() || undefined;
		const componentCss = styles?.getPropertyValue('--nv-violet').trim() || undefined;
		const savedClips: Array<{ node: { clipsContent: boolean }; prev: boolean }> = [];
		const savedVisibility: Array<{ node: { visible: boolean }; prev: boolean }> = [];
		const enforceClip = (nodeId: string, isTopFrame: boolean) => {
			const node = model.graph.getNode(nodeId);
			if (!node) return;
			if (node.type === 'FRAME' || node.type === 'COMPONENT' || node.type === 'INSTANCE') {
				const hasTextChild = node.childIds.some((cid) => model.graph.getNode(cid)?.type === 'TEXT');
				if (isTopFrame || hasTextChild) {
					savedClips.push({ node, prev: node.clipsContent });
					node.clipsContent = true;
				}
			}
			for (const cid of node.childIds) {
				enforceClip(cid, false);
			}
		};
		try {
			for (const frame of model.frames) {
				const frameNode = model.graph.getNode(frame.nodeId);
				if (!frameNode) continue;
				if (activeFrame && frame.id !== activeFrame.id) {
					savedVisibility.push({ node: frameNode, prev: frameNode.visible });
					frameNode.visible = false;
					continue;
				}
				enforceClip(frame.nodeId, true);
			}
			paintOpenPencilSceneCanvas(canvasEl, model, {
				panX,
				panY,
				zoom,
				hoveredNodeId: panning ? null : hoveredNodeId,
				selectedNodeId,
				accentCss,
				componentCss,
				sessionId,
				imageCache,
				onImageLoad: () => {
					assetTick += 1;
				},
			});
		} finally {
			for (const entry of savedOpacity) entry.node.opacity = entry.prev;
			for (const entry of savedClips) entry.node.clipsContent = entry.prev;
			for (const entry of savedVisibility) entry.node.visible = entry.prev;
		}
	}

	$effect(() => {
		void size.w;
		void size.h;
		void assetTick;
		void themeTick;
		void fadeTick;
		void activeFrame;
		paint();
	});

	$effect(() => {
		if (!hostEl) return;
		const observer = new ResizeObserver(([entry]) => {
			size = { w: entry.contentRect.width, h: entry.contentRect.height };
		});
		observer.observe(hostEl);
		return () => observer.disconnect();
	});

	function world(e: { clientX: number; clientY: number }) {
		const rect = canvasEl!.getBoundingClientRect();
		const x = e.clientX - rect.left;
		const y = e.clientY - rect.top;
		return { x, y, worldX: (x - panX) / zoom, worldY: (y - panY) / zoom };
	}

	function directionForWorldPoint(worldX: number, worldY: number): CanvasDirectionSlot | null {
		if (directionSlots.length < 2) return null;
		for (let i = 0; i < model.frames.length; i += 1) {
			const f = model.frames[i];
			if (worldX >= f.x && worldX <= f.x + f.width && worldY >= f.y && worldY <= f.y + f.height) {
				return directionSlots[i] ?? null;
			}
		}
		return null;
	}

	function startPinch() {
		const pts = [...activePointers.values()];
		if (pts.length < 2) return;
		const [a, b] = pts;
		pinchState = {
			dist: Math.max(1, Math.hypot(b.x - a.x, b.y - a.y)),
			midX: (a.x + b.x) / 2,
			midY: (a.y + b.y) / 2,
			zoom,
			panX,
			panY,
		};
		pointerDown = null;
	}

	function handlePointerDown(e: PointerEvent) {
		if (!canvasEl) return;
		if (e.pointerType === 'mouse' && e.button !== 0 && e.button !== 1) return;
		canvasEl.setPointerCapture(e.pointerId);
		activePointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
		if (activePointers.size >= 2) {
			startPinch();
			return;
		}
		pointerDown = {
			pointerId: e.pointerId,
			x: e.clientX,
			y: e.clientY,
			originPanX: panX,
			originPanY: panY,
			moved: e.button === 1,
		};
	}

	function handlePointerMove(e: PointerEvent) {
		if (!canvasEl) return;
		if (activePointers.has(e.pointerId)) {
			activePointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
		}
		if (pinchState && activePointers.size >= 2) {
			const [a, b] = [...activePointers.values()];
			const dist = Math.max(1, Math.hypot(b.x - a.x, b.y - a.y));
			const midX = (a.x + b.x) / 2;
			const midY = (a.y + b.y) / 2;
			const rect = canvasEl.getBoundingClientRect();
			const startLocalX = pinchState.midX - rect.left;
			const startLocalY = pinchState.midY - rect.top;
			const localX = midX - rect.left;
			const localY = midY - rect.top;
			const worldX = (startLocalX - pinchState.panX) / pinchState.zoom;
			const worldY = (startLocalY - pinchState.panY) / pinchState.zoom;
			const nextZoom =
				Math.round(Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, pinchState.zoom * (dist / pinchState.dist))) * 100) / 100;
			panX = localX - worldX * nextZoom;
			panY = localY - worldY * nextZoom;
			zoom = nextZoom;
			return;
		}
		if (pointerDown && pointerDown.pointerId === e.pointerId) {
			const dx = e.clientX - pointerDown.x;
			const dy = e.clientY - pointerDown.y;
			if (!pointerDown.moved && Math.hypot(dx, dy) > DRAG_THRESHOLD) pointerDown.moved = true;
			if (pointerDown.moved) {
				panX = pointerDown.originPanX + dx;
				panY = pointerDown.originPanY + dy;
				return;
			}
		}
		if (panning || e.pointerType === 'touch') return;
		const at = world(e);
		hoveredNodeId = hitTestStudioScene(model, at.worldX, at.worldY)?.target.nodeId ?? null;
		hoveredDirectionId =
			tool === 'select' && onSelectDirection ? (directionForWorldPoint(at.worldX, at.worldY)?.id ?? null) : null;
	}

	function handlePointerUp(e: PointerEvent) {
		if (!canvasEl) return;
		if (canvasEl.hasPointerCapture(e.pointerId)) canvasEl.releasePointerCapture(e.pointerId);
		activePointers.delete(e.pointerId);
		if (pinchState) {
			if (activePointers.size < 2) {
				pinchState = null;
				const remaining = activePointers.entries().next().value as [number, { x: number; y: number }] | undefined;
				if (remaining) {
					pointerDown = {
						pointerId: remaining[0],
						x: remaining[1].x,
						y: remaining[1].y,
						originPanX: panX,
						originPanY: panY,
						moved: true,
					};
				}
			}
			return;
		}
		const wasDrag = pointerDown?.moved ?? false;
		pointerDown = null;
		if (wasDrag || panning) return;

		const at = world(e);
		if (
			activeFrame &&
			(at.worldX < activeFrame.x ||
				at.worldX > activeFrame.x + activeFrame.width ||
				at.worldY < activeFrame.y ||
				at.worldY > activeFrame.y + activeFrame.height)
		) {
			onemptyclick?.();
			return;
		}
		if (tool === 'select' && onSelectDirection) {
			const pickedSlot = directionForWorldPoint(at.worldX, at.worldY);
			if (pickedSlot) onSelectDirection(pickedSlot.id);
		}
		const hit = hitTestStudioScene(model, at.worldX, at.worldY);
		if (!hit) {
			onemptyclick?.();
			return;
		}
		if (hit.target.kind === 'direction-cta' && hit.target.directionId) {
			onpickDirection?.(hit.target.directionId);
			return;
		}
		onhit?.(hit, { x: at.x, y: at.y });
	}

	function handlePointerCancel(e: PointerEvent) {
		if (canvasEl?.hasPointerCapture(e.pointerId)) canvasEl.releasePointerCapture(e.pointerId);
		activePointers.delete(e.pointerId);
		if (activePointers.size < 2) pinchState = null;
		if (pointerDown?.pointerId === e.pointerId) pointerDown = null;
	}

	function handlePointerLeave() {
		hoveredNodeId = null;
		hoveredDirectionId = null;
	}

	function handleWheel(e: WheelEvent) {
		e.preventDefault();
		if (e.ctrlKey || e.metaKey) {
			const at = world(e);
			const next =
				Math.round(
					Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom * (e.deltaY < 0 ? WHEEL_ZOOM_FACTOR : 1 / WHEEL_ZOOM_FACTOR))) *
						100,
				) / 100;
			panX = at.x - at.worldX * next;
			panY = at.y - at.worldY * next;
			zoom = next;
		} else {
			panX -= e.shiftKey ? e.deltaY : e.deltaX;
			panY -= e.shiftKey ? 0 : e.deltaY;
		}
	}

	function typing(target: EventTarget | null) {
		const el = target as HTMLElement | null;
		const tag = el?.tagName?.toLowerCase();
		return tag === 'input' || tag === 'textarea' || tag === 'select' || !!el?.isContentEditable;
	}

	function keydown(e: KeyboardEvent) {
		if (e.code === 'Space' && !typing(e.target)) {
			if (!spaceHeld) spaceHeld = true;
			e.preventDefault();
		}
	}

	function keyup(e: KeyboardEvent) {
		if (e.code === 'Space') spaceHeld = false;
	}

	function handleRadioKeydown(event: KeyboardEvent, idx: number) {
		if (directionSlots.length < 2) return;
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % directionSlots.length;
		} else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + directionSlots.length) % directionSlots.length;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		const targetSlot = directionSlots[nextIdx];
		if (!targetSlot) return;
		onSelectDirection?.(targetSlot.id);
		radioButtons[targetSlot.id]?.focus();
	}

	const frameDecorations = $derived(
		errorTitle
			? []
			: model.frames.flatMap((frame, idx) => {
					if (activeFrame && frame.id !== activeFrame.id) return [];
					const dirSlot = directionSlots[idx] ?? null;
					const chosen = Boolean(dirSlot && selectedDirectionId === dirSlot.id);
					return [
						{
							id: frame.id,
							title: frame.title,
							left: panX + frame.x * zoom,
							top: panY + frame.y * zoom,
							labelTop: panY + frame.y * zoom - FRAME_LABEL_GAP,
							width: frame.width * zoom,
							height: frame.height * zoom,
							dirSlot,
							chosen,
							idx,
						},
					];
				}),
	);

	const placedPins = $derived(
		errorTitle
			? []
			: pins.flatMap((pin) => {
					const bounds = getStudioTargetBounds(model, pin.pagePath, pin.elementId);
					if (!bounds) return [];
					const rawLeft = panX + (bounds.x + bounds.width * pin.x) * zoom;
					const rawTop = panY + (bounds.y + bounds.height * pin.y) * zoom;
					if (activeFrame) {
						const afLeft = panX + activeFrame.x * zoom;
						const afTop = panY + activeFrame.y * zoom;
						const afRight = afLeft + activeFrame.width * zoom;
						const afBottom = afTop + activeFrame.height * zoom;
						if (rawLeft < afLeft - 2 || rawLeft > afRight + 2 || rawTop < afTop - 2 || rawTop > afBottom + 2) {
							return [];
						}
					}
					const fLeft = panX + bounds.x * zoom;
					const fTop = panY + bounds.y * zoom;
					const fRight = fLeft + bounds.width * zoom;
					const fBottom = fTop + bounds.height * zoom;
					const pad = 6;
					const pinSize = 24;
					const left =
						fRight - fLeft > pinSize + pad * 2
							? Math.max(fLeft + pad, Math.min(rawLeft, fRight - pinSize - pad))
							: fLeft + Math.max(0, (fRight - fLeft - pinSize) / 2);
					const top =
						fBottom - fTop > pinSize + pad * 2
							? Math.max(fTop + pad, Math.min(rawTop, fBottom - pinSize - pad))
							: fTop + Math.max(0, (fBottom - fTop - pinSize) / 2);
					return [
						{
							pin,
							left,
							top,
						},
					];
				}),
	);

	const soraCursor = $derived.by(() => {
		if (!soraActivity?.active || errorTitle) return null;
		const { drawing } = soraActivity;
		const element = drawing ? newestElement(drawing, activeFrame?.id ?? null) : null;
		if (drawing && !element) return null;
		const targetId = element ? (element.id ?? null) : soraActivity.targetId;
		const label = element ? labelForElement(element) : soraActivity.label;
		const vw = size.w || 320;
		const vh = size.h || 240;
		const clampPos = (
			rawX: number,
			rawY: number,
			label: string,
			box: { left: number; top: number; width: number; height: number } | null,
		) => {
			const topPad = Math.min(40, Math.max(8, vh - 120));
			const bottomPad = isCompact ? 128 : 104;
			const maxY = Math.max(topPad, vh - bottomPad);
			const y = Math.max(topPad, Math.min(rawY, maxY));
			const flipX = rawX > vw * 0.55;
			if (flipX) {
				const maxRightX = Math.max(8, vw - 26);
				const x = Math.max(Math.min(maxRightX, 120), Math.min(rawX, maxRightX));
				const maxWidth = Math.max(96, Math.min(vw - 16, x + 10));
				return { x, y, flipX, maxWidth, label, box };
			}
			const x = Math.max(8, Math.min(rawX, Math.max(8, vw - Math.min(168, vw - 16))));
			const maxWidth = Math.max(96, vw - x - 8);
			return { x, y, flipX, maxWidth, label, box };
		};
		const bounds = targetId ? getStudioTargetBounds(model, null, targetId) : null;
		if (bounds) {
			const overlapsChosen = frameDecorations.some(
				(f) => f.chosen && f.id === targetId,
			);
			const box = overlapsChosen
				? null
				: {
						left: panX + bounds.x * zoom,
						top: panY + bounds.y * zoom,
						width: Math.max(24, bounds.width * zoom),
						height: Math.max(24, bounds.height * zoom),
					};
			return clampPos(
				panX + (bounds.x + bounds.width * 0.62) * zoom,
				panY + (bounds.y + bounds.height * 0.42) * zoom,
				label || 'Designing…',
				box,
			);
		}
		const step = soraActivity.tick + soraDrift;
		const pool = activeFrame ? [activeFrame] : model.frames;
		const frame = pool[step % Math.max(1, pool.length)];
		const phase = step * 1.15;
		if (frame) {
			const fx = frame.x + frame.width * (0.28 + 0.44 * (0.5 + 0.5 * Math.sin(phase)));
			const fy = frame.y + frame.height * (0.22 + 0.48 * (0.5 + 0.5 * Math.cos(phase * 0.85)));
			return clampPos(panX + fx * zoom, panY + fy * zoom, label || 'Designing…', null);
		}
		return clampPos(
			vw * (0.35 + 0.3 * (0.5 + 0.5 * Math.sin(phase))),
			vh * (0.32 + 0.28 * (0.5 + 0.5 * Math.cos(phase * 0.8))),
			label || 'Designing…',
			null,
		);
	});

	function clipExportedSvg(rawSvg: string): string {
		if (!rawSvg || rawSvg.includes('<clipPath')) return rawSvg;
		const frames = activeFrame ? [activeFrame] : model.frames;
		if (frames.length === 0) return rawSvg;
		const openEnd = rawSvg.indexOf('>');
		const closeStart = rawSvg.lastIndexOf('</svg>');
		if (openEnd === -1 || closeStart <= openEnd) return rawSvg;
		const defs = frames
			.map(
				(f, i) =>
					`<clipPath id="op-svg-clip-${i}" clipPathUnits="userSpaceOnUse"><rect x="${f.x}" y="${f.y}" width="${f.width}" height="${f.height}" rx="8" /></clipPath>`,
			)
			.join('');
		const clipId = 'op-svg-clip-0';
		const head = rawSvg.slice(0, openEnd + 1);
		const body = rawSvg.slice(openEnd + 1, closeStart);
		const tail = rawSvg.slice(closeStart);
		if (frames.length === 1) {
			return `${head}<defs>${defs}</defs><g clip-path="url(#${clipId})">${body}</g>${tail}`;
		}
		return `${head}<defs>${defs}</defs>${body}${tail}`;
	}

	async function copySceneSvg() {
		const raw = exportStudioSceneToSVG(model);
		if (!raw) return;
		const svg = clipExportedSvg(raw);
		try {
			await navigator.clipboard.writeText(svg);
			copiedSvg = true;
			setTimeout(() => {
				copiedSvg = false;
			}, 2000);
		} catch {
			copiedSvg = false;
		}
	}

	function downloadSceneSvg() {
		const raw = exportStudioSceneToSVG(model);
		if (!raw) return;
		const svg = clipExportedSvg(raw);
		const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
		const a = document.createElement('a');
		a.href = url;
		a.download = `design-${model.pageId || 'canvas'}.svg`;
		a.click();
		URL.revokeObjectURL(url);
	}
</script>

<svelte:window onkeydown={keydown} onkeyup={keyup} onblur={() => (spaceHeld = false)} />

{#snippet inspectorContent()}
	{#if isCompact && hasThemeToggle && onThemeOverride}
		<div class="op-theme-row">
			<Button
				variant={themeOverride === 'light' ? 'primary' : 'secondary'}
				size="md"
				width="full"
				onclick={() => onThemeOverride(themeOverride === 'light' ? null : 'light')}
			>
				<Icon icon={Sun} size={15} />
				<span>{m.studio_theme_light()}</span>
			</Button>
			<Button
				variant={themeOverride === 'dark' ? 'primary' : 'secondary'}
				size="md"
				width="full"
				onclick={() => onThemeOverride(themeOverride === 'dark' ? null : 'dark')}
			>
				<Icon icon={Moon} size={15} />
				<span>{m.studio_theme_dark()}</span>
			</Button>
		</div>
	{/if}
	<div class="op-tabs" role="tablist" aria-label={m.studio_inspector()}>
		{#each inspectorTabs as tab (tab.value)}
			<button
				type="button"
				role="tab"
				class="op-tab"
				aria-selected={inspectorTab === tab.value}
				onclick={() => {
					if (tab.value === 'layers' || tab.value === 'tokens' || tab.value === 'lint') inspectorTab = tab.value;
				}}
			>
				<span class="op-tab-label">{tab.label}</span>
			</button>
		{/each}
	</div>
	<div class="op-inspector-body" data-nv-scroll>
		{#if inspectorTab === 'tokens'}
			{#if model.variables.length === 0}
				<p class="op-empty">{m.studio_inspector_no_tokens()}</p>
			{:else}
				<ul class="op-rows">
					{#each model.variables as v (v.id)}
						<li class="op-row">
							{#if v.type === 'COLOR'}
								<span class="op-chip" style:background-color={v.cssValue}></span>
							{:else}
								<span class="op-icon-muted"><Icon icon={Palette} size={14} /></span>
							{/if}
							<span class="op-row-name">{v.name}</span>
							<code class="op-mono">{v.cssValue}</code>
						</li>
					{/each}
				</ul>
			{/if}
		{:else if inspectorTab === 'layers'}
			<ul class="op-rows">
				{#each model.frames as frame (frame.id)}
					<li class="op-row">
						<span class="op-row-name">{frame.title}</span>
						<code class="op-mono">{Math.round(frame.width)} × {Math.round(frame.height)}</code>
					</li>
				{/each}
			</ul>
		{:else if model.lintIssues.length === 0}
			<p class="op-empty">{m.studio_inspector_no_issues()}</p>
		{:else}
			<ul class="op-rows">
				{#each model.lintIssues as issue (`${issue.nodeId}-${issue.ruleId}`)}
					<li class="op-row op-row-issue">
						<span class="op-icon-muted"><Icon icon={ShieldAlert} size={14} /></span>
						<span class="op-issue-text">{issue.message}</span>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
{/snippet}

<div bind:this={hostEl} class="op-viewer" data-nv-dot-canvas>
	<canvas
		bind:this={canvasEl}
		class="op-canvas"
		style:cursor
		onpointerdown={handlePointerDown}
		onpointermove={handlePointerMove}
		onpointerup={handlePointerUp}
		onpointercancel={handlePointerCancel}
		onpointerleave={handlePointerLeave}
		onwheel={handleWheel}
		data-testid="openpencil-canvas"
		data-tool={tool}
		aria-label={m.studio_canvas_openpencil()}
	></canvas>

	<svg class="op-clip-defs" aria-hidden="true" width="0" height="0" focusable="false">
		<defs>
			{#each frameDecorations as item (item.id)}
				<clipPath id={`op-frame-clip-${item.idx}`} clipPathUnits="userSpaceOnUse">
					<rect
						x="0"
						y="0"
						width={Math.max(0, item.width)}
						height={Math.max(0, item.height)}
						rx={Math.max(0, Math.min(8, item.width * 0.04))}
					/>
				</clipPath>
			{/each}
		</defs>
	</svg>

	<div class="op-overlay" aria-hidden="true">
		{#each frameDecorations as item (item.id)}
			<div
				class="op-frame-ring"
				data-chosen={item.chosen ? 'true' : undefined}
				data-hovered={hoveredDirectionId === item.dirSlot?.id && !item.chosen ? 'true' : undefined}
				style:left={`${item.left}px`}
				style:top={`${item.top}px`}
				style:width={`${item.width}px`}
				style:height={`${item.height}px`}
				style:clip-path={`url(#op-frame-clip-${item.idx})`}
			></div>
			{#if !useFrameRadios}
				<span
					class="op-frame-label"
					style:left={`${item.left}px`}
					style:top={`${item.labelTop}px`}
					style:max-width={`${Math.max(48, item.width)}px`}
				>
					{item.title}
				</span>
			{/if}
		{/each}
		{#if soraCursor?.box}
			<div
				class="op-sora-box"
				style:transform={`translate3d(${soraCursor.box.left}px, ${soraCursor.box.top}px, 0)`}
				style:width={`${soraCursor.box.width}px`}
				style:height={`${soraCursor.box.height}px`}
			></div>
		{/if}
		{#if soraCursor}
			<div
				class="op-sora-cursor"
				data-testid="sora-live-cursor"
				data-flip-x={soraCursor.flipX ? 'true' : undefined}
				style:max-width={`${Math.round(soraCursor.maxWidth)}px`}
				style:transform={soraCursor.flipX
					? `translate3d(${soraCursor.x}px, ${soraCursor.y}px, 0) translateX(calc(-100% + 18px))`
					: `translate3d(${soraCursor.x}px, ${soraCursor.y}px, 0)`}
			>
				<svg class="op-sora-pointer" width="18" height="20" viewBox="0 0 18 20" fill="none">
					<path
						d="M1.5 1.5L16.2 9.4L9.7 11.4L6.8 18.2L1.5 1.5Z"
						fill="var(--nv-accent)"
						stroke="var(--nv-surface)"
						stroke-width="1.5"
						stroke-linejoin="round"
					/>
				</svg>
				<span class="op-sora-pill">
					<Mascot agent="sora" size={16} live={false} />
					<strong class="op-sora-name">Sora</strong>
					<span class="op-sora-label">{soraCursor.label}</span>
				</span>
			</div>
		{/if}
	</div>

	{#if useFrameRadios}
		<div class="op-radio-layer" role="radiogroup" aria-label={m.studio_direction_picker_label()}>
			{#each frameDecorations as item (item.id)}
				{#if item.dirSlot}
					{@const slot = item.dirSlot}
					<button
						bind:this={radioButtons[slot.id]}
						type="button"
						role="radio"
						aria-checked={item.chosen}
						tabindex={item.chosen ? 0 : -1}
						data-testid={`direction-card-${slot.slot}`}
						data-chosen={item.chosen ? 'true' : undefined}
						data-hovered={hoveredDirectionId === slot.id && !item.chosen ? 'true' : undefined}
						class="op-frame-radio"
						style:left={`${item.left}px`}
						style:top={`${item.labelTop}px`}
						style:max-width={`${Math.max(120, item.width)}px`}
						onclick={() => onSelectDirection?.(slot.id)}
						onkeydown={(event) => handleRadioKeydown(event, item.idx)}
					>
						<span class="op-radio-dot" data-chosen={item.chosen ? 'true' : undefined} aria-hidden="true"></span>
						<span class="op-radio-slot">{m.studio_direction_slot({ number: String(slot.slot) })}</span>
						{#if item.width >= 210}
							<span class="op-radio-name">{slot.name}</span>
						{/if}
					</button>
				{/if}
			{/each}
		</div>
	{/if}

	{#each placedPins as placed (placed.pin.number)}
		<button
			type="button"
			class="op-pin"
			style:left={`${placed.left}px`}
			style:top={`${placed.top}px`}
			aria-label={m.studio_pin_label({ number: placed.pin.number })}
			onclick={() => onpinclick?.(placed.pin)}
		>
			{placed.pin.number}
		</button>
	{/each}

	{#if loading}
		<div class="op-status-layer" role="status" aria-busy="true">
			<div class="op-loading-card">
				<div class="op-loading-head">
					<Mascot agent="sora" size={20} live mood="thinking" />
					<span class="op-loading-title">{m.studio_pen_loading()}</span>
				</div>
				<Skeleton shape="card" height="124px" />
				<Skeleton shape="line" width="72%" height="12px" />
			</div>
		</div>
	{:else if errorTitle}
		<div class="op-status-layer">
			<div class="op-error-card">
				<StateBanner
					kind="error"
					title={errorTitle}
					detail={errorDetail}
					actionLabel={onretry ? m.studio_pen_retry() : undefined}
					onAction={onretry}
				/>
			</div>
		</div>
	{/if}

	{#if inspectorOpen && !isCompact}
		<aside class="op-inspector" aria-label={m.studio_inspector()} data-testid="openpencil-inspector">
			<div class="op-inspector-head">
				<strong class="op-inspector-title">{m.studio_inspector()}</strong>
				<div class="op-inspector-actions">
					<Button
						variant="ghost"
						size="sm"
						iconOnly
						ariaLabel={copiedSvg ? m.copy_done() : m.studio_openpencil_copy_svg()}
						onclick={() => void copySceneSvg()}
					>
						<Icon icon={copiedSvg ? Check : Copy} size={15} />
					</Button>
					<Button
						variant="ghost"
						size="sm"
						iconOnly
						ariaLabel={m.studio_openpencil_export_svg()}
						onclick={downloadSceneSvg}
					>
						<Icon icon={Download} size={15} />
					</Button>
					<Button
						variant="ghost"
						size="sm"
						iconOnly
						ariaLabel={m.studio_inspector_close()}
						onclick={() => (inspectorOpen = false)}
					>
						<Icon icon={X} size={15} />
					</Button>
				</div>
			</div>
			{@render inspectorContent()}
		</aside>
	{/if}

	{#if isCompact}
		<Dialog bind:open={inspectorOpen} title={m.studio_inspector()} size="sm">
			<div class="op-sheet-inspector" data-testid="openpencil-inspector">
				{@render inspectorContent()}
			</div>
			{#snippet footer()}
				<div class="op-sheet-foot">
					<Button variant="secondary" size="md" width="full" onclick={() => void copySceneSvg()}>
						<Icon icon={copiedSvg ? Check : Copy} size={15} />
						<span>{copiedSvg ? m.copy_done() : m.studio_openpencil_copy_svg()}</span>
					</Button>
					<Button variant="primary" size="md" width="full" onclick={downloadSceneSvg}>
						<Icon icon={Download} size={15} />
						<span>{m.studio_openpencil_export_svg()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>
	{/if}
</div>

<style>
	.op-viewer {
		position: relative;
		flex: 1;
		min-height: 0;
		width: 100%;
		height: 100%;
		overflow: hidden;
	}

	.op-canvas {
		display: block;
		width: 100%;
		height: 100%;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;
	}

	.op-clip-defs {
		position: absolute;
		width: 0;
		height: 0;
		overflow: hidden;
		pointer-events: none;
	}

	.op-overlay {
		position: absolute;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
	}

	.op-frame-ring {
		position: absolute;
		box-sizing: border-box;
		overflow: hidden;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		box-shadow: var(--nv-shadow-card);
		transition: border-color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.op-frame-ring[data-hovered='true'] {
		border: 1.5px solid color-mix(in oklab, var(--nv-accent) 55%, var(--nv-border-strong));
		box-shadow: var(--nv-shadow-float);
	}

	.op-frame-ring[data-chosen='true'] {
		border: 1.5px solid var(--nv-accent);
		box-shadow: var(--nv-shadow-card);
	}

	.op-frame-label {
		position: absolute;
		transform: translateY(-100%);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		line-height: 1.35;
		color: var(--nv-text-2);
	}

	.op-radio-layer {
		position: absolute;
		inset: 0;
		z-index: 6;
		pointer-events: none;
		overflow: hidden;
	}

	.op-frame-radio {
		position: absolute;
		display: inline-flex;
		align-items: center;
		gap: 7px;
		min-height: 30px;
		padding: 3px 8px 3px 4px;
		transform: translateY(-100%);
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		font: 500 var(--nv-text-control) / 1.2 inherit;
		white-space: nowrap;
		cursor: pointer;
		pointer-events: auto;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.op-frame-radio[data-chosen='true'] {
		color: var(--nv-text);
		font-weight: 600;
	}

	@media (hover: hover) and (pointer: fine) {
		.op-frame-radio:hover,
		.op-frame-radio[data-hovered='true'] {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.op-radio-dot {
		display: inline-flex;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 1.5px solid var(--nv-input-border);
		background: var(--nv-surface);
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.op-radio-dot[data-chosen='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.op-radio-dot[data-chosen='true']::after {
		content: '';
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-ink);
	}

	.op-radio-slot {
		flex-shrink: 0;
	}

	.op-radio-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		font-weight: 400;
		color: var(--nv-text-3);
	}

	.op-pin {
		position: absolute;
		z-index: 7;
		display: grid;
		place-items: center;
		min-width: 24px;
		height: 24px;
		padding-inline: 5px;
		transform: translate(0, 0);
		border: 2px solid var(--nv-surface);
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font: 600 var(--nv-text-meta) / 1 inherit;
		font-variant-numeric: tabular-nums;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		box-shadow: var(--nv-shadow-card);
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.op-pin::after {
		content: '';
		position: absolute;
		inset: -8px;
	}

	.op-pin:active {
		transform: scale(0.95);
	}

	.op-status-layer {
		position: absolute;
		inset: 0;
		z-index: 12;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 20px;
		pointer-events: none;
	}

	.op-loading-card,
	.op-error-card {
		width: min(420px, 100%);
		pointer-events: auto;
	}

	.op-loading-card {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 18px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow);
	}

	.op-loading-head {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.op-loading-title {
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text);
	}

	.op-inspector {
		position: absolute;
		top: 12px;
		right: 12px;
		bottom: 76px;
		z-index: 20;
		display: flex;
		flex-direction: column;
		width: min(372px, calc(100% - 24px));
		overflow: hidden;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-lg);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
	}

	.op-inspector-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 10px 10px 10px 14px;
		border-bottom: 1px solid var(--nv-border);
	}

	.op-inspector-title {
		font-size: var(--nv-text-control);
		font-weight: 600;
		color: var(--nv-text);
	}

	.op-inspector-actions {
		display: flex;
		align-items: center;
		gap: 2px;
	}

	.op-tabs {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 8px 10px;
		border-bottom: 1px solid var(--nv-border);
		overflow-x: auto;
		scrollbar-width: none;
	}

	.op-tab {
		display: inline-flex;
		flex: 0 0 auto;
		align-items: center;
		justify-content: center;
		min-width: 0;
		min-height: 38px;
		padding-inline: 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font: 500 var(--nv-text-meta) / 1.2 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.op-tab[aria-selected='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: 600;
	}

	.op-tab-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	@media (hover: hover) and (pointer: fine) {
		.op-tab:hover:not([aria-selected='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.op-inspector-body {
		flex: 1;
		overflow-y: auto;
		padding: 8px 10px;
	}

	.op-sheet-inspector {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.op-theme-row {
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: minmax(0, 1fr);
		gap: 8px;
		padding-bottom: 4px;
	}

	.op-sheet-foot {
		display: grid;
		width: 100%;
		grid-auto-flow: column;
		grid-auto-columns: minmax(0, 1fr);
		gap: 8px;
	}

	.op-rows {
		display: flex;
		flex-direction: column;
		gap: 2px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.op-row {
		display: flex;
		align-items: center;
		gap: 8px;
		min-height: 36px;
		padding: 6px 8px;
		border-radius: var(--nv-r-sm);
	}

	.op-row-issue {
		align-items: flex-start;
	}

	.op-row-name {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		color: var(--nv-text);
	}

	.op-issue-text {
		flex: 1;
		min-width: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.op-chip {
		width: 14px;
		height: 14px;
		flex-shrink: 0;
		border-radius: 4px;
		border: 1px solid var(--nv-border-strong);
	}

	.op-mono {
		flex-shrink: 0;
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.op-icon-muted {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.op-empty {
		margin: 0;
		padding: 12px 8px;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.op-sora-box {
		position: absolute;
		top: 0;
		left: 0;
		border: 1.5px dashed var(--nv-accent);
		border-radius: var(--nv-r-xs);
		background: var(--nv-accent-soft);
	}

	.op-sora-cursor {
		position: absolute;
		top: 0;
		left: 0;
		z-index: 15;
		box-sizing: border-box;
		display: inline-flex;
		max-width: calc(100% - 16px);
		align-items: flex-start;
		gap: 4px;
	}

	.op-sora-cursor[data-flip-x='true'] {
		flex-direction: row-reverse;
	}

	.op-sora-pointer {
		flex-shrink: 0;
	}

	.op-sora-pill {
		margin-top: 12px;
		display: inline-flex;
		flex: 0 1 auto;
		min-width: 0;
		max-width: calc(100% - 22px);
		overflow: hidden;
		align-items: center;
		gap: 6px;
		padding: 4px 10px 4px 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-meta);
		line-height: 1.3;
		white-space: nowrap;
		box-shadow: var(--nv-shadow-float);
	}

	.op-sora-name {
		flex-shrink: 0;
		font-weight: 600;
	}

	.op-sora-label {
		opacity: 0.92;
		min-width: 0;
		max-width: min(160px, 42vw);
		overflow: hidden;
		text-overflow: ellipsis;
	}

	@media (prefers-reduced-motion: no-preference) {
		.op-sora-cursor {
			will-change: transform;
			transition: transform var(--nv-dur-sheet) var(--nv-ease-out);
		}

		.op-sora-box {
			transition: transform var(--nv-dur-sheet) var(--nv-ease-out), opacity var(--nv-dur-base) var(--nv-ease-out);
			animation: op-sora-pulse 1.6s ease-in-out infinite;
		}
	}

	@keyframes op-sora-pulse {
		0%,
		100% {
			opacity: 0.95;
		}
		50% {
			opacity: 0.45;
		}
	}

	@media (max-width: 1023px) {
		.op-frame-radio {
			min-height: 38px;
		}
	}

	@media (max-width: 640px) {
		.op-row {
			min-height: 44px;
		}

		.op-tab {
			min-height: 44px;
		}
	}

	:global([data-nv-root][data-theme='light']) .op-pin,
	:global([data-nv-root][data-theme='light']) .op-sora-pill {
		background: var(--nv-accent-text);
	}

	@media (prefers-color-scheme: light) {
		:global([data-nv-root][data-theme='system']) .op-pin,
		:global([data-nv-root][data-theme='system']) .op-sora-pill {
			background: var(--nv-accent-text);
		}
	}
</style>
