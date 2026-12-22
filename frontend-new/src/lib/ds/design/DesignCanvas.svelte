<script lang="ts">
	import { untrack } from 'svelte';
	import { ArrowLeft, ArrowRight, BadgeCheck, ChevronDown, FileText, Hand, Image, Maximize2, MessageSquarePlus, Monitor, Moon, MousePointer2, Palette, PanelRight, RefreshCw, Smartphone, Sun, Tablet, ZoomIn, ZoomOut } from '@lucide/svelte';
	import { invalidateAll } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Menu from '$lib/ds/overlays/Menu.svelte';
	import OpenPencilViewer, { type CanvasPin } from '$lib/ds/design/OpenPencilViewer.svelte';
	import { buildStudioSceneModel, type StudioHitResult } from '$lib/design/openPencilCanvas';
	import { exportWithToasts } from '$lib/design/studioExport';
	import { connectChat } from '$lib/chat/events';
	import { applyChatEventToSora, createSoraTracker, type SoraCanvasActivity } from '$lib/design/soraActivity';
	import {
		CANVAS_ARTBOARD_WIDTHS,
		DEVICE_WIDTHS,
		STUDIO_PALETTE_PRESETS,
		activeDirectionForPreview,
		annotateMessage,
		annotationsOn,
		clampZoom,
		compareWith,
		elementPinDraft,
		elementsOnPage,
		feedbackDraft,
		fitZoom,
		highlightMessage,
		isPenPreview,
		loadPenDocument,
		openingDirection,
		modeMessage,
		pickDirectionMessage,
		pickVersion,
		previewUrl,
		readPreviewMessage,
		refineMessage,
		splitCanvasPages,
		toolForKey,
		versionsNewestFirst,
		zoomLabel,
		zoomStep,
		type CanvasTool,
		type Device,
		type FeedbackScope,
		type Selection,
		type PenLoad,
		type StudioApproval,
		type StudioDirection,
		type StudioDirectionSet,
		type StudioElement,
		type StudioElementKind,
		type StudioFeedback,
		type StudioPreview,
		type StudioSelectAndBuildOutcome,
		type StudioSwapPaletteOutcome,
	} from '$lib/design/designStudio';

	// The Design Studio: a chat's design directions, design system, and multi-page previews on an
	// interactive spatial canvas or single-page frame. Previews run in sandboxed frames with an
	// opaque origin; they only tell the Studio which [data-design-id] element was pointed at.
	type BrandKitOption = {
		id: string;
		name: string;
		is_default?: boolean;
		palette?: { bg?: string; ink?: string; accent?: string; surface?: string; muted?: string; border?: string };
	};
	let {
		sessionId,
		directions = null,
		previews,
		feedback: given,
		approval: approvedBefore,
		wanted = null,
		embedded = false,
		onrefresh,
		soraActivity: forcedSoraActivity,
		followFocus = null,
		onfocuschange,
		onuserinteract,
		brandKits = [],
	}: {
		sessionId: string;
		directions?: StudioDirectionSet | null;
		previews: StudioPreview[];
		feedback: StudioFeedback[];
		approval: StudioApproval | null;
		wanted?: string | null;
		embedded?: boolean;
		onrefresh?: () => Promise<void>;
		soraActivity?: SoraCanvasActivity | null;
		followFocus?: { panX?: number; panY?: number; zoom?: number; wx?: number; wy?: number } | null;
		onfocuschange?: (focus: { panX: number; panY: number; zoom: number; wx?: number; wy?: number }) => void;
		onuserinteract?: () => void;
		brandKits?: BrandKitOption[];
	} = $props();
	const data = $derived({ sessionId, directions, previews, wanted });
	const apiBase = $derived(`/chat/${sessionId}/api/design`);

	let soraTracker = $state(createSoraTracker());
	const soraActivity = $derived<SoraCanvasActivity | null>(
		forcedSoraActivity !== undefined ? forcedSoraActivity : soraTracker.state.active ? soraTracker.state : null
	);

	$effect(() => {
		// When the parent workspace passes `soraActivity` (even as null), it owns the single chat WebSocket
		// and handles refreshing; avoid opening a duplicate connection here.
		if (forcedSoraActivity !== undefined) return;
		const id = sessionId;
		if (!id || typeof WebSocket === 'undefined') return;
		return connectChat({
			sessionId: id,
			handlers: {
				opened(resumed) {
					if (!resumed) return;
					soraTracker = createSoraTracker();
					void refresh();
				},
				lost: () => {},
				event(ev) {
					const next = applyChatEventToSora(soraTracker, ev);
					soraTracker = next;
					if (next.shouldRefresh) void refresh();
				},
			},
		});
	});

	const ENTRY_PAGE = 'index.html';
	// The most characters in one piece of feedback (design_feedback::MAX_BODY_CHARS).
	const FEEDBACK_CHARS = 2000;
	// How much one wheel notch with Ctrl/⌘ zooms the frames canvas.
	const WHEEL_ZOOM_STEP = 0.1;
	// The least room above the design when the canvas fits it, for the frame names.
	const FIT_TOP = 32;
	// How far the comment popover stays from the stage's edges, and how big it is.
	const POPOVER_MARGIN = 16;
	const POPOVER_WIDTH = 300;
	const POPOVER_HEIGHT = 240;
	const DEVICES: { device: Device; icon: typeof Monitor; label: string }[] = [
		{ device: 'desktop', icon: Monitor, label: m.device_desktop() },
		{ device: 'tablet', icon: Tablet, label: m.studio_device_tablet() },
		{ device: 'phone', icon: Smartphone, label: m.device_phone() },
	];
	const KIND_LABELS: Record<StudioElementKind, string> = {
		section: m.studio_kind_section(),
		component: m.studio_kind_component(),
		element: m.studio_kind_element(),
	};

	// The version on screen: the one picked here, else the one the link asked for, else the newest.
	let pickedVersion = $state<number | null>(null);
	const current = $derived(pickVersion(data.previews, pickedVersion !== null ? String(pickedVersion) : data.wanted));
	const versions = $derived(versionsNewestFirst(data.previews));
	const newest = $derived(versions[0]?.version ?? null);
	const directionList = $derived(data.directions?.directions ?? []);
	const activeDirection = $derived(activeDirectionForPreview(data.directions, current));
	const splitPages = $derived(current ? splitCanvasPages(current.pages) : { systemPages: [], flowPages: [] });

	// The page the frame was sent to, and the page it says it is on (links inside it move it).
	let openedPage = $state(ENTRY_PAGE);
	let shownPage = $state(ENTRY_PAGE);
	const frameSrc = $derived(current ? previewUrl(current, openedPage) : null);
	const pageElements = $derived(current ? elementsOnPage(current, shownPage) : []);

	let device = $state<Device>('desktop');
	const frameWidth = $derived(DEVICE_WIDTHS[device] === null ? '100%' : `${DEVICE_WIDTHS[device]}px`);
	const canvasBoardWidth = $derived(CANVAS_ARTBOARD_WIDTHS[device]);

	// What a click on the canvas does: move pans, select picks, comment pins feedback (V, H, C).
	let tool = $state<CanvasTool>('select');
	const TOOLS: { tool: CanvasTool; icon: typeof Monitor; label: string; key: string }[] = [
		{ tool: 'move', icon: Hand, label: m.studio_tool_move(), key: 'H' },
		{ tool: 'select', icon: MousePointer2, label: m.studio_tool_select(), key: 'V' },
		{ tool: 'comment', icon: MessageSquarePlus, label: m.studio_tool_comment(), key: 'C' },
	];
	let selection = $state<Selection | null>(null);
	let frame = $state<HTMLIFrameElement | null>(null);
	let canvasFrames = $state<Record<string, HTMLIFrameElement | null>>({});

	type Mode = 'preview' | 'canvas' | 'feedback' | 'compare';
	let mode = $state<Mode>('canvas');
	const picking = $derived(tool !== 'move');

	// Spatial canvas state: zoom, pan, stage filter, and direct click-to-pin popover.
	let zoom = $state(1);
	let panX = $state(0);
	let panY = $state(0);
	let isPanning = $state(false);
	let panOrigin = $state<{ x: number; y: number; panX: number; panY: number } | null>(null);
	let viewportEl = $state<HTMLElement | null>(null);
	let stageEl = $state<HTMLElement | null>(null);
	let applyingFollow = false;
	$effect(() => {
		const target = followFocus;
		if (!target || !stageEl) return;
		applyingFollow = true;
		const nextZoom = typeof target.zoom === 'number' && Number.isFinite(target.zoom) ? clampZoom(target.zoom) : untrack(() => zoom);
		zoom = nextZoom;
		if (typeof target.wx === 'number' && Number.isFinite(target.wx) && typeof target.wy === 'number' && Number.isFinite(target.wy)) {
			const width = stageEl.clientWidth || 1200;
			const height = stageEl.clientHeight || 800;
			panX = width / 2 - target.wx * nextZoom;
			panY = height / 2 - target.wy * nextZoom;
		} else if (typeof target.panX === 'number' && Number.isFinite(target.panX) && typeof target.panY === 'number' && Number.isFinite(target.panY)) {
			panX = target.panX;
			panY = target.panY;
		}
		queueMicrotask(() => {
			applyingFollow = false;
		});
	});
	$effect(() => {
		const nextPanX = panX;
		const nextPanY = panY;
		const nextZoom = zoom;
		if (applyingFollow || !onfocuschange) return;
		untrack(() => onfocuschange({ panX: nextPanX, panY: nextPanY, zoom: nextZoom }));
	});
	function handleStagePointerMove(event: PointerEvent) {
		if (applyingFollow || !onfocuschange || !stageEl) return;
		const rect = stageEl.getBoundingClientRect();
		const wx = (event.clientX - rect.left - panX) / zoom;
		const wy = (event.clientY - rect.top - panY) / zoom;
		onfocuschange({ panX, panY, zoom, wx, wy });
	}
	let inspectorOpen = $state(false);
	let pinPopoverOpen = $state(false);
	// Where the comment was dropped, inside the stage; null puts the popover in its corner.
	let pinAt = $state<{ x: number; y: number } | null>(null);
	let pinWords = $state('');
	let pinInteraction = $state(false);

	// A version Sora drew as a .pen canvas is shown on the vector canvas; an older HTML one in frames.
	type CanvasEngine = 'openpencil' | 'frames';
	const canvasEngine = $derived<CanvasEngine>(current && !isPenPreview(current) ? 'frames' : 'openpencil');

	const canvasKey = $derived(current ? `${sessionId}:${current.version}` : null);
	const undrawn = $derived(current?.drawing ?? []);
	let themeOverride = $state<string | null>(null);
	let pen = $state<{ token: string; canvas: string | null; load: PenLoad } | null>(null);
	$effect(() => {
		const preview = current;
		if (!preview || canvasEngine !== 'openpencil' || pen?.token === preview.preview_token) return;
		const token = preview.preview_token;
		const canvas = canvasKey;
		const drawnSoFar = pen?.canvas === canvas && pen.load.state === 'ready' ? pen.load : null;
		if (!drawnSoFar) themeOverride = null;
		pen = { token, canvas, load: drawnSoFar ?? { state: 'loading' } };
		void loadPenDocument(preview).then((load) => {
			if (current?.preview_token !== token) return;
			if (load.state === 'failed' && drawnSoFar && preview.drawing?.length) return;
			pen = { token, canvas, load };
		});
	});
	const penLoad = $derived<PenLoad | null>(
		current && canvasEngine === 'openpencil' ? (pen?.token === current.preview_token ? pen.load : { state: 'loading' }) : null
	);
	const penJson = $derived(penLoad?.state === 'ready' ? penLoad.json : null);
	let fontsLoaded = $state(0);
	const openPencilModel = $derived.by(() => {
		void fontsLoaded;
		return buildStudioSceneModel({
			directions: directionList,
			preview: current,
			activeDirection,
			device,
			rawPenJson: penJson,
			themeOverride
		});
	});

	// What the canvas says in place of a .pen version it hasn't drawn.
	const penNotice = $derived<
		{ kind: 'loading' } | { kind: 'failed'; reason: 'unreachable' | 'unreadable'; status: number | null } | null
	>(
		!penLoad
			? null
			: penLoad.state === 'loading'
				? { kind: 'loading' }
				: penLoad.state === 'failed'
					? { kind: 'failed', reason: penLoad.reason, status: penLoad.status }
					: openPencilModel.penUnreadable
						? { kind: 'failed', reason: 'unreadable', status: null }
						: null
	);
	function retryPen() {
		pen = null;
	}

	let fittedFor = $state<string | null>(null);
	$effect(() => {
		const key = `${canvasKey ?? 'directions'}:${penJson ? 'pen' : 'scene'}:${openPencilModel.frames.length}`;
		if (canvasEngine !== 'openpencil' || !stageEl || fittedFor === key || openPencilModel.frames.length === 0) return;
		fittedFor = key;
		untrack(() => fitPen());
	});

	function fitPen() {
		const frames = openPencilModel.frames;
		if (!stageEl || frames.length === 0) return;
		const left = Math.min(...frames.map((f) => f.x));
		const top = Math.min(...frames.map((f) => f.y));
		const right = Math.max(...frames.map((f) => f.x + f.width));
		const bottom = Math.max(...frames.map((f) => f.y + f.height));
		const room = { w: stageEl.clientWidth || 1200, h: stageEl.clientHeight || 800 };
		zoom = Math.min(fitZoom(room.w, right - left), fitZoom(room.h, bottom - top));
		panX = (room.w - (right - left) * zoom) / 2 - left * zoom;
		panY = Math.max(FIT_TOP, (room.h - (bottom - top) * zoom) / 2) - top * zoom;
	}

	function openComment(at: { x: number; y: number } | null) {
		pinAt = at;
		pinPopoverOpen = true;
	}

	function handleOpenPencilHit(hit: StudioHitResult, at: { x: number; y: number }) {
		if (hit.target.kind === 'direction-cta' && hit.target.directionId) {
			const dir = directionList.find((d) => d.id === hit.target.directionId);
			if (dir) useDirection(dir);
			return;
		}
		if (hit.target.elementId) {
			const kind: StudioElementKind =
				hit.target.kind === 'page' || hit.target.kind === 'direction-cta'
					? 'section'
					: hit.target.kind;
			selection = {
				id: hit.target.elementId,
				kind,
				label: hit.target.label,
				page: hit.target.pagePath ?? shownPage,
				tag: 'section',
				text: hit.target.label,
				point: hit.pin
			};
			if (hit.target.pagePath) {
				shownPage = hit.target.pagePath;
			}
			if (tool === 'comment') openComment(at);
			else pinPopoverOpen = false;
		}
	}

	function pickTool(next: CanvasTool) {
		tool = next;
		if (next !== 'comment') pinPopoverOpen = false;
	}

	function keydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			clearSelection();
			return;
		}
		const target = event.target as HTMLElement | null;
		const tag = target?.tagName?.toLowerCase();
		if (tag === 'input' || tag === 'textarea' || tag === 'select' || target?.isContentEditable) return;
		if (event.key === '+' || event.key === '=') {
			event.preventDefault();
			zoomIn();
			return;
		}
		if (event.key === '-') {
			event.preventDefault();
			zoomOut();
			return;
		}
		if (event.key === '0') {
			event.preventDefault();
			fitCanvas();
			return;
		}
		const next = toolForKey(event);
		if (next) pickTool(next);
	}

	// Direction exploration state (Stage 1)
	let sendingDirection = $state(false);
	let directionSent = $state(false);
	let directionError = $state('');

	// Everything said about the chat's previews: what the page loaded with, and what was added here.
	let added = $state<StudioFeedback[]>([]);
	// Feedback added here that a reload has since brought in is shown once.
	const feedback = $derived([...given, ...added.filter((a) => !given.some((g) => g.id === a.id))]);
	const history = $derived([...feedback].sort((a, b) => b.number - a.number));
	// Open feedback marked on the canvas, at the point it was dropped.
	const canvasPins = $derived<CanvasPin[]>(
		current
			? feedback
					.filter((f) => f.status === 'open' && f.element_id)
					.map((f) => ({ number: f.number, pagePath: f.page, elementId: f.element_id, x: f.pin?.x ?? 0.5, y: f.pin?.y ?? 0 }))
			: []
	);

	const marks = $derived(current ? annotationsOn(feedback, current, shownPage) : []);

	const SCOPES: { scope: FeedbackScope; label: string }[] = [
		{ scope: 'global', label: m.studio_scope_global() },
		{ scope: 'page', label: m.studio_scope_page() },
		{ scope: 'element', label: m.studio_scope_element() },
	];
	let scope = $state<FeedbackScope>('page');
	let interaction = $state(false);
	let words = $state('');
	let sending = $state(false);
	let feedbackError = $state('');
	const draft = $derived(current ? feedbackDraft({ version: current.version, scope, page: shownPage, selection, interaction, body: words }) : null);
	const pinDraft = $derived(current ? elementPinDraft(current.version, selection, pinWords, pinInteraction) : null);

	$effect(() => {
		if (frame) tell(modeMessage(picking));
		for (const pageFrame of Object.values(canvasFrames)) {
			pageFrame?.contentWindow?.postMessage(modeMessage(picking), '*');
		}
	});
	$effect(() => {
		if (frame) tell(annotateMessage(marks));
		if (current) {
			for (const [pagePath, pageFrame] of Object.entries(canvasFrames)) {
				pageFrame?.contentWindow?.postMessage(annotateMessage(annotationsOn(feedback, current, pagePath)), '*');
			}
		}
	});

	// The frame's origin is its own and unnameable, so messages are addressed to its window.
	function tell(message: object) {
		frame?.contentWindow?.postMessage(message, '*');
	}

	function tellAll(message: object) {
		tell(message);
		for (const pageFrame of Object.values(canvasFrames)) {
			pageFrame?.contentWindow?.postMessage(message, '*');
		}
	}

	function isKnownFrame(source: MessageEventSource | null): source is Window {
		if (!source) return false;
		if (frame?.contentWindow === source) return true;
		return Object.values(canvasFrames).some((f) => f?.contentWindow === source);
	}

	function heard(event: MessageEvent) {
		if (!current || !isKnownFrame(event.source)) return;
		const said = readPreviewMessage(event.data, current);
		if (!said) return;
		if (said.type === 'ready') {
			shownPage = said.page;
			event.source.postMessage(modeMessage(picking), '*');
			event.source.postMessage(annotateMessage(annotationsOn(feedback, current, said.page)), '*');
			if (selection && selection.page === said.page) event.source.postMessage(highlightMessage(selection.id), '*');
		} else {
			selection = said.selection;
			shownPage = said.selection.page;
			if (tool === 'comment') openComment(null);
		}
	}

	function openVersion(version: number) {
		pickedVersion = version;
		confirming = false;
		openedPage = ENTRY_PAGE;
		shownPage = ENTRY_PAGE;
		selection = null;
		pinPopoverOpen = false;
	}

	function openPage(path: string) {
		openedPage = path;
		shownPage = path;
	}

	function pick(element: StudioElement) {
		const targetPage = element.pages.includes(shownPage) ? shownPage : (element.pages[0] ?? shownPage);
		selection = { id: element.id, page: targetPage, kind: element.kind, label: element.label, tag: '', text: '', point: null };
		if (tool === 'comment') openComment(null);
		tellAll(highlightMessage(element.id));
	}

	function openMode(next: Mode) {
		mode = next;
		if (next === 'feedback') {
			pinPopoverOpen = false;
			if (selection) scope = 'element';
		}
	}

	function zoomAroundCenter(next: number) {
		if (canvasEngine === 'openpencil' && stageEl && next !== zoom) {
			const cx = (stageEl.clientWidth || 800) / 2;
			const cy = (stageEl.clientHeight || 600) / 2;
			const worldX = (cx - panX) / zoom;
			const worldY = (cy - panY) / zoom;
			panX = cx - worldX * next;
			panY = cy - worldY * next;
		}
		zoom = next;
	}

	function zoomIn() {
		zoomAroundCenter(zoomStep(zoom, 'in'));
	}

	function zoomOut() {
		zoomAroundCenter(zoomStep(zoom, 'out'));
	}

	function fitCanvas() {
		if (canvasEngine === 'openpencil') {
			fitPen();
			return;
		}
		const boardCount = Math.max(1, (current ? splitPages.flowPages.length + 1 : 0) + directionList.length);
		const totalWidth = boardCount * (canvasBoardWidth + 32);
		const vw = viewportEl?.clientWidth ?? 1200;
		zoom = fitZoom(vw, totalWidth);
		panX = 0;
		panY = 0;
	}

	const framePointers = new Map<number, { x: number; y: number }>();
	let framePinch: { dist: number; midX: number; midY: number; zoom: number; panX: number; panY: number } | null = null;

	function startCanvasPan(event: PointerEvent) {
		if (event.pointerType === 'mouse' && event.button !== 0 && event.button !== 1) return;
		const target = event.target as HTMLElement | null;
		if (target?.closest('button, a, input, textarea, select, iframe, [data-part="pin-popover"]')) return;
		viewportEl?.setPointerCapture(event.pointerId);
		framePointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
		if (framePointers.size >= 2) {
			const [a, b] = [...framePointers.values()];
			framePinch = {
				dist: Math.max(1, Math.hypot(b.x - a.x, b.y - a.y)),
				midX: (a.x + b.x) / 2,
				midY: (a.y + b.y) / 2,
				zoom,
				panX,
				panY,
			};
			isPanning = false;
			panOrigin = null;
			return;
		}
		isPanning = true;
		panOrigin = { x: event.clientX, y: event.clientY, panX, panY };
	}

	function moveCanvasPan(event: PointerEvent) {
		if (framePointers.has(event.pointerId)) {
			framePointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
		}
		if (framePinch && framePointers.size >= 2) {
			const [a, b] = [...framePointers.values()];
			const dist = Math.max(1, Math.hypot(b.x - a.x, b.y - a.y));
			const midX = (a.x + b.x) / 2;
			const midY = (a.y + b.y) / 2;
			zoom = clampZoom(framePinch.zoom * (dist / framePinch.dist));
			panX = framePinch.panX + (midX - framePinch.midX);
			panY = framePinch.panY + (midY - framePinch.midY);
			return;
		}
		if (!isPanning || !panOrigin) return;
		panX = panOrigin.panX + (event.clientX - panOrigin.x);
		panY = panOrigin.panY + (event.clientY - panOrigin.y);
	}

	function endCanvasPan(event: PointerEvent) {
		if (viewportEl?.hasPointerCapture(event.pointerId)) viewportEl.releasePointerCapture(event.pointerId);
		framePointers.delete(event.pointerId);
		if (framePointers.size < 2) framePinch = null;
		isPanning = false;
		panOrigin = null;
	}

	function handleCanvasWheel(event: WheelEvent) {
		event.preventDefault();
		if (event.ctrlKey || event.metaKey) {
			zoom = clampZoom(zoom + (event.deltaY < 0 ? WHEEL_ZOOM_STEP : -WHEEL_ZOOM_STEP));
		} else {
			panX -= event.deltaX;
			panY -= event.deltaY;
		}
	}

	async function addFeedback(event: SubmitEvent) {
		event.preventDefault();
		if (!draft || sending) return;
		sending = true;
		feedbackError = '';
		try {
			const response = await fetch(`${apiBase}/feedback`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(draft) });
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				feedbackError = refused?.message || m.studio_feedback_failed();
				return;
			}
			added = [...added, (await response.json()) as StudioFeedback];
			words = '';
		} catch {
			feedbackError = m.studio_feedback_failed();
		} finally {
			sending = false;
		}
	}

	async function savePinFeedback(event: SubmitEvent) {
		event.preventDefault();
		if (!pinDraft || sending) return;
		sending = true;
		feedbackError = '';
		try {
			const response = await fetch(`${apiBase}/feedback`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(pinDraft) });
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				feedbackError = refused?.message || m.studio_feedback_failed();
				return;
			}
			added = [...added, (await response.json()) as StudioFeedback];
			pinWords = '';
			pinInteraction = false;
			pinPopoverOpen = false;
		} catch {
			feedbackError = m.studio_feedback_failed();
		} finally {
			sending = false;
		}
	}

	async function sendDirectionMessage(text: string) {
		if (!text || sendingDirection) return;
		sendingDirection = true;
		directionError = '';
		directionSent = false;
		try {
			const response = await fetch(`${apiBase}/refine`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ text }) });
			if (!response.ok) {
				directionError = m.studio_refine_failed();
				return;
			}
			directionSent = true;
		} catch {
			directionError = m.studio_refine_failed();
		} finally {
			sendingDirection = false;
		}
	}

	function useDirection(direction: StudioDirection) {
		void sendDirectionMessage(pickDirectionMessage(direction));
	}

	// Comparing: another version next to the one on screen, on the same page when it has it.
	let comparedVersion = $state<number | null>(null);
	const compared = $derived(current && mode === 'compare' ? compareWith(data.previews, current, comparedVersion) : null);
	const otherVersions = $derived(current ? versions.filter((v) => v.version !== current.version) : []);

	// The version the person said is the design to build. Approving is its own, confirmed step.
	let approvedHere = $state<StudioApproval | null>(null);
	const approval = $derived(approvedHere ?? approvedBefore);
	const waiting = $derived(feedback.filter((f) => f.status === 'open').length);
	let confirming = $state(false);
	let approving = $state(false);
	let approveError = $state('');

	async function approve() {
		if (!current || approving) return;
		approving = true;
		approveError = '';
		try {
			const response = await fetch(`${apiBase}/approval`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ version: current.version }) });
			if (!response.ok) {
				approveError = m.studio_approve_failed();
				return;
			}
			approvedHere = (await response.json()) as StudioApproval;
			confirming = false;
		} catch {
			approveError = m.studio_approve_failed();
		} finally {
			approving = false;
		}
	}

	let selectedDirectionId = $state<string | null>(null);
	let openedOn = $state<{ canvas: string | null; directionId: string } | null>(null);
	const defaultDirectionId = $derived(
		openedOn?.canvas === canvasKey ? openedOn?.directionId : openingDirection(directionList, undrawn)?.id,
	);
	$effect(() => {
		if (undrawn.length === 0 || openedOn?.canvas === canvasKey) return;
		const opening = openingDirection(directionList, undrawn);
		if (opening) openedOn = { canvas: canvasKey, directionId: opening.id };
	});
	const effectiveDirectionId = $derived(
		selectedDirectionId && directionList.some((d) => d.id === selectedDirectionId)
			? selectedDirectionId
			: (defaultDirectionId ?? null),
	);
	const selectedDirectionIndex = $derived(
		Math.max(0, directionList.findIndex((d) => d.id === effectiveDirectionId)),
	);
	const selectedDirection = $derived<StudioDirection | null>(
		directionList[selectedDirectionIndex] ?? null,
	);
	const selectedUndrawn = $derived(Boolean(selectedDirection && undrawn.includes(selectedDirection.id)));
	const showDirectionPicker = $derived(
		Boolean(current && directionList.length >= 2 && approval?.version !== current.version),
	);
	const showDirectionSkeleton = $derived(
		Boolean(!current && directionList.length === 0 && soraActivity?.active),
	);

	let buildingDirection = $state(false);
	let buildDirectionError = $state('');
	let sentToKodaSlot = $state<number | null>(null);

	function pickDirectionSlot(directionId: string) {
		selectedDirectionId = directionId;
		buildDirectionError = '';
	}

	async function buildSelectedDirection() {
		if (!current || !selectedDirection || buildingDirection) return;
		buildingDirection = true;
		buildDirectionError = '';
		const slotNumber = selectedDirectionIndex + 1;
		try {
			const response = await fetch(`${apiBase}/select-and-build`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					version: current.version,
					direction_id: selectedDirection.id,
					screen_id: `design-${slotNumber}`,
				}),
			});
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				buildDirectionError = refused?.message || m.studio_approve_failed();
				return;
			}
			const outcome = (await response.json()) as StudioSelectAndBuildOutcome;
			approvedHere = outcome.approval;
			sentToKodaSlot = slotNumber;
			confirming = false;
		} catch {
			buildDirectionError = m.studio_approve_failed();
		} finally {
			buildingDirection = false;
		}
	}

	function generateThreeMore() {
		void sendDirectionMessage(m.studio_generate_more_prompt());
	}

	let paletteMenuOpen = $state(false);
	let swappingPalette = $state(false);
	let swapPaletteError = $state('');
	let paletteAppliedName = $state('');

	async function applyPaletteSelection(target: { palette_id?: string; brand_kit_id?: string }) {
		if (!current || swappingPalette) return;
		swappingPalette = true;
		swapPaletteError = '';
		paletteAppliedName = '';
		const screenId = showDirectionPicker ? `design-${selectedDirectionIndex + 1}` : null;
		try {
			const response = await fetch(`${apiBase}/swap-palette`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					version: current.version,
					...(target.brand_kit_id ? { brand_kit_id: target.brand_kit_id } : {}),
					...(target.palette_id ? { palette_id: target.palette_id } : {}),
					...(screenId ? { screen_id: screenId } : {}),
				}),
			});
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				swapPaletteError = refused?.message || m.studio_swap_palette_failed();
				return;
			}
			const outcome = (await response.json()) as StudioSwapPaletteOutcome;
			paletteAppliedName = outcome.palette_name;
			paletteMenuOpen = false;
			await refresh();
		} catch {
			swapPaletteError = m.studio_swap_palette_failed();
		} finally {
			swappingPalette = false;
		}
	}

	function kitSwatches(kit: BrandKitOption): string[] {
		return [kit.palette?.bg, kit.palette?.ink, kit.palette?.accent].filter((hex): hex is string => Boolean(hex && hex.trim()));
	}

	const usableBrandKits = $derived(brandKits.filter((kit) => kitSwatches(kit).length > 0));

	// Asking Sora for a new version: a message in the chat, so the request and her answer are there.
	let ask = $state('');
	let asking = $state(false);
	let asked = $state(false);
	let askError = $state('');
	const request = $derived(refineMessage(ask, feedback, (numbers) => m.studio_refine_default({ numbers })));

	async function askSora(event?: SubmitEvent) {
		event?.preventDefault();
		if (!request || asking) return;
		asking = true;
		askError = '';
		try {
			const response = await fetch(`${apiBase}/refine`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ text: request }) });
			if (!response.ok) {
				askError = m.studio_refine_failed();
				return;
			}
			asked = true;
			ask = '';
		} catch {
			askError = m.studio_refine_failed();
		} finally {
			asking = false;
		}
	}

	// A new version is saved by Sora in the chat; this loads what there is now.
	async function refresh() {
		await (onrefresh ? onrefresh() : invalidateAll());
		added = [];
		approvedHere = null;
		pickedVersion = null;
	}

	// What a piece of feedback points at, in words.
	function where(item: StudioFeedback): string {
		const page = item.page ?? '';
		const element = item.element_id ? (current?.elements.find((e) => e.id === item.element_id)?.label ?? item.element_id) : null;
		if (item.level === 'global') return m.studio_feedback_where_global();
		const target = element ? m.studio_feedback_where_element({ element, page }) : m.studio_feedback_where_page({ page });
		return item.level === 'interaction' ? m.studio_feedback_where_interaction({ target }) : target;
	}

	// Shows what a piece of feedback is about, when this version still has it.
	function showFeedback(item: StudioFeedback) {
		if (!current || !item.page || !current.pages.some((p) => p.path === item.page)) return;
		if (item.page !== shownPage) openPage(item.page);
		const element = current.elements.find((e) => e.id === item.element_id && e.pages.includes(item.page as string));
		if (!element) return;
		selection = { id: element.id, page: item.page, kind: element.kind, label: element.label, tag: '', text: '', point: null };
		tellAll(highlightMessage(element.id));
	}

	function clearSelection() {
		selection = null;
		pinPopoverOpen = false;
		pinAt = null;
		tellAll(highlightMessage(null));
	}
</script>
<svelte:window onmessage={heard} onkeydown={keydown} />

<div class="flex h-full min-h-0 flex-col bg-bg text-text" data-testid="design-canvas">
	<header class="flex flex-wrap items-center gap-2.5 border-b border-border bg-surface px-4 py-2.5">
		{#if !embedded}
			<a href={`/chat/${data.sessionId}`} class="inline-flex size-8 items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text" aria-label={m.studio_back()} title={m.studio_back()}>
				<Icon icon={ArrowLeft} size={16} />
			</a>
		{/if}
		<div class="flex min-w-0 flex-1 flex-col">
			<h1 class="m-0 truncate text-ui font-semibold">{current ? current.title : m.studio_title()}</h1>
			{#if current}
				<span class="truncate text-caption text-text-2">{activeDirection?.name ?? current.direction_id} · {m.studio_version({ version: current.version })}</span>
			{/if}
		</div>
		{#if current}
			<div class="flex flex-wrap items-center gap-2">
				{#if canvasEngine === 'frames'}
					<div class="inline-flex rounded-sm bg-surface-2 p-0.5 outline -outline-offset-1 outline-border" role="group" aria-label={m.studio_title()}>
						{#each DEVICES as option (option.device)}
							<button
								type="button"
								class={['inline-flex size-7 cursor-pointer items-center justify-center rounded-xs', device === option.device ? 'bg-surface text-text outline -outline-offset-1 outline-border-strong' : 'text-text-2 hover:text-text']}
								aria-pressed={device === option.device}
								aria-label={option.label}
								title={option.label}
								onclick={() => (device = option.device)}
							>
								<Icon icon={option.icon} size={14} />
							</button>
						{/each}
					</div>
				{/if}
				{#if current && isPenPreview(current)}
					{@const exportPenItems = [
						{ label: m.studio_export_png(), icon: Image, onselect: () => void exportWithToasts(data.sessionId, current.version, 'png', fetch, { theme: themeOverride }) },
						{ label: m.studio_export_pdf(), icon: FileText, onselect: () => void exportWithToasts(data.sessionId, current.version, 'pdf', fetch, { theme: themeOverride }) },
					]}
					<Menu items={exportPenItems} title={m.studio_export_title({ version: String(current.version) })} align="end">
						{#snippet trigger(props)}
							<button
								type="button"
								class="inline-flex cursor-pointer items-center gap-1.5 rounded-sm bg-surface-2 px-2.5 py-1.5 text-caption font-medium text-text outline -outline-offset-1 outline-border hover:outline-border-strong"
								{...props}
							>
								<span>{m.studio_export()}</span>
								<Icon icon={ChevronDown} size={14} />
							</button>
						{/snippet}
					</Menu>
				{/if}
				{#if approval?.version === current.version}
					<span class="inline-flex items-center gap-1.5 rounded-sm bg-accent-bg px-2.5 py-1 text-caption font-medium text-accent">
						<Icon icon={BadgeCheck} size={14} />
						<span>{m.studio_approved()}</span>
					</span>
				{:else if !showDirectionPicker}
					<button type="button" class="inline-flex cursor-pointer items-center gap-1.5 rounded-sm bg-accent px-3 py-1.5 text-caption font-medium text-accent-ink" aria-expanded={confirming} onclick={() => (confirming = !confirming)}>
						{m.studio_approve()}
					</button>
				{/if}
			</div>
		{/if}
	</header>

	{#if directionSent || directionError}
		<div class="flex flex-wrap items-center gap-3 border-b border-border bg-surface-2 px-4 py-2 text-caption" role={directionError ? 'alert' : 'status'}>
			{#if directionError}
				<span class="text-danger">{directionError}</span>
			{:else}
				<span class="text-text-2">{m.studio_refine_sent()}</span>
				<button type="button" class="cursor-pointer rounded-xs bg-surface px-2 py-1 text-caption text-text outline -outline-offset-1 outline-border hover:outline-border-strong" onclick={refresh}>{m.studio_refine_refresh()}</button>
			{/if}
		</div>
	{/if}

	{#if current && confirming && approval?.version !== current.version}
		<section class="flex flex-wrap items-center justify-between gap-3 border-b border-border bg-surface-2 px-4 py-3 text-ui" aria-label={m.studio_approve()}>
			<div class="flex flex-col gap-0.5">
				<strong class="font-medium text-text">{m.studio_approve_question({ version: current.version })}</strong>
				<p class="m-0 text-caption text-text-2">{m.studio_approve_explain()}{#if waiting > 0} {m.studio_approve_waiting({ count: waiting })}{/if}</p>
				{#if approveError}<p class="m-0 text-caption text-danger" role="alert">{approveError}</p>{/if}
			</div>
			<div class="flex items-center gap-2">
				<button type="button" class="cursor-pointer rounded-sm bg-accent px-3 py-1.5 text-caption font-medium text-accent-ink disabled:opacity-50" disabled={approving} onclick={approve}>
					{m.studio_approve_confirm({ version: current.version })}
				</button>
				<button type="button" class="cursor-pointer rounded-sm bg-surface px-3 py-1.5 text-caption text-text outline -outline-offset-1 outline-border hover:outline-border-strong" onclick={() => (confirming = false)}>
					{m.studio_approve_cancel()}
				</button>
			</div>
		</section>
	{/if}

	{#if sentToKodaSlot !== null && approval?.version === current?.version}
		<div class="flex flex-wrap items-center gap-2 border-b border-border bg-accent-bg px-4 py-2 text-caption font-medium text-accent" role="status" data-testid="sent-to-koda-banner">
			<Icon icon={BadgeCheck} size={14} />
			<span>{m.studio_sent_to_koda({ number: String(sentToKodaSlot) })}</span>
		</div>
	{/if}

	{#if showDirectionPicker && selectedDirection}
		<section
			class="flex flex-col gap-2.5 border-b border-border bg-surface px-4 py-2.5 md:flex-row md:items-center md:justify-between"
			aria-label={m.studio_direction_picker_label()}
			data-testid="direction-picker-bar"
		>
			<div class="flex min-w-0 flex-1 items-center gap-2 overflow-x-auto pb-0.5 md:pb-0" role="radiogroup" aria-label={m.studio_direction_picker_label()}>
				{#each directionList as dir, idx (dir.id)}
					{@const chosen = dir.id === effectiveDirectionId}
					<button
						type="button"
						role="radio"
						aria-checked={chosen}
						data-testid={`direction-card-${idx + 1}`}
						class={[
							'inline-flex min-h-11 shrink-0 cursor-pointer items-center gap-2.5 rounded-sm px-3 py-1.5 text-left select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus',
							chosen
								? 'bg-accent-bg text-text outline-2 -outline-offset-2 outline-accent'
								: 'bg-surface-2 text-text-2 outline -outline-offset-1 outline-border hover:text-text hover:outline-border-strong',
						]}
						onclick={() => pickDirectionSlot(dir.id)}
					>
						<span
							class={[
								'inline-flex size-4 shrink-0 items-center justify-center rounded-full border',
								chosen ? 'border-accent bg-accent' : 'border-border-strong bg-surface',
							]}
							aria-hidden="true"
						>
							{#if chosen}
								<span class="size-1.5 rounded-full bg-accent-ink"></span>
							{/if}
						</span>
						<span class="flex min-w-0 flex-col">
							<span class="flex items-center gap-1.5 text-caption font-semibold text-text">
								<span>{m.studio_direction_slot({ number: String(idx + 1) })}</span>
								<span class="truncate font-normal text-text-2">{dir.name}</span>
							</span>
							<span class="flex items-center gap-1.5 text-label text-text-3">
								<span class="inline-flex items-center gap-1" aria-hidden="true">
									{#each dir.palette.slice(0, 3) as swatch (swatch.name + swatch.hex)}
										<span class="size-2.5 rounded-full border border-border" style:background-color={swatch.hex}></span>
									{/each}
								</span>
								<span class="truncate">{dir.typography.heading}</span>
							</span>
						</span>
					</button>
				{/each}
			</div>
			<div class="relative flex shrink-0 flex-wrap items-center gap-2">
				{#if current && isPenPreview(current)}
					<div class="relative">
						<button
							type="button"
							data-testid="swap-palette-trigger"
							aria-expanded={paletteMenuOpen}
							aria-haspopup="menu"
							class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-sm bg-surface-2 px-3 py-1.5 text-caption font-medium text-text outline -outline-offset-1 outline-border hover:outline-border-strong disabled:opacity-50 md:min-h-9"
							disabled={swappingPalette || buildingDirection || undrawn.length > 0}
							onclick={() => {
								paletteMenuOpen = !paletteMenuOpen;
								swapPaletteError = '';
							}}
						>
							<Icon icon={Palette} size={14} />
							<span>{swappingPalette ? m.studio_swapping_palette() : m.studio_swap_palette()}</span>
						</button>
						{#if paletteMenuOpen}
							<div
								data-testid="palette-swap-popover"
								role="menu"
								aria-label={m.studio_swap_palette_title()}
								class="absolute top-full right-0 z-40 mt-1.5 flex max-h-80 w-64 flex-col gap-1 overflow-y-auto rounded-md bg-surface p-2 shadow-float outline -outline-offset-1 outline-border-strong max-md:left-0 max-md:right-auto"
							>
								{#if usableBrandKits.length > 0}
									<span class="px-2 py-1 text-label font-medium text-text-3">Workspace brand kits</span>
									{#each usableBrandKits as kit (kit.id)}
										<button
											type="button"
											role="menuitem"
											data-testid={`palette-brand-kit-${kit.id}`}
											class="flex min-h-10 cursor-pointer items-center justify-between gap-2 rounded-xs px-2 py-1.5 text-left text-caption text-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-focus"
											disabled={swappingPalette}
											onclick={() => void applyPaletteSelection({ brand_kit_id: kit.id })}
										>
											<span class="flex min-w-0 items-center gap-2">
												<span class="inline-flex shrink-0 items-center gap-1" aria-hidden="true">
													{#each kitSwatches(kit) as hex, i (`${kit.id}-${i}`)}
														<span class="size-3 rounded-full border border-border" style:background-color={hex}></span>
													{/each}
												</span>
												<span class="truncate font-medium">{kit.name}</span>
											</span>
											{#if kit.is_default}
												<span class="shrink-0 text-label text-accent">Default</span>
											{/if}
										</button>
									{/each}
									<span class="my-0.5 h-px bg-border" aria-hidden="true"></span>
								{/if}
								<span class="px-2 py-1 text-label font-medium text-text-3">{m.studio_swap_palette_title()}</span>
								{#each STUDIO_PALETTE_PRESETS as preset (preset.id)}
									<button
										type="button"
										role="menuitem"
										data-testid={`palette-preset-${preset.id}`}
										class="flex min-h-10 cursor-pointer items-center justify-between gap-2 rounded-xs px-2 py-1.5 text-left text-caption text-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-focus"
										disabled={swappingPalette}
										onclick={() => void applyPaletteSelection({ palette_id: preset.id })}
									>
										<span class="flex items-center gap-2">
											<span class="inline-flex items-center gap-1" aria-hidden="true">
												{#each preset.swatches as hex (hex)}
													<span class="size-3 rounded-full border border-border" style:background-color={hex}></span>
												{/each}
											</span>
											<span class="font-medium">{preset.name}</span>
										</span>
										<span class="text-label text-text-3 capitalize">{preset.mode}</span>
									</button>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
				<button
					type="button"
					data-testid="generate-more-directions"
					class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-sm bg-surface-2 px-3 py-1.5 text-caption font-medium text-text outline -outline-offset-1 outline-border hover:outline-border-strong disabled:opacity-50 md:min-h-9"
					disabled={sendingDirection || buildingDirection || swappingPalette}
					onclick={generateThreeMore}
				>
					<Icon icon={RefreshCw} size={14} />
					<span>{m.studio_generate_more()}</span>
				</button>
				<button
					type="button"
					data-testid="build-with-direction-cta"
					class="inline-flex min-h-11 cursor-pointer items-center gap-1.5 rounded-sm bg-accent px-3.5 py-1.5 text-caption font-semibold text-accent-ink disabled:opacity-50 md:min-h-9"
					disabled={buildingDirection || swappingPalette || selectedUndrawn}
					onclick={buildSelectedDirection}
				>
					<span>{buildingDirection ? m.studio_building_with_design() : selectedUndrawn ? m.studio_design_unfinished({ number: String(selectedDirectionIndex + 1) }) : m.studio_build_with_design({ number: String(selectedDirectionIndex + 1) })}</span>
					{#if !buildingDirection}
						<Icon icon={ArrowRight} size={14} />
					{/if}
				</button>
			</div>
			{#if paletteAppliedName}
				<p class="m-0 w-full text-caption text-accent" role="status" data-testid="palette-applied-status">{m.studio_palette_applied({ name: paletteAppliedName })}</p>
			{/if}
			{#if buildDirectionError || swapPaletteError}
				<p class="m-0 w-full text-caption text-danger" role="alert">{buildDirectionError || swapPaletteError}</p>
			{/if}
		</section>
	{/if}

	{#if showDirectionSkeleton}
		<section class="flex min-h-0 flex-1 flex-col items-center justify-center gap-6 overflow-y-auto p-6" aria-busy="true" data-testid="directions-skeleton">
			<p class="m-0 text-ui font-medium text-text-2" role="status">{m.studio_directions_loading()}</p>
			<div class="grid w-full max-w-5xl grid-cols-1 gap-4 md:grid-cols-3">
				{#each [1, 2, 3] as slot (slot)}
					<div class="flex flex-col gap-3 rounded-md border border-border bg-surface p-4">
						<div class="flex items-center justify-between">
							<span class="text-caption font-medium text-text-2">{m.studio_direction_slot({ number: String(slot) })}</span>
							<span class="h-3 w-16 rounded-xs bg-surface-2 motion-safe:animate-pulse"></span>
						</div>
						<div class="h-44 rounded-sm bg-surface-2 motion-safe:animate-pulse"></div>
						<div class="h-3 w-3/4 rounded-xs bg-surface-2 motion-safe:animate-pulse"></div>
						<div class="h-3 w-1/2 rounded-xs bg-surface-2 motion-safe:animate-pulse"></div>
					</div>
				{/each}
			</div>
		</section>
	{:else if !current && directionList.length === 0 && !soraActivity?.active}
		<section class="m-auto flex max-w-96 flex-col items-center gap-1.5 p-8 text-center">
			<h2 class="m-0 text-body font-semibold text-text">{m.studio_empty_title()}</h2>
			<p class="m-0 text-ui text-text-2">{m.studio_empty_body()}</p>
		</section>
	{:else}
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div class="relative flex min-h-0 flex-1 overflow-hidden bg-bg" bind:this={stageEl} onpointermove={handleStagePointerMove} onwheel={() => onuserinteract?.()}>
			{#if canvasEngine === 'openpencil'}
				<OpenPencilViewer
					onfontsready={() => (fontsLoaded += 1)}
					model={openPencilModel}
					{sessionId}
					{tool}
					bind:zoom
					bind:panX
					bind:panY
					bind:inspectorOpen
					{soraActivity}
					pins={canvasPins}
					selectedNodeId={selection?.id ?? null}
					onhit={handleOpenPencilHit}
					onemptyclick={clearSelection}
					onpinclick={(pin) => {
						const item = feedback.find((f) => f.number === pin.number);
						if (item) showFeedback(item);
					}}
					onpickDirection={(dirId) => {
						const dir = directionList.find((d) => d.id === dirId);
						if (dir) useDirection(dir);
					}}
				/>
				{#if penNotice?.kind === 'loading'}
					<p class="absolute inset-0 m-auto h-fit w-fit text-ui text-text-2" role="status">{m.studio_pen_loading()}</p>
				{:else if penNotice?.kind === 'failed'}
					<section class="absolute inset-0 m-auto flex h-fit max-w-96 flex-col items-center gap-1.5 p-8 text-center" role="alert">
						<h2 class="m-0 text-body font-semibold text-text">{m.studio_pen_failed_title()}</h2>
						<p class="m-0 text-ui text-text-2">
							{penNotice.reason === 'unreachable' ? m.studio_pen_unreachable() : m.studio_pen_unreadable()}
						</p>
						{#if penNotice.status !== null}
							<span class="font-mono text-label text-text-3">{m.studio_pen_status({ status: String(penNotice.status) })}</span>
						{/if}
						<button type="button" class="mt-2.5 cursor-pointer rounded-sm border border-border-strong bg-surface px-2.75 py-1.25 text-ui text-text hover:bg-surface-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus" onclick={retryPen}>
							{m.studio_pen_retry()}
						</button>
					</section>
				{/if}
			{:else if current}
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div
					bind:this={viewportEl}
					class={['relative flex-1 touch-none overflow-hidden p-12 select-none', tool === 'move' && 'cursor-grab active:cursor-grabbing']}
					data-testid="spatial-canvas-viewport"
					onpointerdown={startCanvasPan}
					onpointermove={moveCanvasPan}
					onpointerup={endCanvasPan}
					onpointercancel={endCanvasPan}
					onwheel={handleCanvasWheel}
				>
					<div class="inline-flex origin-top-left items-start gap-12" style:transform={`translate(${panX}px, ${panY}px) scale(${zoom})`} data-testid="spatial-canvas-plane">
						{#each [...splitPages.systemPages, ...splitPages.flowPages] as page (page.path)}
							<article class="flex shrink-0 flex-col gap-1.5" data-artboard-page={page.path} style:width={`${canvasBoardWidth}px`}>
								<span class="truncate text-caption text-text-2">{page.title}</span>
								{#key `${current.preview_token}/${page.path}`}
									<iframe
										bind:this={canvasFrames[page.path]}
										class={['h-170 rounded-xs border-0 bg-surface shadow-float', tool === 'move' && 'pointer-events-none']}
										style:width={`${canvasBoardWidth}px`}
										src={previewUrl(current, page.path)}
										sandbox="allow-scripts"
										referrerpolicy="no-referrer"
										title={m.studio_frame_title({ title: page.title })}
									></iframe>
								{/key}
							</article>
						{/each}
					</div>
				</div>
			{/if}

			{#if pinPopoverOpen && selection && current}
				<aside
					data-part="pin-popover"
					data-testid="direct-pin-popover"
					aria-label={m.studio_feedback_label()}
					class="absolute top-4 right-4 z-30 flex w-75 max-w-full flex-col gap-2.5 rounded-md bg-surface p-3.5 shadow-float outline -outline-offset-1 outline-border-strong"
					style:left={pinAt ? `${Math.max(POPOVER_MARGIN, Math.min(pinAt.x + POPOVER_MARGIN, (stageEl?.clientWidth ?? 0) - POPOVER_WIDTH - POPOVER_MARGIN))}px` : null}
					style:top={pinAt ? `${Math.max(POPOVER_MARGIN, Math.min(pinAt.y, (stageEl?.clientHeight ?? 0) - POPOVER_HEIGHT - POPOVER_MARGIN))}px` : null}
					style:right={pinAt ? 'auto' : null}
				>
					<div class="flex flex-col">
						<strong class="text-caption font-medium text-text">{selection.label}</strong>
						<span class="text-label text-text-3">{KIND_LABELS[selection.kind]}</span>
					</div>
					<form class="flex flex-col gap-2" onsubmit={savePinFeedback}>
						<!-- svelte-ignore a11y_autofocus -->
						<textarea
							rows="3"
							maxlength={FEEDBACK_CHARS}
							class="w-full rounded-sm bg-bg p-2 text-caption text-text outline -outline-offset-1 outline-border focus:outline-border-strong"
							bind:value={pinWords}
							placeholder={m.studio_feedback_placeholder()}
							autofocus
						></textarea>
						<label class="flex items-center gap-1.5 text-caption text-text-2">
							<input type="checkbox" bind:checked={pinInteraction} />
							<span>{m.studio_feedback_interaction()}</span>
						</label>
						{#if feedbackError}<p class="m-0 text-caption text-danger" role="alert">{feedbackError}</p>{/if}
						<div class="flex items-center justify-end gap-2">
							<button type="button" class="cursor-pointer rounded-sm px-2.5 py-1 text-caption text-text-2 hover:text-text" onclick={() => (pinPopoverOpen = false)}>{m.studio_approve_cancel()}</button>
							<button type="submit" class="cursor-pointer rounded-sm bg-accent px-3 py-1 text-caption font-medium text-accent-ink disabled:opacity-50" disabled={!pinDraft || sending}>{m.studio_pin_save()}</button>
						</div>
					</form>
				</aside>
			{/if}

			{#if waiting > 0}
				<div
					data-testid="revise-with-sora-bar"
					class="absolute bottom-19 left-1/2 z-24 inline-flex -translate-x-1/2 items-center gap-3 rounded-full bg-surface py-1.5 pr-1.5 pl-4 whitespace-nowrap shadow-float outline -outline-offset-1 outline-border"
					role="region"
					aria-label={m.studio_refine_title()}
				>
					<span class="text-caption text-text-2">{m.studio_revise_bar_count({ count: waiting })}</span>
					{#if asked}
						<span class="text-caption text-text-2" role="status">{m.studio_refine_sent()}</span>
						<button type="button" class="cursor-pointer rounded-full bg-surface-2 px-3 py-1 text-caption text-text" onclick={refresh}>{m.studio_refine_refresh()}</button>
					{:else}
						<button type="button" class="cursor-pointer rounded-full bg-accent px-3.5 py-1.5 text-caption font-medium text-accent-ink disabled:opacity-50" disabled={asking} onclick={() => askSora()}>{m.studio_revise_cta()}</button>
					{/if}
					{#if askError}<span class="text-caption text-danger" role="alert">{askError}</span>{/if}
				</div>
			{/if}

			<div class="absolute bottom-4 left-1/2 z-25 inline-flex -translate-x-1/2 items-center gap-0.5 rounded-md bg-surface p-1 shadow-float outline -outline-offset-1 outline-border" role="toolbar" aria-label={m.studio_tools()}>
				{#each TOOLS as option (option.tool)}
					<button
						type="button"
						class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm focus-visible:outline-2 focus-visible:outline-accent max-md:size-11', tool === option.tool ? 'bg-accent text-accent-ink' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
						aria-pressed={tool === option.tool}
						aria-label={`${option.label} (${option.key})`}
						title={`${option.label} (${option.key})`}
						onclick={() => pickTool(option.tool)}
					>
						<Icon icon={option.icon} size={16} />
					</button>
				{/each}
				<span class="mx-1 h-6 w-px bg-border" aria-hidden="true"></span>
				<button type="button" class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text max-md:size-10" aria-label={m.studio_zoom_out()} title={m.studio_zoom_out()} onclick={zoomOut}><Icon icon={ZoomOut} size={16} /></button>
				<span class="min-w-10 text-center font-mono text-label text-text-2 tabular-nums" data-testid="canvas-zoom-label">{zoomLabel(zoom)}</span>
				<button type="button" class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text max-md:size-10" aria-label={m.studio_zoom_in()} title={m.studio_zoom_in()} onclick={zoomIn}><Icon icon={ZoomIn} size={16} /></button>
				<button type="button" class="inline-flex size-9 cursor-pointer items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text max-md:size-10" aria-label={m.studio_zoom_fit()} title={m.studio_zoom_fit()} onclick={fitCanvas}><Icon icon={Maximize2} size={14} /></button>
				{#if canvasEngine === 'openpencil'}
					{#if openPencilModel.themes.some((t) => t.toLowerCase() === 'light') && openPencilModel.themes.some((t) => t.toLowerCase() === 'dark')}
						<span class="mx-1 h-6 w-px bg-border" aria-hidden="true"></span>
						<button
							type="button"
							class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm max-md:size-11', themeOverride === 'light' ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
							data-testid="canvas-theme-light"
							aria-pressed={themeOverride === 'light'}
							aria-label={m.studio_theme_light()}
							title={m.studio_theme_light()}
							onclick={() => (themeOverride = themeOverride === 'light' ? null : 'light')}
						>
							<Icon icon={Sun} size={16} />
						</button>
						<button
							type="button"
							class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm max-md:size-11', themeOverride === 'dark' ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
							data-testid="canvas-theme-dark"
							aria-pressed={themeOverride === 'dark'}
							aria-label={m.studio_theme_dark()}
							title={m.studio_theme_dark()}
							onclick={() => (themeOverride = themeOverride === 'dark' ? null : 'dark')}
						>
							<Icon icon={Moon} size={16} />
						</button>
					{/if}
					<span class="mx-1 h-6 w-px bg-border" aria-hidden="true"></span>
					<button
						type="button"
						class={['inline-flex size-9 cursor-pointer items-center justify-center rounded-sm max-md:size-11', inspectorOpen ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}
						aria-pressed={inspectorOpen}
						aria-label={m.studio_inspector()}
						title={m.studio_inspector()}
						onclick={() => (inspectorOpen = !inspectorOpen)}
					>
						<Icon icon={PanelRight} size={16} />
					</button>
				{/if}
			</div>
		</div>
	{/if}
</div>
