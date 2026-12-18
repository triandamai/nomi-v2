<script lang="ts">
	import {
		ArrowLeft,
		ArrowRight,
		BadgeCheck,
		Check,
		ChevronDown,
		Download,
		FileText,
		Hand,
		Image,
		Link2,
		Maximize2,
		MessageSquarePlus,
		Monitor,
		Moon,
		MousePointer2,
		Palette,
		PanelRight,
		RefreshCw,
		Smartphone,
		Sun,
		Tablet,
		ZoomIn,
		ZoomOut,
	} from '@lucide/svelte';
	import { invalidateAll } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import TopBar from '$lib/ui/shells/TopBar.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import OpenPencilViewer, { type CanvasPin } from '$lib/design/OpenPencilViewer.svelte';
	import { buildStudioSceneModel, type StudioHitResult } from '$lib/design/openPencilCanvas';
	import { exportVersion, fileSize, saveFile, type ExportFormat } from '$lib/design/studioExport';
	import { connectChat } from '$lib/chat/events';
	import { applyChatEventToSora, createSoraTracker, type SoraCanvasActivity } from '$lib/design/soraActivity';
	import {
		CANVAS_ARTBOARD_WIDTHS,
		STUDIO_PALETTE_PRESETS,
		activeDirectionForPreview,
		annotateMessage,
		annotationsOn,
		clampZoom,
		elementPinDraft,
		fitZoom,
		highlightMessage,
		isPenPreview,
		loadPenDocument,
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
		type PenLoad,
		type Selection,
		type StudioApproval,
		type StudioDirection,
		type StudioDirectionSet,
		type StudioElementKind,
		type StudioFeedback,
		type StudioPreview,
		type StudioSelectAndBuildOutcome,
		type StudioSwapPaletteOutcome,
	} from '$lib/design/designStudio';

	export type DesignStudioFocus = {
		panX?: number;
		panY?: number;
		zoom?: number;
		wx?: number;
		wy?: number;
	};

	export type DesignStudioProps = {
		sessionId: string;
		directions?: StudioDirectionSet | null;
		previews: StudioPreview[];
		feedback: StudioFeedback[];
		approval: StudioApproval | null;
		wanted?: string | null;
		embedded?: boolean;
		backHref?: string;
		onBack?: () => void;
		onrefresh?: () => Promise<void>;
		soraActivity?: SoraCanvasActivity | null;
		followFocus?: DesignStudioFocus | null;
		onfocuschange?: (focus: { panX: number; panY: number; zoom: number; wx?: number; wy?: number }) => void;
		onuserinteract?: () => void;
	};

	let {
		sessionId,
		directions = null,
		previews,
		feedback: given,
		approval: approvedBefore,
		wanted = null,
		embedded = false,
		backHref,
		onBack,
		onrefresh,
		soraActivity: forcedSoraActivity,
		followFocus = null,
		onfocuschange,
		onuserinteract,
	}: DesignStudioProps = $props();

	const ENTRY_PAGE = 'index.html';
	const FEEDBACK_CHARS = 2000;
	const WHEEL_ZOOM_STEP = 0.1;
	const FIT_TOP = 32;
	const POPOVER_MARGIN = 16;
	const POPOVER_WIDTH = 312;
	const POPOVER_HEIGHT = 264;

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

	const TOOLS: { tool: CanvasTool; icon: typeof Monitor; label: string; key: string }[] = [
		{ tool: 'move', icon: Hand, label: m.studio_tool_move(), key: 'H' },
		{ tool: 'select', icon: MousePointer2, label: m.studio_tool_select(), key: 'V' },
		{ tool: 'comment', icon: MessageSquarePlus, label: m.studio_tool_comment(), key: 'C' },
	];

	const EXPORT_KINDS = {
		pdf: m.studio_export_kind_pdf,
		pptx: m.studio_export_kind_pptx,
		mp4: m.studio_export_kind_mp4,
		png: m.studio_export_kind_png,
	};

	const apiBase = $derived(`/chat/${sessionId}/api/design`);
	const resolvedBackHref = $derived(backHref ?? `/chat/${sessionId}`);

	let isCompact = $state(false);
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

	let toastSeq = 0;
	let toastItems = $state<ToastEntry[]>([]);

	function pushToast(title: string, tone: ToastEntry['tone'] = 'ok', detail?: string, duration = 4200): number {
		const id = ++toastSeq;
		toastItems = [...toastItems.slice(-2), { id, title, detail, tone }];
		if (duration > 0) {
			setTimeout(() => {
				dismissToast(id);
			}, duration);
		}
		return id;
	}

	function dismissToast(id: number) {
		toastItems = toastItems.filter((item) => item.id !== id);
	}

	function plainError(raw: string | null | undefined, fallback: string): string {
		if (!raw) return fallback;
		const trimmed = raw.trim();
		if (!trimmed) return fallback;
		if (
			/\b[45]\d{2}\b|\bERR_[A-Z0-9_]+\b|\b[a-z0-9]+_[a-z0-9_]+\b|·\s*[a-z_]+|ECONNREFUSED|stack\s*trace/i.test(
				trimmed,
			)
		) {
			return fallback;
		}
		return trimmed;
	}

	let soraTracker = $state(createSoraTracker());
	const soraActivity = $derived<SoraCanvasActivity | null>(
		forcedSoraActivity !== undefined ? forcedSoraActivity : soraTracker.state.active ? soraTracker.state : null,
	);

	$effect(() => {
		if (forcedSoraActivity !== undefined) return;
		const id = sessionId;
		if (!id || typeof WebSocket === 'undefined') return;
		return connectChat({
			sessionId: id,
			handlers: {
				opened: () => {},
				lost: () => {},
				event(ev) {
					const next = applyChatEventToSora(soraTracker, ev);
					soraTracker = next;
					if (next.shouldRefresh) void refresh();
				},
			},
		});
	});

	let pickedVersion = $state<number | null>(null);
	const current = $derived(pickVersion(previews, pickedVersion !== null ? String(pickedVersion) : wanted));
	const versions = $derived(versionsNewestFirst(previews));
	const newest = $derived(versions[0]?.version ?? null);
	const directionList = $derived(directions?.directions ?? []);
	const activeDirection = $derived(activeDirectionForPreview(directions, current));
	const splitPages = $derived(current ? splitCanvasPages(current.pages) : { systemPages: [], flowPages: [] });

	let shownPage = $state(ENTRY_PAGE);
	let device = $state<Device>('desktop');
	const canvasBoardWidth = $derived(CANVAS_ARTBOARD_WIDTHS[device]);

	let tool = $state<CanvasTool>('select');
	let selection = $state<Selection | null>(null);
	let canvasFrames = $state<Record<string, HTMLIFrameElement | null>>({});
	const picking = $derived(tool !== 'move');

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
		const nextZoom = typeof target.zoom === 'number' && Number.isFinite(target.zoom) ? clampZoom(target.zoom) : zoom;
		zoom = nextZoom;
		if (
			typeof target.wx === 'number' &&
			Number.isFinite(target.wx) &&
			typeof target.wy === 'number' &&
			Number.isFinite(target.wy)
		) {
			const width = stageEl.clientWidth || 1200;
			const height = stageEl.clientHeight || 800;
			panX = width / 2 - target.wx * nextZoom;
			panY = height / 2 - target.wy * nextZoom;
		} else if (
			typeof target.panX === 'number' &&
			Number.isFinite(target.panX) &&
			typeof target.panY === 'number' &&
			Number.isFinite(target.panY)
		) {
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
		onfocuschange({ panX: nextPanX, panY: nextPanY, zoom: nextZoom });
	});

	$effect(() => {
		const el = stageEl;
		if (!el) return;
		const onMove = (event: PointerEvent) => {
			if (applyingFollow || !onfocuschange) return;
			const rect = el.getBoundingClientRect();
			const wx = (event.clientX - rect.left - panX) / zoom;
			const wy = (event.clientY - rect.top - panY) / zoom;
			onfocuschange({ panX, panY, zoom, wx, wy });
		};
		const onWheelInteract = () => {
			onuserinteract?.();
		};
		el.addEventListener('pointermove', onMove);
		el.addEventListener('wheel', onWheelInteract, { passive: true });
		return () => {
			el.removeEventListener('pointermove', onMove);
			el.removeEventListener('wheel', onWheelInteract);
		};
	});

	let inspectorOpen = $state(false);
	let pinPopoverOpen = $state(false);
	let pinAt = $state<{ x: number; y: number } | null>(null);
	let pinWords = $state('');
	let pinInteraction = $state(false);
	let versionMenuOpen = $state(false);
	let exportMenuOpen = $state(false);
	let copiedLink = $state(false);

	type CanvasEngine = 'openpencil' | 'frames';
	const canvasEngine = $derived<CanvasEngine>(current && !isPenPreview(current) ? 'frames' : 'openpencil');

	let themeOverride = $state<string | null>(null);
	let pen = $state<{ token: string; load: PenLoad } | null>(null);

	$effect(() => {
		const preview = current;
		if (!preview || canvasEngine !== 'openpencil' || pen?.token === preview.preview_token) return;
		const token = preview.preview_token;
		themeOverride = null;
		pen = { token, load: { state: 'loading' } };
		void loadPenDocument(preview).then((load) => {
			if (current?.preview_token === token) pen = { token, load };
		});
	});

	const penLoad = $derived<PenLoad | null>(
		current && canvasEngine === 'openpencil'
			? pen?.token === current.preview_token
				? pen.load
				: { state: 'loading' }
			: null,
	);
	const penJson = $derived(penLoad?.state === 'ready' ? penLoad.json : null);
	const openPencilModel = $derived(
		buildStudioSceneModel({
			directions: directionList,
			preview: current,
			activeDirection,
			device,
			rawPenJson: penJson,
			themeOverride,
		}),
	);

	const penNotice = $derived<{ kind: 'loading' } | { kind: 'failed'; reason: 'unreachable' | 'unreadable' } | null>(
		!penLoad
			? null
			: penLoad.state === 'loading'
				? { kind: 'loading' }
				: penLoad.state === 'failed'
					? { kind: 'failed', reason: penLoad.reason }
					: openPencilModel.penUnreadable
						? { kind: 'failed', reason: 'unreadable' }
						: null,
	);

	function retryPen() {
		pen = null;
	}

	let fittedFor = $state<string | null>(null);
	$effect(() => {
		const key = `${current?.preview_token ?? 'directions'}:${penJson ? 'pen' : 'scene'}:${openPencilModel.frames.length}`;
		if (canvasEngine !== 'openpencil' || !stageEl || fittedFor === key || openPencilModel.frames.length === 0) return;
		fittedFor = key;
		fitPen();
	});

	function fitFrameBounds(left: number, top: number, right: number, bottom: number, room: { w: number; h: number }) {
		const nextZoom = Math.min(fitZoom(room.w, right - left), fitZoom(room.h, bottom - top));
		zoom = nextZoom;
		panX = (room.w - (right - left) * nextZoom) / 2 - left * nextZoom;
		panY = Math.max(FIT_TOP, (room.h - (bottom - top) * nextZoom) / 2) - top * nextZoom;
	}

	function focusDirectionFrame(index: number) {
		const frames = openPencilModel.frames;
		if (!stageEl || frames.length === 0) return;
		const frame = frames[index] ?? frames[0];
		const room = { w: stageEl.clientWidth || 1200, h: stageEl.clientHeight || 800 };
		fitFrameBounds(frame.x, frame.y, frame.x + frame.width, frame.y + frame.height, room);
	}

	function fitPen() {
		const frames = openPencilModel.frames;
		if (!stageEl || frames.length === 0) return;
		const left = Math.min(...frames.map((f) => f.x));
		const top = Math.min(...frames.map((f) => f.y));
		const right = Math.max(...frames.map((f) => f.x + f.width));
		const bottom = Math.max(...frames.map((f) => f.y + f.height));
		const room = { w: stageEl.clientWidth || 1200, h: stageEl.clientHeight || 800 };
		const allZoom = Math.min(fitZoom(room.w, right - left), fitZoom(room.h, bottom - top));
		if (frames.length > 1 && (right - left) * allZoom > room.w - 32) {
			focusDirectionFrame(selectedDirectionIndex);
			return;
		}
		fitFrameBounds(left, top, right, bottom, room);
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
				hit.target.kind === 'page' || hit.target.kind === 'direction-cta' ? 'section' : hit.target.kind;
			selection = {
				id: hit.target.elementId,
				kind,
				label: hit.target.label,
				page: hit.target.pagePath ?? shownPage,
				tag: 'section',
				text: hit.target.label,
				point: hit.pin,
			};
			if (hit.target.pagePath) shownPage = hit.target.pagePath;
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

	let sendingDirection = $state(false);
	let directionSent = $state(false);
	let directionError = $state('');

	let added = $state<StudioFeedback[]>([]);
	const feedback = $derived([...given, ...added.filter((a) => !given.some((g) => g.id === a.id))]);
	const canvasPins = $derived<CanvasPin[]>(
		current
			? feedback
					.filter((f) => f.status === 'open' && f.element_id)
					.map((f) => ({
						number: f.number,
						pagePath: f.page,
						elementId: f.element_id,
						x: f.pin?.x ?? 0.5,
						y: f.pin?.y ?? 0,
					}))
			: [],
	);

	let sending = $state(false);
	let feedbackError = $state('');
	const pinDraft = $derived(current ? elementPinDraft(current.version, selection, pinWords, pinInteraction) : null);

	$effect(() => {
		for (const pageFrame of Object.values(canvasFrames)) {
			pageFrame?.contentWindow?.postMessage(modeMessage(picking), '*');
		}
	});

	$effect(() => {
		if (current) {
			for (const [pagePath, pageFrame] of Object.entries(canvasFrames)) {
				pageFrame?.contentWindow?.postMessage(annotateMessage(annotationsOn(feedback, current, pagePath)), '*');
			}
		}
	});

	function tellAll(message: object) {
		for (const pageFrame of Object.values(canvasFrames)) {
			pageFrame?.contentWindow?.postMessage(message, '*');
		}
	}

	function isKnownFrame(source: MessageEventSource | null): source is Window {
		if (!source) return false;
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
		versionMenuOpen = false;
		confirming = false;
		shownPage = ENTRY_PAGE;
		selection = null;
		pinPopoverOpen = false;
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

	$effect(() => {
		const el = viewportEl;
		if (!el) return;
		const onDown = (event: PointerEvent) => {
			if (event.pointerType === 'mouse' && event.button !== 0 && event.button !== 1) return;
			const target = event.target as HTMLElement | null;
			if (target?.closest('button, a, input, textarea, select, iframe, [data-part="pin-popover"]')) return;
			el.setPointerCapture(event.pointerId);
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
		};
		const onMove = (event: PointerEvent) => {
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
		};
		const onUp = (event: PointerEvent) => {
			if (el.hasPointerCapture(event.pointerId)) el.releasePointerCapture(event.pointerId);
			framePointers.delete(event.pointerId);
			if (framePointers.size < 2) framePinch = null;
			isPanning = false;
			panOrigin = null;
		};
		const onWheel = (event: WheelEvent) => {
			event.preventDefault();
			if (event.ctrlKey || event.metaKey) {
				zoom = clampZoom(zoom + (event.deltaY < 0 ? WHEEL_ZOOM_STEP : -WHEEL_ZOOM_STEP));
			} else {
				panX -= event.deltaX;
				panY -= event.deltaY;
			}
		};
		el.addEventListener('pointerdown', onDown);
		el.addEventListener('pointermove', onMove);
		el.addEventListener('pointerup', onUp);
		el.addEventListener('pointercancel', onUp);
		el.addEventListener('wheel', onWheel, { passive: false });
		return () => {
			el.removeEventListener('pointerdown', onDown);
			el.removeEventListener('pointermove', onMove);
			el.removeEventListener('pointerup', onUp);
			el.removeEventListener('pointercancel', onUp);
			el.removeEventListener('wheel', onWheel);
		};
	});

	async function savePinFeedback(event: SubmitEvent) {
		event.preventDefault();
		if (!pinDraft || sending) return;
		sending = true;
		feedbackError = '';
		try {
			const response = await fetch(`${apiBase}/feedback`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(pinDraft),
			});
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				feedbackError = plainError(refused?.message, m.studio_feedback_failed());
				return;
			}
			added = [...added, (await response.json()) as StudioFeedback];
			pinWords = '';
			pinInteraction = false;
			pinPopoverOpen = false;
			pushToast(m.studio_pin_save(), 'ok');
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
			const response = await fetch(`${apiBase}/refine`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ text }),
			});
			if (!response.ok) {
				directionError = m.studio_refine_failed();
				return;
			}
			directionSent = true;
			pushToast(m.studio_refine_sent(), 'info');
		} catch {
			directionError = m.studio_refine_failed();
		} finally {
			sendingDirection = false;
		}
	}

	function useDirection(direction: StudioDirection) {
		void sendDirectionMessage(pickDirectionMessage(direction));
	}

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
			const response = await fetch(`${apiBase}/approval`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ version: current.version }),
			});
			if (!response.ok) {
				approveError = m.studio_approve_failed();
				return;
			}
			approvedHere = (await response.json()) as StudioApproval;
			confirming = false;
			pushToast(m.studio_approved(), 'ok');
		} catch {
			approveError = m.studio_approve_failed();
		} finally {
			approving = false;
		}
	}

	let selectedDirectionId = $state<string | null>(null);
	const defaultDirectionId = $derived(directionList.find((d) => d.recommended)?.id ?? directionList[0]?.id ?? null);
	const effectiveDirectionId = $derived(
		selectedDirectionId && directionList.some((d) => d.id === selectedDirectionId)
			? selectedDirectionId
			: defaultDirectionId,
	);
	const selectedDirectionIndex = $derived(
		Math.max(0, directionList.findIndex((d) => d.id === effectiveDirectionId)),
	);
	const selectedDirection = $derived<StudioDirection | null>(directionList[selectedDirectionIndex] ?? null);
	const showDirectionPicker = $derived(
		Boolean(current && directionList.length >= 2 && approval?.version !== current.version),
	);
	const showDirectionSkeleton = $derived(Boolean(!current && directionList.length === 0 && soraActivity?.active));

	let buildingDirection = $state(false);
	let buildDirectionError = $state('');
	let sentToKodaSlot = $state<number | null>(null);

	function pickDirectionSlot(directionId: string) {
		selectedDirectionId = directionId;
		buildDirectionError = '';
		const idx = directionList.findIndex((d) => d.id === directionId);
		if (idx >= 0 && canvasEngine === 'openpencil' && stageEl && openPencilModel.frames.length > 1) {
			const frames = openPencilModel.frames;
			const left = Math.min(...frames.map((f) => f.x));
			const right = Math.max(...frames.map((f) => f.x + f.width));
			const roomW = stageEl.clientWidth || 1200;
			if ((right - left) * fitZoom(roomW, right - left) > roomW - 32) {
				focusDirectionFrame(idx);
			}
		}
	}

	function handleDirectionKeydown(event: KeyboardEvent, idx: number) {
		if (directionList.length < 2) return;
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % directionList.length;
		} else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + directionList.length) % directionList.length;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		pickDirectionSlot(directionList[nextIdx].id);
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
				buildDirectionError = plainError(refused?.message, m.studio_approve_failed());
				return;
			}
			const outcome = (await response.json()) as StudioSelectAndBuildOutcome;
			approvedHere = outcome.approval;
			sentToKodaSlot = slotNumber;
			confirming = false;
			pushToast(m.studio_sent_to_koda({ number: String(slotNumber) }), 'ok');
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

	async function applyPalettePreset(paletteId: string) {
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
					palette_id: paletteId,
					...(screenId ? { screen_id: screenId } : {}),
				}),
			});
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				swapPaletteError = plainError(refused?.message, m.studio_swap_palette_failed());
				return;
			}
			const outcome = (await response.json()) as StudioSwapPaletteOutcome;
			paletteAppliedName = outcome.palette_name;
			paletteMenuOpen = false;
			pushToast(m.studio_palette_applied({ name: outcome.palette_name }), 'ok');
			await refresh();
		} catch {
			swapPaletteError = m.studio_swap_palette_failed();
		} finally {
			swappingPalette = false;
		}
	}

	async function runExport(format: ExportFormat) {
		if (!current) return;
		exportMenuOpen = false;
		const kind = EXPORT_KINDS[format]();
		const pendingId = pushToast(
			m.studio_export_making({ kind }),
			'info',
			m.studio_export_making_detail({ version: String(current.version) }),
			0,
		);
		const made = await exportVersion(sessionId, current.version, format, fetch, { theme: themeOverride });
		dismissToast(pendingId);
		if (made.ok) {
			saveFile(made.blob, made.name);
			pushToast(m.studio_export_ready({ kind }), 'ok', `${made.name} · ${fileSize(made.size)}`);
			return;
		}
		const detail = plainError(made.reason, m.studio_export_nothing_charged());
		pushToast(m.studio_export_failed({ kind }), 'danger', detail);
	}

	async function copyStudioLink() {
		exportMenuOpen = false;
		if (typeof window === 'undefined' || !current) return;
		const url = new URL(`/chat/${encodeURIComponent(sessionId)}/design`, window.location.origin);
		url.searchParams.set('version', String(current.version));
		try {
			await navigator.clipboard.writeText(url.toString());
			copiedLink = true;
			pushToast(m.copy_done(), 'ok');
			setTimeout(() => {
				copiedLink = false;
			}, 2000);
		} catch {
			pushToast(m.studio_refine_failed(), 'danger');
		}
	}

	let asking = $state(false);
	let asked = $state(false);
	let askError = $state('');
	const request = $derived(refineMessage('', feedback, (numbers) => m.studio_refine_default({ numbers })));

	async function askSora() {
		if (!request || asking) return;
		asking = true;
		askError = '';
		try {
			const response = await fetch(`${apiBase}/refine`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ text: request }),
			});
			if (!response.ok) {
				askError = m.studio_refine_failed();
				return;
			}
			asked = true;
			pushToast(m.studio_refine_sent(), 'info');
		} catch {
			askError = m.studio_refine_failed();
		} finally {
			asking = false;
		}
	}

	async function refresh() {
		await (onrefresh ? onrefresh() : invalidateAll());
		added = [];
		approvedHere = null;
		pickedVersion = null;
	}

	function showFeedback(item: StudioFeedback) {
		if (!current || !item.page || !current.pages.some((p) => p.path === item.page)) return;
		shownPage = item.page;
		const element = current.elements.find((e) => e.id === item.element_id && e.pages.includes(item.page as string));
		if (!element) return;
		selection = {
			id: element.id,
			page: item.page,
			kind: element.kind,
			label: element.label,
			tag: '',
			text: '',
			point: null,
		};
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

{#snippet pinForm()}
	{#if selection}
		<div class="ds-pin-head">
			<strong class="ds-pin-title">{selection.label}</strong>
			<span class="ds-pin-kind">{KIND_LABELS[selection.kind]}</span>
		</div>
		<form class="ds-pin-form" onsubmit={savePinFeedback}>
			<Textarea
				rows={3}
				maxlength={FEEDBACK_CHARS}
				bind:value={pinWords}
				placeholder={m.studio_feedback_placeholder()}
				error={feedbackError || undefined}
			/>
			<Checkbox bind:checked={pinInteraction} label={m.studio_feedback_interaction()} />
			<div class="ds-pin-actions">
				<Button variant="secondary" size="sm" onclick={() => (pinPopoverOpen = false)}>
					<span>{m.studio_approve_cancel()}</span>
				</Button>
				<Button type="submit" variant="primary" size="sm" disabled={!pinDraft || sending} loading={sending}>
					<span>{m.studio_pin_save()}</span>
				</Button>
			</div>
		</form>
	{/if}
{/snippet}

<div class="ds-shell" data-embedded={embedded ? 'true' : undefined} data-testid="design-canvas">
	<TopBar surface="frosted">
		{#snippet leading()}
			{#if !embedded}
				<Button
					variant="ghost"
					size="sm"
					iconOnly
					href={onBack ? undefined : resolvedBackHref}
					ariaLabel={m.studio_back()}
					class="ds-back-btn"
					onclick={onBack}
				>
					<Icon icon={ArrowLeft} size={16} />
				</Button>
			{/if}
			<span class="ds-mascot-wrap" aria-hidden="true">
				<Mascot
					agent="sora"
					size={20}
					live
					mood={soraActivity?.active ? 'thinking' : approval?.version === current?.version ? 'happy' : 'idle'}
				/>
			</span>
			<div class="ds-brand">
				{#if embedded}
					<h2 class="ds-heading">{current ? current.title : m.studio_title()}</h2>
				{:else}
					<h1 class="ds-heading">{current ? current.title : m.studio_title()}</h1>
				{/if}
				{#if current}
					<span class="ds-sub">
						{activeDirection?.name ?? current.direction_id} · {m.studio_version({ version: current.version })}
					</span>
				{/if}
			</div>
		{/snippet}

		{#snippet trailing()}
			{#if current}
				{#if versions.length > 1}
					<Popover bind:open={versionMenuOpen} align="end" ariaLabel={m.studio_versions()}>
						{#snippet trigger()}
							<button
								type="button"
								class="ds-top-trigger"
								data-testid="version-picker-trigger"
								aria-expanded={versionMenuOpen}
								aria-haspopup="menu"
								onclick={() => (versionMenuOpen = !versionMenuOpen)}
							>
								<span class="ds-tabular">v{current.version}</span>
								<Icon icon={ChevronDown} size={14} />
							</button>
						{/snippet}
						{#snippet content()}
							<div class="ds-menu-list" role="menu" aria-label={m.studio_versions()}>
								<span class="ds-menu-heading">{m.studio_versions()}</span>
								{#each versions as item (item.version)}
									<button
										type="button"
										role="menuitem"
										class="ds-menu-item"
										data-active={item.version === current.version ? 'true' : undefined}
										onclick={() => openVersion(item.version)}
									>
										<span class="ds-menu-item-main">
											<span class="ds-menu-item-title">{m.studio_version({ version: item.version })}</span>
											<span class="ds-menu-item-sub">{item.title}</span>
										</span>
										<span class="ds-menu-item-tags">
											{#if item.version === newest}
												<Badge tone="neutral">{m.studio_latest()}</Badge>
											{/if}
											{#if approval?.version === item.version}
												<Badge tone="accent">{m.studio_approved()}</Badge>
											{/if}
										</span>
									</button>
								{/each}
							</div>
						{/snippet}
					</Popover>
				{/if}

				{#if canvasEngine === 'frames' && !isCompact}
					<div class="ds-device-group" role="group" aria-label={m.studio_title()}>
						{#each DEVICES as option (option.device)}
							<button
								type="button"
								class="ds-device-btn"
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

				<Popover
					bind:open={exportMenuOpen}
					align="end"
					ariaLabel={m.studio_export_title({ version: String(current.version) })}
				>
					{#snippet trigger()}
						<button
							type="button"
							class="ds-top-trigger"
							aria-label={m.studio_export()}
							aria-expanded={exportMenuOpen}
							aria-haspopup="menu"
							onclick={() => (exportMenuOpen = !exportMenuOpen)}
						>
							<Icon icon={Download} size={14} />
							<span class="ds-export-label">{m.studio_export()}</span>
							<Icon icon={ChevronDown} size={13} />
						</button>
					{/snippet}
					{#snippet content()}
						<div class="ds-menu-list" role="menu" aria-label={m.studio_export_title({ version: String(current.version) })}>
							<span class="ds-menu-heading">{m.studio_export_title({ version: String(current.version) })}</span>
							{#if isPenPreview(current)}
								<button type="button" role="menuitem" class="ds-menu-item" onclick={() => void runExport('png')}>
									<span class="ds-menu-item-row">
										<Icon icon={Image} size={15} />
										<span>{m.studio_export_png()}</span>
									</span>
								</button>
								<button type="button" role="menuitem" class="ds-menu-item" onclick={() => void runExport('pdf')}>
									<span class="ds-menu-item-row">
										<Icon icon={FileText} size={15} />
										<span>{m.studio_export_pdf()}</span>
									</span>
								</button>
							{/if}
							<button type="button" role="menuitem" class="ds-menu-item" onclick={() => void copyStudioLink()}>
								<span class="ds-menu-item-row">
									<Icon icon={copiedLink ? Check : Link2} size={15} />
									<span>{copiedLink ? m.copy_done() : m.workspace_copy_link()}</span>
								</span>
							</button>
						</div>
					{/snippet}
				</Popover>

				{#if approval?.version === current.version}
					<Badge tone="accent">
						<Icon icon={BadgeCheck} size={13} />
						<span>{m.studio_approved()}</span>
					</Badge>
				{:else if !showDirectionPicker}
					<Button
						variant="primary"
						size="sm"
						onclick={() => {
							approveError = '';
							confirming = true;
						}}
					>
						<span>{isCompact ? m.studio_phone_approve() : m.studio_approve()}</span>
					</Button>
				{/if}
			{/if}
		{/snippet}
	</TopBar>

	{#if directionSent || directionError}
		<div class="ds-notice-strip">
			{#if directionError}
				<StateBanner kind="error" title={directionError} />
			{:else}
				<div class="ds-status-bar" role="status">
					<span class="ds-status-copy">{m.studio_refine_sent()}</span>
					<Button variant="secondary" size="sm" onclick={() => void refresh()}>
						<span>{m.studio_refine_refresh()}</span>
					</Button>
				</div>
			{/if}
		</div>
	{/if}

	{#if sentToKodaSlot !== null && approval?.version === current?.version}
		<div class="ds-handoff-strip" role="status" data-testid="sent-to-koda-banner">
			<div class="ds-handoff-copy">
				<Mascot agent="koda" size={20} live mood="happy" />
				<span>{m.studio_sent_to_koda({ number: String(sentToKodaSlot) })}</span>
			</div>
			{#if !embedded}
				<Button variant="secondary" size="sm" href={resolvedBackHref}>
					<span>{m.studio_refine_chat()}</span>
				</Button>
			{/if}
		</div>
	{/if}

	{#if showDirectionPicker && selectedDirection}
		<section
			class="ds-picker"
			aria-label={m.studio_direction_picker_label()}
			data-testid="direction-picker-bar"
		>
			<div class="ds-picker-main">
				<div
					class="ds-direction-list"
					role="radiogroup"
					aria-label={m.studio_direction_picker_label()}
					data-nv-scroll
				>
					{#each directionList as dir, idx (dir.id)}
						{@const chosen = dir.id === effectiveDirectionId}
						<button
							type="button"
							role="radio"
							aria-checked={chosen}
							tabindex={chosen ? 0 : -1}
							data-testid={`direction-card-${idx + 1}`}
							data-chosen={chosen ? 'true' : undefined}
							class="ds-direction-card"
							onclick={() => pickDirectionSlot(dir.id)}
							onkeydown={(event) => handleDirectionKeydown(event, idx)}
						>
							<span class="ds-radio-dot" data-chosen={chosen ? 'true' : undefined} aria-hidden="true"></span>
							<span class="ds-dir-copy">
								<span class="ds-dir-head">
									<span class="ds-dir-slot">{m.studio_direction_slot({ number: String(idx + 1) })}</span>
									<span class="ds-dir-name">{dir.name}</span>
								</span>
								<span class="ds-dir-meta">
									<span class="ds-swatches" aria-hidden="true">
										{#each dir.palette.slice(0, 3) as swatch (`${swatch.name}-${swatch.hex}`)}
											<span class="ds-swatch" style:background-color={swatch.hex}></span>
										{/each}
									</span>
									<span class="ds-dir-font">{dir.typography.heading}</span>
								</span>
							</span>
						</button>
					{/each}
				</div>

				<div
					class="ds-picker-actions"
					data-count={current && isPenPreview(current) ? '3' : '2'}
				>
					{#if current && isPenPreview(current)}
						<div class="ds-palette-wrap">
							<Popover bind:open={paletteMenuOpen} align="end" ariaLabel={m.studio_swap_palette_title()}>
								{#snippet trigger()}
									<button
										type="button"
										class="ds-action-btn ds-action-secondary"
										data-testid="swap-palette-trigger"
										aria-expanded={paletteMenuOpen}
										aria-haspopup="menu"
										disabled={swappingPalette || buildingDirection}
										onclick={() => {
											paletteMenuOpen = !paletteMenuOpen;
											swapPaletteError = '';
										}}
									>
										<Icon icon={Palette} size={15} />
										<span>{swappingPalette ? m.studio_swapping_palette() : m.studio_swap_palette()}</span>
									</button>
								{/snippet}
								{#snippet content()}
									<div
										class="ds-palette-menu"
										data-testid="palette-swap-popover"
										role="menu"
										aria-label={m.studio_swap_palette_title()}
									>
										<span class="ds-menu-heading">{m.studio_swap_palette_title()}</span>
										{#each STUDIO_PALETTE_PRESETS as preset (preset.id)}
											<button
												type="button"
												role="menuitem"
												class="ds-palette-item"
												data-testid={`palette-preset-${preset.id}`}
												disabled={swappingPalette}
												onclick={() => void applyPalettePreset(preset.id)}
											>
												<span class="ds-palette-item-left">
													<span class="ds-swatches" aria-hidden="true">
														{#each preset.swatches as hex (hex)}
															<span class="ds-swatch-lg" style:background-color={hex}></span>
														{/each}
													</span>
													<span class="ds-palette-name">{preset.name}</span>
												</span>
												<Badge tone="neutral">{preset.mode === 'dark' ? 'Dark' : 'Light'}</Badge>
											</button>
										{/each}
									</div>
								{/snippet}
							</Popover>
						</div>
					{/if}

					<button
						type="button"
						class="ds-action-btn ds-action-secondary"
						data-testid="generate-more-directions"
						disabled={sendingDirection || buildingDirection || swappingPalette}
						onclick={generateThreeMore}
					>
						<Icon icon={RefreshCw} size={15} />
						<span>{m.studio_generate_more()}</span>
					</button>

					<button
						type="button"
						class="ds-action-btn ds-action-primary"
						data-testid="build-with-direction-cta"
						disabled={buildingDirection || swappingPalette}
						aria-busy={buildingDirection ? 'true' : undefined}
						onclick={() => void buildSelectedDirection()}
					>
						<span>
							{buildingDirection
								? m.studio_building_with_design()
								: m.studio_build_with_design({ number: String(selectedDirectionIndex + 1) })}
						</span>
						{#if !buildingDirection}
							<Icon icon={ArrowRight} size={15} />
						{/if}
					</button>
				</div>
			</div>

			{#if paletteAppliedName}
				<p class="ds-palette-status" role="status" data-testid="palette-applied-status">
					<Icon icon={BadgeCheck} size={14} />
					<span>{m.studio_palette_applied({ name: paletteAppliedName })}</span>
				</p>
			{/if}

			{#if buildDirectionError || swapPaletteError}
				<div class="ds-picker-error">
					<StateBanner kind="error" title={buildDirectionError || swapPaletteError} />
				</div>
			{/if}
		</section>
	{/if}

	{#if showDirectionSkeleton}
		<section class="ds-loading-stage" aria-busy="true" data-testid="directions-skeleton">
			<div class="ds-loading-head">
				<Mascot agent="sora" size={32} live mood="thinking" />
				<p class="ds-loading-title" role="status">
					{soraActivity?.label || m.studio_directions_loading()}
				</p>
			</div>
			<div class="ds-skeleton-grid">
				{#each [1, 2, 3] as slot (slot)}
					<Card elevation="panel" padding="md">
						<div class="ds-skel-card">
							<div class="ds-skel-head">
								<span class="ds-skel-slot">{m.studio_direction_slot({ number: String(slot) })}</span>
								<Skeleton shape="line" width="68px" height="12px" />
							</div>
							<div class="ds-skel-preview">
								<Skeleton shape="card" height="184px" />
							</div>
							<Skeleton shape="line" width="78%" height="12px" />
							<Skeleton shape="line" width="52%" height="12px" />
						</div>
					</Card>
				{/each}
			</div>
		</section>
	{:else if !current && directionList.length === 0 && !soraActivity?.active}
		<section class="ds-empty-stage" data-testid="studio-empty">
			<div class="ds-empty-card">
				<Mascot agent="sora" size={32} live mood="idle" />
				<h2 class="ds-empty-title">{m.studio_empty_title()}</h2>
				<p class="ds-empty-body">{m.studio_empty_body()}</p>
				{#if !embedded}
					<div class="ds-empty-foot">
						<Button variant="secondary" size="md" href={resolvedBackHref}>
							<Icon icon={ArrowLeft} size={15} />
							<span>{m.studio_back()}</span>
						</Button>
					</div>
				{/if}
			</div>
		</section>
	{:else}
		<div class="ds-stage" bind:this={stageEl}>
			{#if canvasEngine === 'openpencil'}
				<OpenPencilViewer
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
					loading={penNotice?.kind === 'loading'}
					errorTitle={penNotice?.kind === 'failed' ? m.studio_pen_failed_title() : undefined}
					errorDetail={penNotice?.kind === 'failed'
						? penNotice.reason === 'unreachable'
							? m.studio_pen_unreachable()
							: m.studio_pen_unreadable()
						: undefined}
					onretry={retryPen}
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
			{:else if current}
				<div
					bind:this={viewportEl}
					class="ds-frames-viewport"
					data-nv-dot-canvas
					data-panning={tool === 'move' ? 'true' : undefined}
					data-testid="spatial-canvas-viewport"
				>
					<div
						class="ds-frames-plane"
						style:transform={`translate(${panX}px, ${panY}px) scale(${zoom})`}
						data-testid="spatial-canvas-plane"
					>
						{#each [...splitPages.systemPages, ...splitPages.flowPages] as pageItem (pageItem.path)}
							<article class="ds-artboard" data-artboard-page={pageItem.path} style:width={`${canvasBoardWidth}px`}>
								<span class="ds-artboard-label">{pageItem.title}</span>
								{#key `${current.preview_token}/${pageItem.path}`}
									<iframe
										bind:this={canvasFrames[pageItem.path]}
										class="ds-artboard-frame"
										data-inert={tool === 'move' ? 'true' : undefined}
										style:width={`${canvasBoardWidth}px`}
										src={previewUrl(current, pageItem.path)}
										sandbox="allow-scripts"
										referrerpolicy="no-referrer"
										title={m.studio_frame_title({ title: pageItem.title })}
									></iframe>
								{/key}
							</article>
						{/each}
					</div>
				</div>
			{/if}

			{#if pinPopoverOpen && selection && current && !isCompact}
				<aside
					data-part="pin-popover"
					data-testid="direct-pin-popover"
					aria-label={m.studio_feedback_label()}
					class="ds-pin-popover"
					style:left={pinAt
						? `${Math.max(POPOVER_MARGIN, Math.min(pinAt.x + POPOVER_MARGIN, (stageEl?.clientWidth ?? 0) - POPOVER_WIDTH - POPOVER_MARGIN))}px`
						: undefined}
					style:top={pinAt
						? `${Math.max(POPOVER_MARGIN, Math.min(pinAt.y, (stageEl?.clientHeight ?? 0) - POPOVER_HEIGHT - POPOVER_MARGIN))}px`
						: undefined}
					style:right={pinAt ? 'auto' : undefined}
				>
					{@render pinForm()}
				</aside>
			{/if}

			{#if waiting > 0}
				<div
					data-testid="revise-with-sora-bar"
					class="ds-revise-bar"
					role="region"
					aria-label={m.studio_refine_title()}
				>
					<Mascot agent="sora" size={20} live mood={asking ? 'thinking' : 'idle'} />
					<span class="ds-revise-count">{m.studio_revise_bar_count({ count: waiting })}</span>
					{#if asked}
						<span class="ds-revise-sent" role="status">{m.studio_refine_sent()}</span>
						<Button variant="secondary" size="sm" onclick={() => void refresh()}>
							<span>{m.studio_refine_refresh()}</span>
						</Button>
					{:else}
						<Button variant="primary" size="sm" disabled={asking} loading={asking} onclick={() => void askSora()}>
							<span>{m.studio_revise_cta()}</span>
						</Button>
					{/if}
					{#if askError}
						<span class="ds-revise-err" role="alert">{askError}</span>
					{/if}
				</div>
			{/if}

			<div class="ds-toolbar-wrap">
				<div class="ds-toolbar" role="toolbar" aria-label={m.studio_tools()} data-nv-scroll>
					{#each TOOLS as option (option.tool)}
						<button
							type="button"
							class="ds-tool-btn"
							data-active={tool === option.tool ? 'true' : undefined}
							aria-pressed={tool === option.tool}
							aria-label={`${option.label} (${option.key})`}
							title={`${option.label} (${option.key})`}
							onclick={() => pickTool(option.tool)}
						>
							<Icon icon={option.icon} size={16} />
						</button>
					{/each}

					<span class="ds-tool-sep" aria-hidden="true"></span>

					<button
						type="button"
						class="ds-tool-btn"
						aria-label={m.studio_zoom_out()}
						title={m.studio_zoom_out()}
						onclick={zoomOut}
					>
						<Icon icon={ZoomOut} size={16} />
					</button>
					<button
						type="button"
						class="ds-zoom-btn"
						data-testid="canvas-zoom-label"
						aria-label={m.studio_zoom_fit()}
						title={m.studio_zoom_fit()}
						onclick={fitCanvas}
					>
						{zoomLabel(zoom)}
					</button>
					<button
						type="button"
						class="ds-tool-btn"
						aria-label={m.studio_zoom_in()}
						title={m.studio_zoom_in()}
						onclick={zoomIn}
					>
						<Icon icon={ZoomIn} size={16} />
					</button>
					<button
						type="button"
						class="ds-tool-btn ds-fit-btn"
						aria-label={m.studio_zoom_fit()}
						title={m.studio_zoom_fit()}
						onclick={fitCanvas}
					>
						<Icon icon={Maximize2} size={15} />
					</button>

					{#if canvasEngine === 'openpencil'}
						{#if openPencilModel.themes.some((t) => t.toLowerCase() === 'light') && openPencilModel.themes.some((t) => t.toLowerCase() === 'dark')}
							<span class="ds-tool-sep" aria-hidden="true"></span>
							<button
								type="button"
								class="ds-tool-btn"
								data-selected={themeOverride === 'light' ? 'true' : undefined}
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
								class="ds-tool-btn"
								data-selected={themeOverride === 'dark' ? 'true' : undefined}
								data-testid="canvas-theme-dark"
								aria-pressed={themeOverride === 'dark'}
								aria-label={m.studio_theme_dark()}
								title={m.studio_theme_dark()}
								onclick={() => (themeOverride = themeOverride === 'dark' ? null : 'dark')}
							>
								<Icon icon={Moon} size={16} />
							</button>
						{/if}

						<span class="ds-tool-sep" aria-hidden="true"></span>
						<button
							type="button"
							class="ds-tool-btn"
							data-selected={inspectorOpen ? 'true' : undefined}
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
		</div>
	{/if}

	{#if isCompact && selection && current}
		<Dialog bind:open={pinPopoverOpen} title={m.studio_feedback_label()} subtitle={selection.label} size="sm">
			<div data-testid="direct-pin-popover">
				{@render pinForm()}
			</div>
		</Dialog>
	{/if}

	{#if current}
		<Dialog
			bind:open={confirming}
			title={m.studio_approve_question({ version: current.version })}
			size="sm"
		>
			<p class="ds-dialog-copy">
				{m.studio_approve_explain()}
				{#if waiting > 0}
					{' '}
					{m.studio_approve_waiting({ count: waiting })}
				{/if}
			</p>
			{#if approveError}
				<StateBanner kind="error" title={approveError} />
			{/if}
			{#snippet footer()}
				<div class="ds-dialog-foot">
					<Button variant="secondary" size="md" onclick={() => (confirming = false)}>
						<span>{m.studio_approve_cancel()}</span>
					</Button>
					<Button variant="primary" size="md" disabled={approving} loading={approving} onclick={() => void approve()}>
						<span>{m.studio_approve_confirm({ version: current.version })}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>
	{/if}

	<Toast items={toastItems} />
</div>

<style>
	.ds-shell {
		display: flex;
		flex-direction: column;
		width: 100%;
		height: 100dvh;
		min-height: 0;
		overflow: hidden;
		background: var(--nv-bg);
		color: var(--nv-text);
	}

	.ds-shell > :global(.tb-bar) {
		position: relative;
		z-index: 40;
	}

	.ds-shell[data-embedded='true'] {
		height: 100%;
	}

	.ds-mascot-wrap {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
	}

	.ds-brand {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.ds-heading {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.25;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.ds-sub {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		line-height: 1.25;
		color: var(--nv-text-2);
	}

	.ds-tabular {
		font-variant-numeric: tabular-nums;
	}

	.ds-top-trigger {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 30px;
		padding-inline: 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
		font: 600 var(--nv-text-meta) / 1 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-top-trigger:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-top-trigger:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}
	}

	.ds-device-group {
		display: inline-flex;
		align-items: center;
		gap: 2px;
		padding: 2px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.ds-device-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 28px;
		border-radius: var(--nv-r-xs);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ds-device-btn::after {
		content: '';
		position: absolute;
		inset: -2px 0;
	}

	.ds-device-btn[aria-pressed='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-device-btn:hover:not([aria-pressed='true']) {
			color: var(--nv-text);
		}
	}

	.ds-menu-list,
	.ds-palette-menu {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 224px;
	}

	.ds-palette-menu {
		min-width: 264px;
	}

	.ds-menu-heading {
		padding: 6px 8px 4px;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.ds-menu-item,
	.ds-palette-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		width: 100%;
		min-height: 36px;
		padding: 7px 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font: 500 var(--nv-text-control) / 1.3 inherit;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		transition: background var(--nv-dur-fast) ease;
	}

	.ds-menu-item[data-active='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ds-palette-item:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-menu-item:hover,
		.ds-palette-item:hover:not(:disabled) {
			background: var(--nv-surface-hover);
		}
	}

	.ds-menu-item-row {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.ds-menu-item-main {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 1px;
	}

	.ds-menu-item-title {
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.ds-menu-item-sub {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ds-menu-item-tags {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
	}

	.ds-palette-item-left {
		display: inline-flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.ds-palette-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-weight: 500;
	}

	.ds-notice-strip,
	.ds-handoff-strip {
		padding: 10px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ds-status-bar,
	.ds-handoff-strip {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.ds-status-copy {
		font-size: var(--nv-text-control);
		color: var(--nv-text-2);
	}

	.ds-handoff-strip {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: var(--nv-text-control);
		font-weight: 600;
	}

	.ds-handoff-copy {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.ds-picker {
		position: relative;
		z-index: 30;
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ds-picker-main {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.ds-direction-list {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: stretch;
		gap: 8px;
		overflow-x: auto;
		touch-action: pan-x pan-y;
		padding-bottom: 2px;
	}

	.ds-direction-card {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 10px;
		min-height: 48px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.ds-direction-card:active {
		transform: scale(0.98);
	}

	.ds-direction-card[data-chosen='true'] {
		background: var(--nv-accent-soft);
		border-color: var(--nv-accent);
		color: var(--nv-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-direction-card:hover:not([data-chosen='true']) {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.ds-radio-dot {
		position: relative;
		display: inline-flex;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 1.5px solid var(--nv-input-border);
		background: var(--nv-surface);
	}

	.ds-radio-dot[data-chosen='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent);
	}

	.ds-radio-dot[data-chosen='true']::after {
		content: '';
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-ink);
	}

	.ds-dir-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 3px;
	}

	.ds-dir-head {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: var(--nv-text-control);
		line-height: 1.25;
	}

	.ds-dir-slot {
		font-weight: 600;
		color: var(--nv-text);
		white-space: nowrap;
	}

	.ds-dir-name {
		max-width: 16ch;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--nv-text-2);
	}

	.ds-dir-meta {
		display: flex;
		align-items: center;
		gap: 6px;
		font-size: var(--nv-text-meta);
		line-height: 1.2;
		color: var(--nv-text-2);
	}

	.ds-swatches {
		display: inline-flex;
		align-items: center;
		gap: 3px;
	}

	.ds-swatch {
		width: 10px;
		height: 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
	}

	.ds-swatch-lg {
		width: 12px;
		height: 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
	}

	.ds-dir-font {
		max-width: 18ch;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ds-picker-actions {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.ds-palette-wrap {
		display: inline-flex;
	}

	.ds-action-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-height: 36px;
		padding-inline: 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		font: 600 var(--nv-text-control) / 1 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) ease;
	}

	.ds-action-btn :global(svg) {
		flex-shrink: 0;
	}

	.ds-action-btn:active:not(:disabled) {
		transform: scale(0.97);
	}

	.ds-action-btn:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.ds-action-secondary {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.ds-action-primary {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		padding-inline: 14px;
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-action-secondary:hover:not(:disabled) {
			background: var(--nv-surface-hover);
		}

		.ds-action-primary:hover:not(:disabled) {
			filter: brightness(1.06);
		}
	}

	.ds-palette-status {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		margin: 0;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		color: var(--nv-accent-text);
	}

	.ds-picker-error {
		width: 100%;
	}

	@container (max-width: 860px) {
		.ds-picker-main {
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
		}

		.ds-picker-actions {
			justify-content: flex-end;
		}
	}

	@container (max-width: 480px) {
		.ds-picker-actions[data-count='3'] {
			display: grid;
			width: 100%;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}

		.ds-picker-actions[data-count='2'] {
			display: grid;
			width: 100%;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.ds-palette-wrap,
		.ds-palette-wrap :global(.nv-pop-wrap) {
			display: flex;
			width: 100%;
		}

		.ds-action-btn {
			width: 100%;
			min-height: 44px;
			padding-inline: 10px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}

		.ds-picker-actions[data-count='3'] .ds-action-primary {
			grid-column: 1 / -1;
		}
	}

	@container (max-width: 340px) {
		.ds-action-btn {
			padding-inline: 6px;
			gap: 5px;
			font-size: var(--nv-text-meta);
		}
	}

	.ds-loading-stage {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 20px;
		overflow-y: auto;
		padding: 24px 16px;
	}

	.ds-loading-head {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 10px;
		text-align: center;
	}

	.ds-loading-title {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ds-skeleton-grid {
		display: grid;
		width: min(1040px, 100%);
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 14px;
	}

	.ds-skel-card {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.ds-skel-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ds-skel-slot {
		font-size: var(--nv-text-control);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ds-skel-preview {
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		overflow: hidden;
	}

	.ds-empty-stage {
		display: flex;
		flex: 1;
		min-height: 0;
		align-items: center;
		justify-content: center;
		padding: 24px 16px;
	}

	.ds-empty-card {
		container-type: inline-size;
		display: flex;
		width: min(420px, 100%);
		flex-direction: column;
		align-items: center;
		gap: 10px;
		padding: 28px 22px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow);
		text-align: center;
	}

	.ds-empty-title {
		margin: 4px 0 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		color: var(--nv-text);
		text-wrap: balance;
	}

	.ds-empty-body {
		margin: 0;
		max-width: 36ch;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.ds-empty-foot {
		margin-top: 8px;
		display: flex;
		justify-content: center;
		width: 100%;
	}

	@container (max-width: 360px) {
		.ds-empty-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
		}
	}

	.ds-stage {
		position: relative;
		z-index: 1;
		display: flex;
		min-height: 0;
		flex: 1;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.ds-frames-viewport {
		position: relative;
		flex: 1;
		overflow: hidden;
		padding: 40px;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;
	}

	.ds-frames-viewport[data-panning='true'] {
		cursor: grab;
	}

	.ds-frames-viewport[data-panning='true']:active {
		cursor: grabbing;
	}

	.ds-frames-plane {
		display: inline-flex;
		align-items: flex-start;
		gap: 44px;
		transform-origin: top left;
	}

	.ds-artboard {
		display: flex;
		flex-shrink: 0;
		flex-direction: column;
		gap: 8px;
	}

	.ds-artboard-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ds-artboard-frame {
		height: 680px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
		box-shadow: var(--nv-shadow-float);
	}

	.ds-artboard-frame[data-inert='true'] {
		pointer-events: none;
	}

	.ds-pin-popover {
		position: absolute;
		top: 16px;
		right: 16px;
		z-index: 30;
		display: flex;
		width: min(312px, calc(100% - 32px));
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.ds-pin-head {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.ds-pin-title {
		font-size: var(--nv-text-control);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ds-pin-kind {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ds-pin-form {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.ds-pin-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.ds-revise-bar {
		position: absolute;
		bottom: calc(74px + env(safe-area-inset-bottom, 0px));
		left: 50%;
		z-index: 24;
		display: inline-flex;
		max-width: calc(100% - 24px);
		transform: translateX(-50%);
		align-items: center;
		gap: 10px;
		padding: 6px 8px 6px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.ds-revise-count,
	.ds-revise-sent {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
	}

	.ds-revise-err {
		font-size: var(--nv-text-meta);
		color: var(--nv-danger);
	}

	.ds-toolbar-wrap {
		position: absolute;
		bottom: max(14px, env(safe-area-inset-bottom, 0px));
		left: 0;
		right: 0;
		z-index: 25;
		display: flex;
		justify-content: center;
		padding-inline: 8px;
		pointer-events: none;
	}

	.ds-toolbar {
		display: inline-flex;
		max-width: 100%;
		align-items: center;
		gap: 2px;
		overflow-x: auto;
		padding: 4px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
		scrollbar-width: none;
		touch-action: pan-x;
	}

	.ds-tool-btn {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-tool-btn:active {
		transform: scale(0.96);
	}

	.ds-tool-btn[data-active='true'] {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.ds-tool-btn[data-selected='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-tool-btn:hover:not([data-active='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ds-tool-sep {
		width: 1px;
		height: 22px;
		flex-shrink: 0;
		margin-inline: 4px;
		background: var(--nv-border);
	}

	.ds-zoom-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 42px;
		height: 36px;
		flex-shrink: 0;
		padding-inline: 4px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		text-align: center;
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-zoom-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ds-dialog-copy {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.ds-dialog-foot {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	@media (max-width: 768px) {
		.ds-skeleton-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 640px) {
		.ds-shell :global(.tb-bar) {
			padding-inline: 12px;
			gap: 8px;
		}

		.ds-shell :global(.ds-back-btn) {
			width: 44px;
			height: 44px;
			margin-inline-start: -8px;
		}

		.ds-top-trigger {
			min-height: 44px;
			padding-inline: 10px;
			border-radius: var(--nv-r-md);
		}

		.ds-menu-item,
		.ds-palette-item {
			min-height: 44px;
		}

		.ds-picker {
			padding: 10px 12px;
		}

		.ds-toolbar {
			gap: 1px;
			padding: 3px;
		}

		.ds-tool-btn {
			width: 39px;
			height: 44px;
			border-radius: var(--nv-r-md);
		}

		.ds-zoom-btn {
			min-width: 38px;
			height: 44px;
			border-radius: var(--nv-r-md);
		}

		.ds-tool-sep {
			margin-inline: 2px;
		}

		.ds-pin-actions,
		.ds-dialog-foot {
			display: grid;
			width: 100%;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
		}

		.ds-pin-actions :global(.nv-btn),
		.ds-dialog-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.ds-revise-bar {
			bottom: calc(82px + env(safe-area-inset-bottom, 0px));
		}
	}

	@media (max-width: 400px) {
		.ds-export-label {
			display: none;
		}
	}

	@media (max-width: 360px) {
		.ds-fit-btn {
			display: none;
		}

		.ds-tool-btn {
			width: 36px;
		}

		.ds-zoom-btn {
			min-width: 36px;
		}
	}
</style>
