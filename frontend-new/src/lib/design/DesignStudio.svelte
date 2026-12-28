<script lang="ts">
	import {
		ArrowUp,
		BadgeCheck,
		Check,
		CheckCircle2,
		CircleDashed,
		ChevronDown,
		ChevronLeft,
		Download,
		FileText,
		Image,
		Link2,
		Maximize2,
		MessageSquarePlus,
		Monitor,
		Moon,
		Palette,
		PanelRight,
		Pencil,
		RefreshCw,
		Smartphone,
		Sun,
		Tablet,
		ZoomIn,
		ZoomOut,
	} from '@lucide/svelte';
	import { untrack } from 'svelte';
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
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import OpenPencilViewer, { type CanvasDirectionSlot, type CanvasPin } from '$lib/design/OpenPencilViewer.svelte';
	import { buildStudioSceneModel, type StudioHitResult } from '$lib/design/openPencilCanvas';
	import { exportVersion, fileSize, saveFile, type ExportFormat } from '$lib/design/studioExport';
	import { connectChat } from '$lib/chat/events';
	import { stillBeingDrawn, withLiveArtboards } from '$lib/design/liveDrawing';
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
		openingDirection,
		modeMessage,
		newerApproval,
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
	import CanvasSaveBar from '$lib/ui/blocks/CanvasSaveBar.svelte';
	import CanvasStage from '$lib/canvas/CanvasStage.svelte';
	import { boardEditing } from '$lib/design/boardEditing.svelte';
	import BoardPanel from '$lib/design/BoardPanel.svelte';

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
		appExists?: boolean;
		wanted?: string | null;
		embedded?: boolean;
		initialCompact?: boolean;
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
		appExists = false,
		wanted = null,
		embedded = false,
		initialCompact = false,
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
	const FIT_TOP = 44;
	const POPOVER_MARGIN = 16;
	const POPOVER_WIDTH = 312;
	const POPOVER_HEIGHT = 264;

	const DEVICES: { device: Device; icon: typeof Monitor; label: string; size: 15 | 13; rotated?: boolean }[] = [
		{ device: 'desktop', icon: Monitor, label: m.device_desktop(), size: 15 },
		{ device: 'tablet', icon: Tablet, label: m.studio_device_tablet(), size: 15, rotated: true },
		{ device: 'phone', icon: Smartphone, label: m.device_phone(), size: 13 },
	];

	const KIND_LABELS: Record<StudioElementKind, string> = {
		section: m.studio_kind_section(),
		component: m.studio_kind_component(),
		element: m.studio_kind_element(),
	};

	const EXPORT_KINDS = {
		pdf: m.studio_export_kind_pdf,
		pptx: m.studio_export_kind_pptx,
		mp4: m.studio_export_kind_mp4,
		png: m.studio_export_kind_png,
	};

	const apiBase = $derived(`/chat/${sessionId}/api/design`);
	const resolvedBackHref = $derived(backHref ?? `/chat/${sessionId}`);

	const initialIsCompact = () => initialCompact;
	let isCompact = $state(initialIsCompact() || (typeof window !== 'undefined' && window.innerWidth <= 640));
	let isTablet = $state(typeof window !== 'undefined' && window.innerWidth >= 641 && window.innerWidth <= 1023);
	$effect(() => {
		if (typeof window === 'undefined') return;
		const mqCompact = window.matchMedia('(max-width: 640px)');
		const mqTablet = window.matchMedia('(min-width: 641px) and (max-width: 1023px)');
		const sync = () => {
			isCompact = mqCompact.matches;
			isTablet = mqTablet.matches;
		};
		sync();
		mqCompact.addEventListener('change', sync);
		mqTablet.addEventListener('change', sync);
		return () => {
			mqCompact.removeEventListener('change', sync);
			mqTablet.removeEventListener('change', sync);
		};
	});

	let mobilePane = $state<'canvas' | 'sora'>('canvas');
	let guidedStep = $state<1 | 2 | 3>(1);
	let composerText = $state('');
	let composerSending = $state(false);
	let composerError = $state('');
	let sentNotes = $state<string[]>([]);
	let railScrollEl = $state<HTMLElement | null>(null);
	let stripRadioButtons = $state<Record<string, HTMLButtonElement | null>>({});

	$effect(() => {
		const step = guidedStep;
		const notesLen = sentNotes.length;
		const applied = paletteAppliedName;
		if (!railScrollEl) return;
		if (step > 1 || notesLen > 0 || applied) {
			const el = railScrollEl;
			queueMicrotask(() => {
				el.scrollTop = el.scrollHeight;
			});
		}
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

	function openNotesLabel(count: number): string {
		const base = m.studio_revise_bar_count({ count });
		return count === 1 ? base.replace(/\bnotes\b/i, 'note') : base;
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

	let pickedVersion = $state<number | null>(null);
	const versions = $derived(versionsNewestFirst(previews));
	const changedVersion = $derived(versions.find(({ version }) => boardEditing(sessionId, version).count > 0)?.version ?? null);
	const openVersionNow = $derived(pickedVersion ?? changedVersion);
	const current = $derived(pickVersion(previews, openVersionNow !== null ? String(openVersionNow) : wanted));
	const newest = $derived(versions[0]?.version ?? null);
	const directionList = $derived(directions?.directions ?? []);
	const activeDirection = $derived(activeDirectionForPreview(directions, current));
	const splitPages = $derived(current ? splitCanvasPages(current.pages) : { systemPages: [], flowPages: [] });
	const allFramePages = $derived([...splitPages.systemPages, ...splitPages.flowPages]);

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
	let stageWidth = $state(0);
	let activeArtboardIndex = $state(0);
	const isSingleArtboard = $derived(stageWidth > 0 ? stageWidth < 520 : isCompact);
	let applyingFollow = false;

	$effect(() => {
		const el = stageEl;
		if (!el || typeof ResizeObserver === 'undefined') return;
		const observer = new ResizeObserver(([entry]) => {
			stageWidth = entry.contentRect.width;
		});
		observer.observe(el);
		return () => observer.disconnect();
	});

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

	const canvasKey = $derived(current ? `${sessionId}:${current.version}` : null);
	const undrawn = $derived(current?.drawing ?? []);
	const designsReady = $derived(m.studio_designs_ready({ ready: String(directionList.length - undrawn.length), total: String(directionList.length) }));
	const canvasActivity = $derived(
		soraActivity && { ...soraActivity, drawing: soraActivity.drawing && undrawn.length > 0 ? stillBeingDrawn(soraActivity.drawing, undrawn) : null },
	);
	const soraDrawing = $derived(undrawn.length > 0 && Boolean(soraActivity?.active));

	const QUIET_AFTER_DRAWING_MS = 3_000;
	const QUIET_ON_ARRIVAL_MS = 45_000;
	let sawSoraDraw = false;
	let soraStopped = $state(false);
	let stopping = $state(false);

	$effect(() => {
		soraStopped = false;
		if (undrawn.length === 0) return;
		if (soraDrawing) {
			sawSoraDraw = true;
			directionSent = false;
			return;
		}
		stopping = false;
		if (isCurrentApproved) return;
		const timer = setTimeout(() => (soraStopped = true), sawSoraDraw ? QUIET_AFTER_DRAWING_MS : QUIET_ON_ARRIVAL_MS);
		return () => clearTimeout(timer);
	});

	async function stopSora() {
		stopping = true;
		const sent = await fetch(`${apiBase}/stop`, { method: 'POST' }).then((response) => response.ok, () => false);
		if (sent) return;
		stopping = false;
		pushToast(m.studio_refine_failed(), 'danger');
	}

	function askToFinish() {
		const designs = directionList
			.flatMap((dir, idx) => (undrawn.includes(dir.id) ? [m.studio_direction_slot({ number: String(idx + 1) })] : []))
			.join(', ');
		void sendDirectionMessage(m.studio_stopped_request({ designs }));
	}
	let themeOverride = $state<string | null>(null);
	let pen = $state<{ token: string; canvas: string | null; load: PenLoad } | null>(null);
	let justSaved: { version: number; json: string } | null = null;

	$effect(() => {
		const preview = current;
		if (!preview || canvasEngine !== 'openpencil' || pen?.token === preview.preview_token) return;
		const token = preview.preview_token;
		const canvas = canvasKey;
		const drawnSoFar: PenLoad | null =
			justSaved?.version === preview.version ? { state: 'ready', json: justSaved.json } : pen?.canvas === canvas && pen.load.state === 'ready' ? pen.load : null;
		if (!drawnSoFar) themeOverride = null;
		pen = { token, canvas, load: drawnSoFar ?? { state: 'loading' } };
		void loadPenDocument(preview).then((load) => {
			if (current?.preview_token !== token) return;
			if (load.state === 'failed' && drawnSoFar && preview.drawing?.length) return;
			pen = { token, canvas, load };
		});
	});

	const penLoad = $derived<PenLoad | null>(
		current && canvasEngine === 'openpencil'
			? pen?.token === current.preview_token
				? pen.load
				: { state: 'loading' }
			: null,
	);
	const savedPen = $derived(penLoad?.state === 'ready' ? penLoad.json : null);
	const penJson = $derived(withLiveArtboards(savedPen, soraActivity?.drawing ?? null, current?.version ?? null, undrawn));
	const board = $derived(current && isPenPreview(current) ? boardEditing(sessionId, current.version) : null);
	$effect(() => {
		const [now, json, isNewest] = [board, savedPen, current?.version === newest];
		if (now && json) untrack(() => now.show(json, isNewest));
	});
	let fontsLoaded = $state(0);
	const openPencilModel = $derived.by(() => {
		void fontsLoaded;
		return buildStudioSceneModel({
			directions: directionList,
			preview: current,
			activeDirection,
			device,
			rawPenJson: board && board.count > 0 ? board.json : penJson,
			themeOverride,
		});
	});

	const hasMultiTheme = $derived(
		canvasEngine === 'openpencil' &&
			openPencilModel.themes.some((t) => t.toLowerCase() === 'light') &&
			openPencilModel.themes.some((t) => t.toLowerCase() === 'dark'),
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

	const hasCanvasError = $derived(penNotice?.kind === 'failed');

	$effect(() => {
		if (hasCanvasError) {
			paletteMenuOpen = false;
			confirming = false;
		}
	});

	function retryPen() {
		pen = null;
	}

	function cycleCanvasTheme() {
		themeOverride = themeOverride === 'light' ? 'dark' : themeOverride === 'dark' ? null : 'light';
	}

	let fittedFor = $state<string | null>(null);
	let framesFittedFor = $state<string | null>(null);
	$effect(() => {
		const observedW = stageWidth;
		if (canvasEngine !== 'openpencil' || !stageEl || openPencilModel.frames.length === 0) return;
		const roomW = stageEl.clientWidth || observedW;
		if (roomW <= 0) return;
		const isNarrowMobile = roomW <= 380;
		const modeTag = isNarrowMobile ? `n${Math.round(roomW)}` : isSingleArtboard ? 's' : isTablet ? 't' : 'w';
		const shape = `:${penJson ? 'pen' : 'scene'}:${openPencilModel.frames.length}:${modeTag}`;
		const key = `${canvasKey ?? 'directions'}${shape}`;
		if (fittedFor === key) return;
		const isSameBoard = justSaved !== null && justSaved.version === current?.version && Boolean(fittedFor?.endsWith(shape));
		fittedFor = key;
		if (isSameBoard) return;
		if (isSingleArtboard && openPencilModel.frames.length > 1) {
			focusDirectionFrame(activeOpenPencilIndex);
			return;
		}
		fitPen();
	});

	const COMPARISON_BOARD_GAP = 20;

	const compareCardW = $derived.by(() => {
		const count = Math.max(1, directionList.length);
		const vw = stageWidth || viewportEl?.clientWidth || stageEl?.clientWidth || 860;
		const innerW = Math.max(240, vw - 48);
		return Math.floor(Math.max(180, Math.min(360, (innerW - (count - 1) * COMPARISON_BOARD_GAP) / count)));
	});
	const compareFrameLogicalW = $derived(device === 'phone' ? 390 : device === 'tablet' ? 640 : 480);
	const compareFrameScale = $derived(compareCardW / compareFrameLogicalW);
	const compareCardH = $derived.by(() => {
		const compactDock = embedded && directionList.length >= 2 && !isCompact && !hasCanvasError;
		const availH = stageEl?.clientHeight ? Math.max(360, stageEl.clientHeight - (compactDock ? 84 : 136)) : 520;
		return Math.round(Math.min(720, availH));
	});

	function framesContentWidth(vwOverride?: number): number {
		if (showFramesDirectionComparison) {
			const count = directionList.length;
			const vw = vwOverride || stageWidth || viewportEl?.clientWidth || stageEl?.clientWidth || 860;
			const innerW = Math.max(240, vw - 48);
			const cardW = Math.floor(Math.max(180, Math.min(360, (innerW - (count - 1) * COMPARISON_BOARD_GAP) / count)));
			return count * cardW + Math.max(0, count - 1) * COMPARISON_BOARD_GAP;
		}
		if (isSingleArtboard) {
			return Math.max(260, stageWidth > 0 ? stageWidth - 24 : canvasBoardWidth);
		}
		return canvasBoardWidth;
	}

	function computeFramesFit() {
		if (!viewportEl) return;
		const vw = viewportEl.clientWidth || stageWidth;
		if (vw <= 0) return;
		const cs = typeof getComputedStyle === 'function' ? getComputedStyle(viewportEl) : null;
		const padX = cs ? (parseFloat(cs.paddingLeft) || 0) + (parseFloat(cs.paddingRight) || 0) : 48;
		const innerW = Math.max(0, vw - padX);
		const isNarrowMobile = vw <= 380;
		const targetW = framesContentWidth(vw);
		if (showFramesDirectionComparison && targetW <= innerW) {
			zoom = 1;
			panX = Math.max(0, (innerW - targetW) / 2);
			panY = 0;
			return;
		}
		if (isNarrowMobile && targetW <= innerW) {
			zoom = 1;
			panX = 0;
			panY = 0;
			return;
		}
		const usable = Math.max(240, innerW - 16);
		if (targetW <= usable && !showFramesDirectionComparison) {
			zoom = 1;
			panX = Math.max(0, (innerW - targetW) / 2);
			panY = 0;
			return;
		}
		const nextZoom = clampZoom(Math.min(1, usable / targetW));
		zoom = nextZoom;
		panX = Math.max(0, (innerW - targetW * nextZoom) / 2);
		panY = 0;
	}

	$effect(() => {
		const observedW = stageWidth;
		const compare = showFramesDirectionComparison;
		const dirCount = directionList.length;
		if (canvasEngine !== 'frames' || !current) return;
		const vw = viewportEl?.clientWidth || observedW || (typeof window !== 'undefined' ? window.innerWidth : 0);
		if (!viewportEl || vw <= 0) return;
		const modeTag = vw <= 380 ? `n${Math.round(vw)}` : compare ? `c${dirCount}:${Math.round(vw)}` : isTablet ? 't' : `d${Math.round(vw)}`;
		const key = `frames:${current.preview_token}:${device}:${modeTag}`;
		if (framesFittedFor === key) return;
		framesFittedFor = key;
		computeFramesFit();
	});

	function fitFrameBounds(left: number, top: number, right: number, bottom: number, room: { w: number; h: number }) {
		const nextZoom = Math.min(fitZoom(room.w, right - left), fitZoom(room.h - FIT_TOP - 40, bottom - top));
		zoom = nextZoom;
		panX = (room.w - (right - left) * nextZoom) / 2 - left * nextZoom;
		panY = Math.max(FIT_TOP, (room.h - (bottom - top) * nextZoom) / 2) - top * nextZoom;
	}

	function focusDirectionFrame(index: number) {
		const frames = openPencilModel.frames;
		if (!stageEl || frames.length === 0) return;
		const roomW = stageEl.clientWidth || stageWidth;
		if (roomW <= 0) return;
		const frame = frames[index] ?? frames[0];
		const room = { w: roomW, h: stageEl.clientHeight || 720 };
		fitFrameBounds(frame.x, frame.y, frame.x + frame.width, frame.y + frame.height, room);
	}

	function fitPen() {
		const frames = openPencilModel.frames;
		if (!stageEl || frames.length === 0) return;
		const roomW = stageEl.clientWidth || stageWidth;
		if (roomW <= 0) return;
		const left = Math.min(...frames.map((f) => f.x));
		const top = Math.min(...frames.map((f) => f.y));
		const right = Math.max(...frames.map((f) => f.x + f.width));
		const bottom = Math.max(...frames.map((f) => f.y + f.height));
		const room = { w: roomW, h: stageEl.clientHeight || 720 };
		const allZoom = Math.min(fitZoom(room.w, right - left), fitZoom(room.h - FIT_TOP - 40, bottom - top));
		if (frames.length > 1 && (isSingleArtboard || (right - left) * allZoom > room.w - 32 || (isCompact && allZoom < 0.45))) {
			focusDirectionFrame(activeOpenPencilIndex);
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
		if (tool === 'edit') {
			board?.choose(hit.target.nodeId);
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

	const canEdit = $derived(Boolean(board && savedPen && undrawn.length === 0 && !hasCanvasError));
	const isEditing = $derived(tool === 'edit' && canEdit);
	const hasChanges = $derived((board?.count ?? 0) > 0);

	function pickTool(next: CanvasTool) {
		if (next === 'edit' && !canEdit) return;
		tool = next;
		board?.choose(null);
		if (next !== 'comment') pinPopoverOpen = false;
		if (next === 'edit') selection = null;
	}

	function askAboutPart() {
		const part = board?.part;
		const target = part && openPencilModel.nodeTargets.get(part.id);
		pickTool('comment');
		if (!target?.elementId) return;
		selection = { id: target.elementId, kind: 'element', label: target.label, page: target.pagePath ?? shownPage, tag: 'section', text: target.label, point: { x: 0.5, y: 0.5 } };
		openComment(null);
	}

	async function saveBoard(): Promise<number | null> {
		if (!current) return null;
		if (!board || board.count === 0) return current.version;
		const isSameBoard = board.targetFor(newest ?? 0) === current.version;
		const chosen = board.part?.id ?? null;
		const version = await board.save(newest ?? 0);
		if (version === null) {
			confirming = false;
			return null;
		}
		if (pen) pen = { ...pen, load: { state: 'ready', json: board.json } };
		justSaved = isSameBoard ? { version, json: board.json } : null;
		boardEditing(sessionId, version).choose(chosen);
		pushToast(m.studio_edit_saved({ version: String(version) }), 'ok');
		await refresh();
		if (wanted !== null) pickedVersion = version;
		return version;
	}

	function pressWhileEditing(event: KeyboardEvent): boolean {
		if (!isEditing || !board) return false;
		const command = event.metaKey || event.ctrlKey;
		const key = event.key.toLowerCase();
		if (command && key === 'z' && !event.shiftKey) return board.undo(), true;
		if (command && key === 's') return void saveBoard(), true;
		if (key !== 'escape') return false;
		if (board.part) board.choose(null);
		else pickTool('select');
		return true;
	}

	function canvasFocusable(node: HTMLElement) {
		node.setAttribute('tabindex', '0');
		return {};
	}

	function keydown(event: KeyboardEvent) {
		if (pressWhileEditing(event)) {
			event.preventDefault();
			return;
		}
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
		if (viewportEl && document.activeElement === viewportEl) {
			const step = event.shiftKey ? 96 : 32;
			if (event.key === 'ArrowLeft') {
				event.preventDefault();
				panX += step;
				return;
			}
			if (event.key === 'ArrowRight') {
				event.preventDefault();
				panX -= step;
				return;
			}
			if (event.key === 'ArrowUp') {
				event.preventDefault();
				panY += step;
				return;
			}
			if (event.key === 'ArrowDown') {
				event.preventDefault();
				panY -= step;
				return;
			}
		}
		const next = toolForKey(event);
		if (next) pickTool(next);
	}

	function handleMenuKeydown(event: KeyboardEvent, onClose: () => void) {
		if (event.key === 'Escape') {
			event.preventDefault();
			onClose();
			return;
		}
		const menu = event.currentTarget as HTMLElement | null;
		const items = menu ? Array.from(menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)')) : [];
		if (items.length === 0) return;
		const idx = items.indexOf(document.activeElement as HTMLButtonElement);
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			items[(idx + 1) % items.length]?.focus();
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			items[(idx - 1 + items.length) % items.length]?.focus();
		} else if (event.key === 'Home') {
			event.preventDefault();
			items[0]?.focus();
		} else if (event.key === 'End') {
			event.preventDefault();
			items[items.length - 1]?.focus();
		}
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
		if (viewportEl) {
			computeFramesFit();
			return;
		}
		const boardCount = isSingleArtboard
			? 1
			: Math.max(1, (current ? splitPages.flowPages.length + 1 : 0) + directionList.length);
		const totalWidth = boardCount * (canvasBoardWidth + 32);
		const vw = stageEl?.clientWidth ?? 1200;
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

	async function sendDirectionMessage(text: string): Promise<boolean> {
		if (!text || sendingDirection) return false;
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
				return false;
			}
			directionSent = true;
			pushToast(m.studio_refine_sent(), 'info');
			return true;
		} catch {
			directionError = m.studio_refine_failed();
			return false;
		} finally {
			sendingDirection = false;
		}
	}

	async function submitSoraNote(text: string) {
		const trimmed = text.trim();
		if (!trimmed || composerSending) return;
		composerSending = true;
		composerError = '';
		const formatted = refineMessage(trimmed, feedback, (numbers) => m.studio_refine_default({ numbers }));
		try {
			const response = await fetch(`${apiBase}/refine`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ text: formatted ?? trimmed }),
			});
			if (!response.ok) {
				composerError = m.studio_refine_failed();
				return;
			}
			sentNotes = [...sentNotes, trimmed];
			composerText = '';
			directionSent = true;
			pushToast(m.studio_refine_sent(), 'info');
		} catch {
			composerError = m.studio_refine_failed();
		} finally {
			composerSending = false;
		}
	}

	function useDirection(direction: StudioDirection) {
		void sendDirectionMessage(pickDirectionMessage(direction));
	}

	let approvedHere = $state<StudioApproval | null>(null);
	const approval = $derived(newerApproval(approvedHere, approvedBefore));
	const isCurrentApproved = $derived(Boolean(current && approval?.version === current.version));
	const waiting = $derived(feedback.filter((f) => f.status === 'open').length);
	let confirming = $state(false);
	let approving = $state(false);
	let approveError = $state('');

	async function approve() {
		if (!current || approving || hasCanvasError) return;
		approving = true;
		approveError = '';
		try {
			const version = await saveBoard();
			if (version === null) return;
			const response = await fetch(`${apiBase}/approval`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ version }),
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
	const selectedDirection = $derived<StudioDirection | null>(directionList[selectedDirectionIndex] ?? null);
	const selectedUndrawn = $derived(Boolean(selectedDirection && undrawn.includes(selectedDirection.id)));
	const showDirectionPicker = $derived(
		Boolean(current && directionList.length >= 2 && approval?.version !== current.version),
	);
	const unifiedEmbeddedDock = $derived(
		embedded && showDirectionPicker && Boolean(selectedDirection) && !isCompact && !hasCanvasError,
	);
	const hasDock = $derived(embedded && showDirectionPicker && Boolean(selectedDirection) && !(isCompact && isEditing));
	let dockHeight = $state(0);
	const isToolbarOnStage = $derived(!hasCanvasError && !unifiedEmbeddedDock && !(isCompact && isEditing));
	const showDirectionSkeleton = $derived(Boolean(!current && directionList.length === 0 && soraActivity?.active));

	const directionSlots = $derived<CanvasDirectionSlot[]>(
		showDirectionPicker
			? directionList.map((dir, idx) => ({ id: dir.id, slot: idx + 1, name: dir.name }))
			: [],
	);

	const showCanvasInlineRadios = $derived(
		showDirectionPicker &&
			canvasEngine === 'openpencil' &&
			!isCompact &&
			!isTablet &&
			!isSingleArtboard &&
			openPencilModel.frames.length >= directionList.length &&
			!penNotice,
	);

	const showFramesDirectionComparison = $derived(
		showDirectionPicker &&
			canvasEngine === 'frames' &&
			!isCompact &&
			!isTablet &&
			!isSingleArtboard &&
			directionList.length >= 2,
	);

	const showTopRadioStrip = $derived(
		showDirectionPicker && !showCanvasInlineRadios && !showFramesDirectionComparison && penNotice?.kind !== 'failed',
	);

	function directionFrameSource(
		dir: StudioDirection,
		idx: number,
	): { preview: StudioPreview; pagePath: string; title: string; pageTitle: string } | null {
		if (!current) return null;
		const matchedPreview = previews.find((item) => item.direction_id === dir.id);
		if (matchedPreview) {
			const page = matchedPreview.pages[0];
			const pagePath = page?.path ?? ENTRY_PAGE;
			return { preview: matchedPreview, pagePath, title: dir.name, pageTitle: page?.title ?? dir.name };
		}
		const slotPath = idx === 0 ? ENTRY_PAGE : `design-${idx + 1}.html`;
		const matchedPage =
			current.pages.find((p) => p.path === slotPath || p.path === `${dir.id}.html`) ??
			allFramePages[idx] ??
			allFramePages[0];
		return {
			preview: current,
			pagePath: matchedPage?.path ?? ENTRY_PAGE,
			title: dir.name,
			pageTitle: matchedPage?.title ?? dir.name,
		};
	}

	const activeOpenPencilIndex = $derived(
		showDirectionPicker
			? selectedDirectionIndex
			: Math.max(0, Math.min(activeArtboardIndex, Math.max(0, openPencilModel.frames.length - 1))),
	);

	const activeFramePage = $derived(
		allFramePages.find((p) => p.path === shownPage) ?? allFramePages[0] ?? null,
	);

	const renderedFramePages = $derived(
		isSingleArtboard && allFramePages.length > 1 && activeFramePage ? [activeFramePage] : allFramePages,
	);

	const showArtboardSwitcher = $derived(
		!hasCanvasError &&
			isSingleArtboard &&
			((canvasEngine === 'openpencil' && openPencilModel.frames.length > 1 && !showTopRadioStrip) ||
				(canvasEngine === 'frames' && allFramePages.length > 1)),
	);

	function selectArtboard(index: number) {
		activeArtboardIndex = index;
		if (canvasEngine === 'openpencil') {
			focusDirectionFrame(index);
		} else {
			const pageItem = allFramePages[index];
			if (pageItem) {
				shownPage = pageItem.path;
				selection = null;
				pinPopoverOpen = false;
			}
		}
	}

	const stepTitle = $derived(
		guidedStep === 1 ? 'Pick a direction' : guidedStep === 2 ? 'Choose your colors' : 'Ready to build',
	);

	function handleComposerKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			void submitSoraNote(composerText);
		}
	}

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
			const roomW = stageEl.clientWidth || 900;
			const allZoom = fitZoom(roomW, right - left);
			if ((right - left) * allZoom > roomW - 32 || (isCompact && allZoom < 0.45)) {
				focusDirectionFrame(idx);
			}
		}
	}

	function handleStripRadioKeydown(event: KeyboardEvent, idx: number) {
		if (directionList.length < 2) return;
		let nextIdx: number | null = null;
		if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
			nextIdx = (idx + 1) % directionList.length;
		} else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
			nextIdx = (idx - 1 + directionList.length) % directionList.length;
		}
		if (nextIdx === null) return;
		event.preventDefault();
		const nextDir = directionList[nextIdx];
		if (!nextDir) return;
		pickDirectionSlot(nextDir.id);
		stripRadioButtons[nextDir.id]?.focus();
	}

	const KODA_BUSY = 423;
	const sentToKoda = (slot: number) => (appExists ? m.studio_look_sent() : m.studio_sent_to_koda({ number: String(slot) }));

	function askToUse() {
		buildDirectionError = '';
		approveError = '';
		if (appExists || !showDirectionPicker) confirming = true;
		else void buildSelectedDirection();
	}

	async function buildSelectedDirection() {
		const slotNumber = showDirectionPicker ? selectedDirectionIndex + 1 : null;
		const directionId = slotNumber === null ? current?.direction_id : selectedDirection?.id;
		if (!current || !directionId || (slotNumber !== null && selectedUndrawn) || buildingDirection || hasCanvasError) return;
		buildingDirection = true;
		buildDirectionError = '';
		try {
			const version = await saveBoard();
			if (version === null) return;
			const response = await fetch(`${apiBase}/select-and-build`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					version,
					direction_id: directionId,
					...(slotNumber !== null && { screen_id: `design-${slotNumber}` }),
				}),
			});
			if (!response.ok) {
				const refused = (await response.json().catch(() => null)) as { message?: string } | null;
				buildDirectionError = response.status === KODA_BUSY ? m.studio_koda_busy() : plainError(refused?.message, m.studio_approve_failed());
				return;
			}
			const outcome = (await response.json()) as StudioSelectAndBuildOutcome;
			approvedHere = outcome.approval;
			sentToKodaSlot = slotNumber ?? 1;
			guidedStep = 3;
			confirming = false;
			pushToast(sentToKoda(sentToKodaSlot), 'ok');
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
	let appliedPaletteId = $state<string | null>(null);

	async function applyPalettePreset(paletteId: string) {
		if (!current || swappingPalette || undrawn.length > 0 || hasCanvasError) return;
		swappingPalette = true;
		swapPaletteError = '';
		paletteAppliedName = '';
		const screenId = showDirectionPicker ? `design-${selectedDirectionIndex + 1}` : null;
		try {
			const version = await saveBoard();
			if (version === null) return;
			const response = await fetch(`${apiBase}/swap-palette`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					version,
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
			appliedPaletteId = paletteId;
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
		if (!request || asking || hasCanvasError) return;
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

<svelte:window onmessage={heard} onkeydown={keydown} onbeforeunload={(event) => changedVersion !== null && event.preventDefault()} />

{#snippet versionAndExportControls()}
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
						<Icon icon={ChevronDown} size={13} />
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
						<span class="ds-device-icon" data-rotated={option.rotated ? 'true' : undefined}>
							<Icon icon={option.icon} size={option.size} />
						</span>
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
					<span class="ds-export-caret" aria-hidden="true"><Icon icon={ChevronDown} size={13} /></span>
				</button>
			{/snippet}
			{#snippet content()}
				<div
					class="ds-menu-list"
					role="menu"
					aria-label={m.studio_export_title({ version: String(current.version) })}
					tabindex="-1"
					onkeydown={(event) => handleMenuKeydown(event, () => (exportMenuOpen = false))}
				>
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
	{/if}
{/snippet}

{#snippet pinForm()}
	{#if selection}
		<div class="ds-pin-head">
			<strong class="ds-pin-title">{selection.label}</strong>
			<span class="ds-pin-kind">{KIND_LABELS[selection.kind]}</span>
		</div>
		<form class="ds-pin-form" onsubmit={savePinFeedback}>
			<Textarea
				label={m.studio_feedback_label()}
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

{#snippet topBarHeader()}
	{#if embedded}
		<header class="ds-embedded-top">
			<div class="ds-embedded-top-left">
				<span class="ds-mascot-wrap" aria-hidden="true">
					<Mascot
						agent="sora"
						size={16}
						live
						mood={soraActivity?.active ? 'thinking' : isCurrentApproved ? 'happy' : 'idle'}
					/>
				</span>
				{#if current}
					<span class="ds-sub ds-embedded-sub">
						{#if isCurrentApproved}
							<span class="ds-sub-approved">
								<Icon icon={BadgeCheck} size={12} />
								<span>{m.studio_approved()}</span>
							</span>
							<span class="ds-sub-dir ds-sub-dir-desktop">{activeDirection?.name ?? current.direction_id}</span>
							<span class="ds-sub-ver">{isCompact ? `v${current.version}` : m.studio_version({ version: current.version })}</span>
						{:else}
							<span class="ds-sub-dir">{activeDirection?.name ?? current.direction_id}</span>
							<span class="ds-sub-ver">{isCompact ? `v${current.version}` : m.studio_version({ version: current.version })}</span>
						{/if}
					</span>
				{:else}
					<span class="ds-embedded-label">{m.studio_title()}</span>
				{/if}
			</div>
			<div class="ds-embedded-top-right">
				{#if current}
					{@render versionAndExportControls()}
					{#if isCurrentApproved}
						<span class="ds-top-approved-badge">
							<Badge tone="accent">
								<Icon icon={BadgeCheck} size={13} />
								<span>{m.studio_approved()}</span>
							</Badge>
						</span>
					{:else if !showDirectionPicker}
						<Button
							variant="primary"
							size="sm"
							disabled={hasCanvasError}
							onclick={askToUse}
						>
							<span>{appExists ? m.studio_use_look() : isCompact ? m.studio_phone_approve() : m.studio_approve()}</span>
						</Button>
					{/if}
				{/if}
			</div>
		</header>
	{:else}
		<TopBar surface="frosted">
			{#snippet leading()}
				<Button
					variant="ghost"
					size="sm"
					iconOnly
					href={onBack ? undefined : resolvedBackHref}
					ariaLabel={m.studio_back()}
					class="ds-back-btn"
					onclick={onBack}
				>
					<Icon icon={ChevronLeft} size={18} />
				</Button>
				<span class="ds-mascot-wrap" aria-hidden="true">
					<Mascot
						agent="sora"
						size={20}
						live
						mood={soraActivity?.active ? 'thinking' : isCurrentApproved ? 'happy' : 'idle'}
					/>
				</span>
				<div class="ds-brand">
					<h1 class="ds-heading">{current ? current.title : m.studio_title()}</h1>
					{#if current}
						<span class="ds-sub">
							{#if isCurrentApproved}
								<span class="ds-sub-approved">
									<Icon icon={BadgeCheck} size={12} />
									<span>{m.studio_approved()}</span>
								</span>
								<span class="ds-sub-dir ds-sub-dir-desktop">{activeDirection?.name ?? current.direction_id}</span>
								<span class="ds-sub-ver">{isCompact ? `v${current.version}` : m.studio_version({ version: current.version })}</span>
							{:else}
								<span class="ds-sub-dir">{activeDirection?.name ?? current.direction_id}</span>
								<span class="ds-sub-ver">{isCompact ? `v${current.version}` : m.studio_version({ version: current.version })}</span>
							{/if}
						</span>
					{/if}
				</div>
			{/snippet}

			{#snippet trailing()}
				{#if current}
					{@render versionAndExportControls()}
					{#if isCurrentApproved}
						<span class="ds-top-approved-badge">
							<Badge tone="accent">
								<Icon icon={BadgeCheck} size={13} />
								<span>{m.studio_approved()}</span>
							</Badge>
						</span>
					{:else if !showDirectionPicker}
						<Button
							variant="primary"
							size="sm"
							disabled={hasCanvasError}
							onclick={askToUse}
						>
							<span>{appExists ? m.studio_use_look() : isCompact ? m.studio_phone_approve() : m.studio_approve()}</span>
						</Button>
					{/if}
				{/if}
			{/snippet}
		</TopBar>
	{/if}
{/snippet}

{#snippet canvasToolbar(inline = false)}
	<div class="ds-toolbar" data-inline={inline ? 'true' : undefined} role="toolbar" aria-label={m.studio_tools()}>
		<button
			type="button"
			class="ds-tool-btn"
			aria-label={m.studio_zoom_out()}
			title={m.studio_zoom_out()}
			onclick={zoomOut}
		>
			<Icon icon={ZoomOut} size={15} />
		</button>
		<span class="ds-zoom-label" data-testid="canvas-zoom-label">{zoomLabel(zoom)}</span>
		<button
			type="button"
			class="ds-tool-btn"
			aria-label={m.studio_zoom_in()}
			title={m.studio_zoom_in()}
			onclick={zoomIn}
		>
			<Icon icon={ZoomIn} size={15} />
		</button>

		<span class="ds-tool-sep" aria-hidden="true"></span>

		<button
			type="button"
			class="ds-fit-pill"
			aria-label={m.studio_zoom_fit()}
			title={m.studio_zoom_fit()}
			onclick={fitCanvas}
		>
			<Icon icon={Maximize2} size={14} />
			<span class="ds-fit-text">{m.studio_zoom_fit()}</span>
		</button>

		<span class="ds-tool-sep" aria-hidden="true"></span>

		{#if canvasEngine === 'openpencil'}
			<button
				type="button"
				class="ds-fit-pill"
				data-active={isEditing ? 'true' : undefined}
				aria-pressed={isEditing}
				aria-label={`${m.studio_tool_edit()} (E)`}
				title={`${m.studio_tool_edit()} (E)`}
				disabled={!canEdit}
				onclick={() => pickTool(isEditing ? 'select' : 'edit')}
			>
				<Icon icon={Pencil} size={14} />
				<span class="ds-fit-text">{m.studio_tool_edit()}</span>
			</button>
		{/if}

		<button
			type="button"
			class="ds-tool-btn"
			data-active={tool === 'comment' ? 'true' : undefined}
			aria-pressed={tool === 'comment'}
			aria-label={`${m.studio_tool_comment()} (C)`}
			title={`${m.studio_tool_comment()} (C)`}
			onclick={() => pickTool(tool === 'comment' ? 'select' : 'comment')}
		>
			<Icon icon={MessageSquarePlus} size={15} />
		</button>

		{#if hasMultiTheme}
			<button
				type="button"
				class="ds-tool-btn"
				data-selected={themeOverride !== null ? 'true' : undefined}
				data-testid="canvas-theme-toggle"
				aria-pressed={themeOverride !== null}
				aria-label={themeOverride === 'dark' ? m.studio_theme_dark() : m.studio_theme_light()}
				title={themeOverride === 'dark' ? m.studio_theme_dark() : m.studio_theme_light()}
				onclick={cycleCanvasTheme}
			>
				<Icon icon={themeOverride === 'dark' ? Moon : Sun} size={15} />
			</button>
		{/if}

		{#if canvasEngine === 'openpencil'}
			<button
				type="button"
				class="ds-tool-btn"
				data-selected={inspectorOpen ? 'true' : undefined}
				aria-pressed={inspectorOpen}
				aria-label={m.studio_inspector()}
				title={m.studio_inspector()}
				onclick={() => (inspectorOpen = !inspectorOpen)}
			>
				<Icon icon={PanelRight} size={15} />
			</button>
		{/if}
	</div>
{/snippet}

{#snippet editPanel()}
	{#if board}
		<BoardPanel {board} variables={openPencilModel.variables} touch={isCompact} onask={askAboutPart} onclose={() => pickTool('select')} />
	{/if}
{/snippet}

{#snippet saveBar()}
	{#if board}<CanvasSaveBar editing={board} onsave={() => void saveBoard()} />{/if}
{/snippet}

{#snippet drawingStatus()}
	<div class="ds-drawing" data-testid="sora-drawing-status">
		<div class="ds-ready-copy">
			<span class="ds-ready-title" role="status">{soraStopped ? m.studio_stopped_title() : designsReady}</span>
			{#if soraStopped}
				<span class="ds-ready-sub">{designsReady}</span>
			{:else if soraActivity?.label}
				<span class="ds-ready-sub" aria-hidden="true">{soraActivity.label}</span>
			{/if}
		</div>
		{#if !soraStopped}
			<Button variant="secondary" size="md" ariaLabel={m.studio_stop_sora()} disabled={stopping} onclick={() => void stopSora()}>
				<span>{stopping ? m.studio_stopping() : m.studio_stop()}</span>
			</Button>
		{:else if !directionSent}
			<Button variant="secondary" size="md" disabled={sendingDirection} onclick={askToFinish}>
				<span>{m.studio_stopped_ask()}</span>
			</Button>
		{/if}
	</div>
{/snippet}

{#snippet guidedRail()}
	<aside class="ds-rail" aria-label={m.studio_sora_panel()} data-testid="sora-guided-rail">
		{#if !isCompact && !isTablet}
			<header class="ds-rail-top">
				<div class="ds-rail-top-left">
					<Button
						variant="ghost"
						size="sm"
						iconOnly
						href={onBack ? undefined : resolvedBackHref}
						ariaLabel={m.studio_back()}
						onclick={onBack}
					>
						<Icon icon={ChevronLeft} size={18} />
					</Button>
					<h1 class="ds-rail-project-title">{current ? current.title : m.studio_title()}</h1>
				</div>
				<div class="ds-rail-top-right">
					{@render versionAndExportControls()}
				</div>
			</header>
		{/if}

		<div class="ds-rail-scroll-wrap">
		<div class="ds-rail-scroll" bind:this={railScrollEl} data-nv-scroll>
			<div class="ds-sora-identity">
				<Mascot
					agent="sora"
					size={32}
					live
					mood={soraActivity?.active || sendingDirection || swappingPalette ? 'thinking' : isCurrentApproved ? 'happy' : 'idle'}
				/>
				<span class="ds-sora-name">Sora</span>
			</div>

			{#if soraDrawing || soraStopped}
				{@render drawingStatus()}
			{:else if current && penNotice?.kind !== 'failed'}
				<div class="ds-ready-card" role="status">
					<span class="ds-ready-icon" aria-hidden="true">
						<Icon icon={undrawn.length > 0 ? CircleDashed : CheckCircle2} size={16} />
					</span>
					<div class="ds-ready-copy">
						<span class="ds-ready-title">
							{#if undrawn.length > 0}
								{designsReady}
							{:else}
								{directionList.length >= 2 ? `Your ${directionList.length} directions are ready` : 'Your design preview is ready'}
							{/if}
						</span>
						<span class="ds-ready-sub">
							{activeDirection?.name ?? current.title} v{current.version}
						</span>
					</div>
					{#if isCurrentApproved}
						<Badge tone="accent">{m.studio_approved()}</Badge>
					{/if}
				</div>
			{/if}

			{#if showDirectionPicker && selectedDirection}
				<p class="ds-sora-bubble">
					Pick the direction that feels most like {current?.title ?? 'your app'}. Next you can try other colors, and once your app is built you can change any words or photos.
				</p>

				<div class="ds-user-bubble-row">
					<span class="ds-user-bubble" data-testid="selected-direction-pill">
						{m.studio_direction_slot({ number: String(selectedDirectionIndex + 1) })}
					</span>
				</div>

				<section class="ds-step-card" aria-label={stepTitle} data-testid="guided-step-card">
					<div class="ds-step-head">
						<span class="ds-step-title">{stepTitle}</span>
						<span class="ds-step-count">Step {guidedStep} of 3</span>
					</div>
					<div class="ds-step-segments" aria-hidden="true">
						{#each [1, 2, 3] as stepNum (stepNum)}
							<span class="ds-step-seg">
								<span
									class="ds-step-seg-fill"
									style:transform={`scaleX(${guidedStep >= stepNum ? 1 : 0})`}
								></span>
							</span>
						{/each}
					</div>
				</section>

				<p class="ds-sora-bubble">
					{#if selectedUndrawn}
						{m.studio_design_unfinished({ number: String(selectedDirectionIndex + 1) })}
					{:else if guidedStep === 1}
						{m.studio_direction_slot({ number: String(selectedDirectionIndex + 1) })} ({selectedDirection.name}) is highlighted on the canvas. Keep it to explore colors, or switch directions below.
					{:else if guidedStep === 2}
						{m.studio_direction_slot({ number: String(selectedDirectionIndex + 1) })} it is. Want to try other colors before Koda builds your app?
					{:else}
						{m.studio_direction_slot({ number: String(selectedDirectionIndex + 1) })} is ready. Send it to Koda to start building.
					{/if}
				</p>

				{#if guidedStep === 2 && current && isPenPreview(current) && !hasCanvasError}
					<div
						class="ds-palette-grid"
						role="group"
						aria-label={m.studio_swap_palette_title()}
						data-testid="palette-swap-popover"
					>
						{#each STUDIO_PALETTE_PRESETS as preset (preset.id)}
							{@const isActive = appliedPaletteId === preset.id}
							<button
								type="button"
								class="ds-palette-chip"
								aria-pressed={isActive}
								data-testid={`palette-preset-${preset.id}`}
								data-active={isActive ? 'true' : undefined}
								disabled={swappingPalette || buildingDirection || undrawn.length > 0 || hasCanvasError}
								onclick={() => void applyPalettePreset(preset.id)}
							>
								<span class="ds-swatches" aria-hidden="true">
									{#each preset.swatches as hex (hex)}
										<span class="ds-swatch-lg" style:background-color={hex}></span>
									{/each}
								</span>
								<span class="ds-palette-chip-name">{preset.name}</span>
								{#if isActive}
									<span class="ds-palette-check" aria-hidden="true"><Icon icon={Check} size={13} /></span>
								{/if}
							</button>
						{/each}
					</div>
				{/if}
			{/if}

			{#each sentNotes as note, idx (`note-${idx}`)}
				<div class="ds-user-bubble-row">
					<span class="ds-user-bubble">{note}</span>
				</div>
			{/each}

			{#if paletteAppliedName}
				<p class="ds-palette-status" role="status" data-testid="palette-applied-status">
					<Icon icon={BadgeCheck} size={14} />
					<span>{m.studio_palette_applied({ name: paletteAppliedName })}</span>
				</p>
			{/if}

			{#if directionSent}
				<div class="ds-inline-status" role="status">
					<span>{m.studio_refine_sent()}</span>
					<Button variant="secondary" size="sm" onclick={() => void refresh()}>
						<span>{m.studio_refine_refresh()}</span>
					</Button>
				</div>
			{/if}

			{#if sentToKodaSlot !== null && isCurrentApproved}
				<div class="ds-handoff-card" role="status" data-testid="sent-to-koda-banner">
					<div class="ds-handoff-copy">
						<Mascot agent="koda" size={20} live mood="happy" />
						<span>{sentToKoda(sentToKodaSlot)}</span>
					</div>
					{#if !embedded}
						<Button variant="secondary" size="sm" href={resolvedBackHref}>
							<span>{m.studio_refine_chat()}</span>
						</Button>
					{/if}
				</div>
			{/if}

			{#if buildDirectionError || swapPaletteError || directionError || composerError}
				<StateBanner
					kind="error"
					title={buildDirectionError || swapPaletteError || directionError || composerError}
				/>
			{/if}
		</div>
		</div>

		<div class="ds-rail-footer">
			{#if showDirectionPicker && selectedDirection}
				<div class="ds-choice-stack" data-testid="direction-picker-bar">
					{#if guidedStep === 1}
						<div
							class="ds-choice-pills"
							data-step-layout={directionList.length === 3
								? current && isPenPreview(current)
									? '3-2'
									: '3-1'
								: '2x2'}
						>
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-primary ds-choice-pill-dir"
								data-testid="keep-direction-btn"
								disabled={hasCanvasError}
								onclick={() => (guidedStep = 2)}
							>
								Keep {m.studio_direction_slot({ number: String(selectedDirectionIndex + 1) })}
							</button>
							{#each directionList as dir, idx (dir.id)}
								{#if dir.id !== effectiveDirectionId}
									<button
										type="button"
										class="ds-choice-pill ds-choice-pill-dir"
										disabled={hasCanvasError}
										onclick={() => pickDirectionSlot(dir.id)}
									>
										{m.studio_direction_slot({ number: String(idx + 1) })}
									</button>
								{/if}
							{/each}
							{#if current && isPenPreview(current)}
								<button
									type="button"
									class="ds-choice-pill ds-choice-pill-action"
									data-testid="swap-palette-trigger"
									disabled={swappingPalette || buildingDirection || undrawn.length > 0 || hasCanvasError}
									onclick={() => {
										swapPaletteError = '';
										guidedStep = 2;
									}}
								>
									<Icon icon={Palette} size={14} />
									<span>{m.studio_swap_palette()}</span>
								</button>
							{/if}
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-action"
								data-testid="generate-more-directions"
								disabled={sendingDirection || buildingDirection || swappingPalette}
								onclick={generateThreeMore}
							>
								<Icon icon={RefreshCw} size={14} />
								<span>{m.studio_generate_more()}</span>
							</button>
						</div>
					{:else if guidedStep === 2}
						<div class="ds-choice-pills" data-step-layout="1-2">
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-primary ds-choice-pill-full"
								data-testid="keep-colors-btn"
								disabled={hasCanvasError}
								onclick={() => (guidedStep = 3)}
							>
								Keep these colors
							</button>
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-action"
								disabled={hasCanvasError}
								onclick={() => (guidedStep = 1)}
							>
								Back to directions
							</button>
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-action"
								data-testid="generate-more-directions"
								disabled={sendingDirection || buildingDirection || swappingPalette}
								onclick={generateThreeMore}
							>
								<Icon icon={RefreshCw} size={14} />
								<span>{m.studio_generate_more()}</span>
							</button>
						</div>
					{:else}
						<div class="ds-choice-pills" data-step-layout="2">
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-action"
								data-testid="swap-palette-trigger"
								disabled={hasCanvasError}
								onclick={() => (guidedStep = 2)}
							>
								<Icon icon={Palette} size={14} />
								<span>Change colors</span>
							</button>
							<button
								type="button"
								class="ds-choice-pill ds-choice-pill-action"
								data-testid="generate-more-directions"
								disabled={sendingDirection || buildingDirection || swappingPalette}
								onclick={generateThreeMore}
							>
								<Icon icon={RefreshCw} size={14} />
								<span>{m.studio_generate_more()}</span>
							</button>
						</div>
					{/if}

					<button
						type="button"
						class="ds-action-btn ds-action-primary ds-action-full"
						data-testid="build-with-direction-cta"
						disabled={buildingDirection || swappingPalette || selectedUndrawn || hasCanvasError}
						aria-busy={buildingDirection ? 'true' : undefined}
						onclick={askToUse}
					>
						<span>
							{buildingDirection
								? m.studio_building_with_design()
								: selectedUndrawn
									? m.studio_design_unfinished({ number: String(selectedDirectionIndex + 1) })
									: appExists
										? m.studio_use_look()
										: m.studio_build_with_design({ number: String(selectedDirectionIndex + 1) })}
						</span>
					</button>
				</div>
			{:else if current && !isCurrentApproved}
				<Button
					variant="primary"
					size="lg"
					width="full"
					disabled={hasCanvasError}
					onclick={askToUse}
				>
					<span>{appExists ? m.studio_use_look() : m.studio_approve()}</span>
				</Button>
			{/if}

			<form
				class="ds-composer"
				data-nv-composer
				data-testid="sora-rail-composer"
				onsubmit={(event) => {
					event.preventDefault();
					void submitSoraNote(composerText);
				}}
			>
				<div class="ds-composer-inner" data-nv-composer-inner>
					<textarea
						bind:value={composerText}
						rows={1}
						maxlength={FEEDBACK_CHARS}
						enterkeyhint="send"
						class="ds-composer-input"
						aria-label={m.studio_refine_title()}
						placeholder="Tell Sora what you’d like…"
						onkeydown={handleComposerKeydown}
					></textarea>
					<button
						type="submit"
						class="ds-composer-send"
						aria-label={m.studio_message_sora()}
						disabled={!composerText.trim() || composerSending || sendingDirection}
						aria-busy={composerSending ? 'true' : undefined}
					>
						<Icon icon={ArrowUp} size={15} />
					</button>
				</div>
			</form>
		</div>
	</aside>
{/snippet}

<div class="ds-shell" data-embedded={embedded ? 'true' : undefined} data-testid="design-canvas">
	{#if showDirectionSkeleton}
		{@render topBarHeader()}
		<section class="ds-loading-stage" aria-busy="true" data-testid="directions-skeleton">
			<div class="ds-loading-inner">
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
			</div>
		</section>
	{:else if !current && directionList.length === 0 && !soraActivity?.active}
		{@render topBarHeader()}
		<section class="ds-empty-stage" data-testid="studio-empty">
			<div class="ds-empty-card">
				<Mascot agent="sora" size={32} live mood="idle" />
				<h2 class="ds-empty-title">{m.studio_empty_title()}</h2>
				<p class="ds-empty-body">{m.studio_empty_body()}</p>
				{#if !embedded}
					<div class="ds-empty-foot">
						<Button variant="secondary" size="md" href={resolvedBackHref}>
							<Icon icon={ChevronLeft} size={16} />
							<span>{m.studio_back()}</span>
						</Button>
					</div>
				{/if}
			</div>
		</section>
	{:else}
		{#if embedded || isCompact || isTablet}
			{@render topBarHeader()}
		{/if}

		{#if !embedded && isCompact}
			<div class="ds-mobile-switcher" data-testid="mobile-pane-switcher">
				<Segmented
					options={[
						{ value: 'canvas', label: 'Canvas' },
						{ value: 'sora', label: 'Sora' },
					]}
					bind:value={mobilePane}
					ariaLabel={m.studio_mode()}
					size="md"
				/>
			</div>
		{/if}

		{#if (soraDrawing || soraStopped) && (embedded || (isCompact && mobilePane === 'canvas'))}
			<div class="ds-notice-strip">
				{@render drawingStatus()}
			</div>
		{/if}

		{#if embedded && directionSent}
			<div class="ds-notice-strip">
				<div class="ds-status-bar" role="status">
					<span class="ds-status-copy">{m.studio_refine_sent()}</span>
					<Button variant="secondary" size="sm" onclick={() => void refresh()}>
						<span>{m.studio_refine_refresh()}</span>
					</Button>
				</div>
			</div>
		{/if}

		{#if embedded && sentToKodaSlot !== null && isCurrentApproved}
			<div class="ds-handoff-strip" role="status" data-testid="sent-to-koda-banner">
				<div class="ds-handoff-copy">
					<Mascot agent="koda" size={20} live mood="happy" />
					<span>{sentToKoda(sentToKodaSlot)}</span>
				</div>
			</div>
		{/if}

		<div class="ds-workspace" data-embedded={embedded ? 'true' : undefined}>
			{#if embedded || !isCompact || mobilePane === 'canvas'}
				<section class="ds-canvas-pane" aria-label={m.studio_title()}>
					{#if showTopRadioStrip}
						<div class="ds-radio-strip-bar">
							<div
								class="ds-radio-strip"
								role="radiogroup"
								aria-label={m.studio_direction_picker_label()}
								data-nv-scroll
							>
								{#each directionList as dir, idx (dir.id)}
									{@const chosen = dir.id === effectiveDirectionId}
									<button
										bind:this={stripRadioButtons[dir.id]}
										type="button"
										role="radio"
										aria-checked={chosen}
										tabindex={chosen ? 0 : -1}
										data-testid={`direction-card-${idx + 1}`}
										data-chosen={chosen ? 'true' : undefined}
										class="ds-radio-pill"
										onclick={() => pickDirectionSlot(dir.id)}
										onkeydown={(event) => handleStripRadioKeydown(event, idx)}
									>
										<span class="ds-radio-dot" data-chosen={chosen ? 'true' : undefined} aria-hidden="true"></span>
										<span class="ds-radio-slot">{m.studio_direction_slot({ number: String(idx + 1) })}</span>
										<span class="ds-radio-name">{dir.name}</span>
									</button>
								{/each}
							</div>
						</div>
					{:else if showArtboardSwitcher}
						<div class="ds-artboard-switcher-bar">
							<div
								class="ds-artboard-switcher"
								role="tablist"
								aria-label={m.studio_title()}
								data-testid="artboard-switcher"
								data-nv-scroll
							>
								{#if canvasEngine === 'openpencil'}
									{#each openPencilModel.frames as frame, idx (frame.id)}
										<button
											type="button"
											role="tab"
											aria-selected={activeOpenPencilIndex === idx}
											class="ds-artboard-btn"
											onclick={() => selectArtboard(idx)}
										>
											<span class="ds-artboard-btn-label">{frame.title}</span>
										</button>
									{/each}
								{:else}
									{#each allFramePages as pageItem, idx (pageItem.path)}
										<button
											type="button"
											role="tab"
											aria-selected={activeFramePage?.path === pageItem.path}
											class="ds-artboard-btn"
											onclick={() => selectArtboard(idx)}
										>
											<span class="ds-artboard-btn-label">{pageItem.title}</span>
										</button>
									{/each}
								{/if}
							</div>
						</div>
					{/if}

					<div class="ds-stage-frame" data-tools={isToolbarOnStage ? '' : undefined}>
						<CanvasStage panel={isEditing ? editPanel : undefined} bar={hasChanges ? saveBar : undefined}>
							<div class="ds-stage" bind:this={stageEl}>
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
										soraActivity={canvasActivity}
										{themeOverride}
										onThemeOverride={(next) => (themeOverride = next)}
										{directionSlots}
										selectedDirectionId={effectiveDirectionId}
										showInlineRadios={showCanvasInlineRadios}
										onSelectDirection={pickDirectionSlot}
										singleArtboard={isSingleArtboard}
										activeFrameIndex={activeOpenPencilIndex}
										pins={canvasPins}
										selectedNodeId={isEditing ? (board?.part?.id ?? null) : (selection?.id ?? null)}
										loading={penNotice?.kind === 'loading'}
										errorTitle={penNotice?.kind === 'failed' ? m.studio_pen_failed_title() : undefined}
										errorDetail={penNotice?.kind === 'failed'
											? penNotice.reason === 'unreachable'
												? m.studio_pen_unreachable()
												: m.studio_pen_unreadable()
											: undefined}
										onretry={retryPen}
										onhit={handleOpenPencilHit}
										onemptyclick={() => (isEditing ? board?.choose(null) : clearSelection())}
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
										use:canvasFocusable
										class="ds-frames-viewport"
										role="region"
										aria-label={m.studio_title()}
										data-nv-dot-canvas
										data-panning={tool === 'move' ? 'true' : undefined}
										data-testid="spatial-canvas-viewport"
									>
										<div
											class="ds-frames-plane"
											data-single-artboard={isSingleArtboard ? 'true' : undefined}
											data-compare={showFramesDirectionComparison ? 'true' : undefined}
											style:transform={`translate(${panX}px, ${panY}px) scale(${zoom})`}
											data-testid="spatial-canvas-plane"
										>
											{#if showFramesDirectionComparison}
												<div
													class="ds-compare-row"
													role="radiogroup"
													aria-label={m.studio_direction_picker_label()}
												>
													{#each directionList as dir, idx (dir.id)}
														{@const chosen = dir.id === effectiveDirectionId}
														{@const srcInfo = directionFrameSource(dir, idx)}
														{#if srcInfo}
															<article
																class="ds-artboard"
																data-chosen={chosen ? 'true' : undefined}
																data-selectable={tool === 'select' ? 'true' : undefined}
																data-artboard-page={srcInfo.pagePath}
																style:width={`${compareCardW}px`}
															>
																<button
																	bind:this={stripRadioButtons[dir.id]}
																	type="button"
																	role="radio"
																	aria-checked={chosen}
																	tabindex={chosen ? 0 : -1}
																	data-testid={`direction-card-${idx + 1}`}
																	data-chosen={chosen ? 'true' : undefined}
																	class="ds-inline-radio"
																	onclick={() => pickDirectionSlot(dir.id)}
																	onkeydown={(event) => handleStripRadioKeydown(event, idx)}
																>
																	<span class="ds-radio-dot" data-chosen={chosen ? 'true' : undefined} aria-hidden="true"></span>
																	<span class="ds-inline-radio-slot">{m.studio_direction_slot({ number: String(idx + 1) })}</span>
																	<span class="ds-inline-radio-name">{dir.name}</span>
																</button>
																<div
																	class="ds-artboard-frame-box"
																	data-chosen={chosen ? 'true' : undefined}
																	style:width={`${compareCardW}px`}
																	style:height={`${compareCardH}px`}
																>
																	{#key `${srcInfo.preview.preview_token}/${srcInfo.pagePath}/${dir.id}`}
																		<iframe
																			bind:this={canvasFrames[`${dir.id}:${srcInfo.pagePath}`]}
																			class="ds-artboard-frame-scaled"
																			data-inert={tool !== 'comment' ? 'true' : undefined}
																			style:width={`${compareFrameLogicalW}px`}
																			style:height={`${Math.ceil(compareCardH / compareFrameScale)}px`}
																			style:transform={`scale(${compareFrameScale})`}
																			src={previewUrl(srcInfo.preview, srcInfo.pagePath)}
																			sandbox="allow-scripts"
																			referrerpolicy="no-referrer"
																			title={m.studio_frame_title({ title: chosen ? srcInfo.pageTitle : dir.name })}
																		></iframe>
																	{/key}
																	{#if tool === 'select'}
																		<button
																			type="button"
																			class="ds-artboard-hit"
																			tabindex="-1"
																			aria-label={`${m.studio_direction_slot({ number: String(idx + 1) })} ${dir.name}`}
																			onclick={() => pickDirectionSlot(dir.id)}
																		></button>
																	{/if}
																</div>
															</article>
														{/if}
													{/each}
												</div>
											{:else}
												{#each renderedFramePages as pageItem (pageItem.path)}
													<article
														class="ds-artboard"
														data-artboard-page={pageItem.path}
														style:width={isSingleArtboard
															? stageWidth > 0
																? `${Math.max(260, stageWidth - 24)}px`
																: '100%'
															: `${canvasBoardWidth}px`}
													>
														<span class="ds-artboard-label">{pageItem.title}</span>
														{#key `${current.preview_token}/${pageItem.path}`}
															<iframe
																bind:this={canvasFrames[pageItem.path]}
																class="ds-artboard-frame"
																data-inert={tool === 'move' ? 'true' : undefined}
																style:width={isSingleArtboard
																	? stageWidth > 0
																		? `${Math.max(260, stageWidth - 24)}px`
																		: '100%'
																	: `${canvasBoardWidth}px`}
																src={previewUrl(current, pageItem.path)}
																sandbox="allow-scripts"
																referrerpolicy="no-referrer"
																title={m.studio_frame_title({ title: pageItem.title })}
															></iframe>
														{/key}
													</article>
												{/each}
											{/if}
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

								{#if waiting > 0 && !hasCanvasError && !hasChanges}
									<div
										data-testid="revise-with-sora-bar"
										class="ds-revise-bar"
										role="region"
										aria-label={m.studio_refine_title()}
									>
										<Mascot agent="sora" size={20} live mood={asking ? 'thinking' : 'idle'} />
										<span class="ds-revise-count">{openNotesLabel(waiting)}</span>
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

								{#if isToolbarOnStage}
									<div class="ds-toolbar-wrap">
										{@render canvasToolbar(false)}
									</div>
								{/if}
							</div>
						</CanvasStage>
					</div>

					{#if hasDock}
						<div class="ds-embedded-bar" bind:clientHeight={dockHeight} data-unified={unifiedEmbeddedDock ? 'true' : undefined} data-testid="direction-picker-bar">
							<div class="ds-embedded-row">
								{#if unifiedEmbeddedDock}
									{@render canvasToolbar(true)}
								{/if}
								<div
									class="ds-embedded-actions"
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
													disabled={swappingPalette || buildingDirection || undrawn.length > 0 || hasCanvasError}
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
														{@const isActive = appliedPaletteId === preset.id}
														<button
															type="button"
															role="menuitem"
															class="ds-palette-item"
															data-testid={`palette-preset-${preset.id}`}
															data-active={isActive ? 'true' : undefined}
															disabled={swappingPalette || undrawn.length > 0 || hasCanvasError}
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
															{#if isActive}
																<span class="ds-palette-check" aria-hidden="true"><Icon icon={Check} size={14} /></span>
															{:else}
																<Badge tone="neutral">{preset.mode === 'dark' ? 'Dark' : 'Light'}</Badge>
															{/if}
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
									disabled={buildingDirection || swappingPalette || selectedUndrawn || hasCanvasError}
									aria-busy={buildingDirection ? 'true' : undefined}
									onclick={askToUse}
								>
									<span>
										{buildingDirection
											? m.studio_building_with_design()
											: selectedUndrawn
												? m.studio_design_unfinished({ number: String(selectedDirectionIndex + 1) })
												: appExists
													? m.studio_use_look()
													: m.studio_build_with_design({ number: String(selectedDirectionIndex + 1) })}
									</span>
								</button>
								</div>
							</div>
							{#if paletteAppliedName}
								<p class="ds-palette-status" role="status" data-testid="palette-applied-status">
									<Icon icon={BadgeCheck} size={14} />
									<span>{m.studio_palette_applied({ name: paletteAppliedName })}</span>
								</p>
							{/if}
							{#if buildDirectionError || swapPaletteError || directionError}
								<StateBanner kind="error" title={buildDirectionError || swapPaletteError || directionError} />
							{/if}
						</div>
					{/if}
				</section>
			{/if}

			{#if !embedded && (!isCompact || mobilePane === 'sora')}
				{@render guidedRail()}
			{/if}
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
			title={appExists ? m.studio_use_look_question() : m.studio_approve_question({ version: current.version })}
			size="sm"
		>
			<p class="ds-dialog-copy">
				{appExists ? m.studio_use_look_explain() : m.studio_approve_explain()}
				{#if waiting > 0}
					{' '}
					{m.studio_approve_waiting({ count: waiting })}
				{/if}
			</p>
			{#if approveError || buildDirectionError}
				<StateBanner kind="error" title={approveError || buildDirectionError} />
			{/if}
			{#snippet footer()}
				<div class="ds-dialog-foot">
					<Button variant="secondary" size="md" onclick={() => (confirming = false)}>
						<span>{m.studio_approve_cancel()}</span>
					</Button>
					{#if appExists}
						<Button variant="primary" size="md" disabled={buildingDirection} loading={buildingDirection} onclick={() => void buildSelectedDirection()}>
							<span>{m.studio_use_look()}</span>
						</Button>
					{:else}
						<Button variant="primary" size="md" disabled={approving} loading={approving} onclick={() => void approve()}>
							<span>{m.studio_approve_confirm({ version: current.version })}</span>
						</Button>
					{/if}
				</div>
			{/snippet}
		</Dialog>
	{/if}

	<div style:--nv-toast-bottom={hasDock ? `${dockHeight + 18}px` : undefined}><Toast items={toastItems} /></div>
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

	.ds-shell[data-embedded='true'] {
		height: 100%;
	}

	.ds-embedded-top {
		position: relative;
		z-index: 40;
		display: flex;
		min-height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 4px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ds-embedded-top-left {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 8px;
	}

	.ds-embedded-top-right {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.ds-embedded-sub {
		font-size: var(--nv-text-control);
		color: var(--nv-text-2);
	}

	.ds-embedded-sub .ds-sub-dir {
		font-weight: 500;
		color: var(--nv-text);
	}

	.ds-embedded-label {
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.ds-shell > :global(.tb-bar) {
		position: relative;
		z-index: 40;
		flex-shrink: 0;
	}

	.ds-workspace {
		display: flex;
		flex: 1;
		min-height: 0;
		width: 100%;
		overflow: hidden;
	}

	.ds-canvas-pane {
		position: relative;
		z-index: 1;
		display: flex;
		flex: 1;
		min-width: 0;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.ds-rail {
		position: relative;
		z-index: 20;
		display: flex;
		width: 364px;
		flex-shrink: 0;
		min-height: 0;
		flex-direction: column;
		border-left: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ds-rail-top {
		position: relative;
		z-index: 40;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		height: var(--nv-topbar-h);
		padding-inline: 12px;
		border-bottom: 1px solid var(--nv-border);
		flex-shrink: 0;
	}

	.ds-rail-top-left,
	.ds-rail-top-right {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.ds-rail-top-left {
		flex: 1;
	}

	.ds-rail-top-right {
		flex-shrink: 0;
	}

	.ds-rail-project-title {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ds-rail-scroll-wrap {
		position: relative;
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
	}

	.ds-rail-scroll-wrap::after {
		content: '';
		position: absolute;
		inset-inline: 0;
		bottom: 0;
		height: 24px;
		pointer-events: none;
		background: linear-gradient(to bottom, transparent, var(--nv-surface));
	}

	.ds-rail-scroll {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 16px 16px 24px;
		scroll-padding-bottom: 24px;
	}

	.ds-sora-identity {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
		padding-bottom: 4px;
		text-align: center;
	}

	.ds-sora-name {
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ds-drawing {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.ds-sora-identity + .ds-drawing {
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ds-ready-card {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ds-ready-icon {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.ds-ready-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.ds-ready-title {
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ds-ready-sub {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-sora-bubble {
		margin: 0;
		padding: 4px 0;
		border: 0;
		background: transparent;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text);
		text-wrap: pretty;
	}

	.ds-user-bubble-row {
		display: flex;
		justify-content: flex-end;
	}

	.ds-user-bubble {
		max-width: 85%;
		padding: 8px 16px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.ds-step-card {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ds-step-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.ds-step-title {
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ds-step-count {
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ds-step-segments {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 4px;
		width: 100%;
	}

	.ds-step-seg {
		position: relative;
		height: 3.5px;
		overflow: hidden;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
	}

	.ds-step-seg-fill {
		display: block;
		height: 100%;
		width: 100%;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		transform-origin: left center;
	}

	@media (prefers-reduced-motion: no-preference) {
		.ds-step-seg-fill {
			transition: transform var(--nv-dur-menu) var(--nv-ease-out);
		}
	}

	.ds-palette-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
	}

	.ds-palette-chip {
		display: flex;
		min-width: 0;
		min-height: 40px;
		align-items: center;
		gap: 8px;
		padding: 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font: 500 var(--nv-text-meta) / 1.2 inherit;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-palette-chip:not(:disabled):active {
		transform: scale(0.96);
	}

	.ds-palette-chip:disabled {
		opacity: 0.48;
		cursor: not-allowed;
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-palette-chip:hover:not(:disabled) {
			background: var(--nv-surface-hover);
			border-color: var(--nv-accent);
		}
	}

	.ds-palette-chip[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-palette-chip-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ds-palette-check {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.ds-inline-status {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 8px 12px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
	}

	.ds-handoff-card {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 32%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-rail-footer {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 12px 16px max(12px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
		flex-shrink: 0;
	}

	.ds-choice-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ds-choice-pills {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.ds-choice-pill {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 38px;
		padding: 8px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font: 500 var(--nv-text-control) / 1.2 inherit;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-choice-pill:not(:disabled):active {
		transform: scale(0.96);
	}

	.ds-choice-pill:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.ds-choice-pill-primary {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
		font-weight: var(--nv-weight-medium, 500);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-choice-pill:hover:not(:disabled) {
			background: var(--nv-surface-hover);
		}
	}

	.ds-composer {
		width: 100%;
	}

	.ds-composer-inner {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 8px 8px 8px 16px;
	}

	.ds-composer-inner:focus-within {
		outline: 2px solid color-mix(in oklab, var(--nv-accent) 45%, transparent);
		outline-offset: -2px;
		border-radius: inherit;
	}

	.ds-composer-input {
		flex: 1;
		min-width: 0;
		min-height: 24px;
		max-height: 108px;
		field-sizing: content;
		resize: none;
		padding: 4px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: 400 var(--nv-text-body) / 1.4 inherit;
		outline: none;
	}

	.ds-composer-input::placeholder {
		color: var(--nv-text-3);
	}

	.ds-composer-send {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		border: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-composer-send:not(:disabled):active {
		transform: scale(0.96);
	}

	.ds-composer-send:disabled {
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		cursor: not-allowed;
	}

	.ds-mobile-switcher {
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.ds-mobile-switcher :global(.nv-seg) {
		background: var(--nv-bg);
		border-color: var(--nv-border-strong);
	}

	.ds-mobile-switcher :global(.nv-seg[data-size='md'] .nv-seg-opt) {
		height: 38px;
		min-height: 38px;
		font-size: var(--nv-text-control);
	}

	.ds-mobile-switcher :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	:global([data-nv-root][data-theme='light']) .ds-mobile-switcher :global(.nv-seg-opt[data-active='true']) {
		background: var(--nv-surface);
	}

	.ds-artboard-switcher-bar {
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.ds-artboard-switcher {
		display: flex;
		align-items: center;
		gap: 8px;
		overflow-x: auto;
		touch-action: pan-x pan-y;
	}

	.ds-artboard-btn {
		display: inline-flex;
		flex: 1 0 auto;
		min-width: 0;
		min-height: 38px;
		align-items: center;
		justify-content: center;
		padding: 8px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font: 500 var(--nv-text-meta) / 1.2 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ds-artboard-btn[aria-selected='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-artboard-btn-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		max-width: 16ch;
	}

	.ds-radio-strip-bar {
		container-type: inline-size;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.ds-radio-strip {
		display: flex;
		align-items: center;
		gap: 8px;
		padding-block: 4px;
		overflow-x: auto;
		touch-action: pan-x pan-y;
	}

	.ds-radio-pill {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		min-height: 40px;
		padding: 8px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font: 500 var(--nv-text-control) / 1.2 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		outline-offset: -2px;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ds-radio-pill[data-chosen='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-radio-dot {
		display: inline-flex;
		width: 15px;
		height: 15px;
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
		width: 5px;
		height: 5px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-ink);
	}

	.ds-radio-slot {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-radio-name {
		max-width: 14ch;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--nv-text-2);
	}

	@container (max-width: 480px) {
		.ds-radio-strip {
			display: grid;
			grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
			gap: 8px;
			padding-block: 0;
			overflow: visible;
		}

		.ds-radio-pill {
			width: 100%;
			min-width: 0;
			min-height: 44px;
			justify-content: center;
			gap: 4px;
			padding: 8px;
			font-size: var(--nv-text-meta);
		}

		.ds-radio-dot {
			width: 14px;
			height: 14px;
		}

		.ds-radio-name {
			display: none;
		}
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
		gap: 0;
	}

	.ds-heading {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		letter-spacing: -0.01em;
		color: var(--nv-text);
	}

	.ds-sub {
		display: flex;
		align-items: center;
		gap: 4px;
		min-width: 0;
		max-width: 100%;
		overflow: hidden;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		line-height: 1.25;
		color: var(--nv-text-2);
	}

	.ds-sub-dir {
		min-width: 0;
		flex: 0 1 auto;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ds-sub-ver {
		flex-shrink: 0;
		white-space: nowrap;
	}

	.ds-sub-approved {
		display: none;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-accent-text);
	}

	.ds-sub-dir-desktop {
		display: inline;
	}

	.ds-top-approved-badge {
		display: inline-flex;
	}

	.ds-tabular {
		font-variant-numeric: tabular-nums;
	}

	.ds-top-trigger {
		box-sizing: border-box;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 4px;
		height: 32px;
		padding-inline: 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
		font: 500 var(--nv-text-meta) / 1 inherit;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-top-trigger:not(:disabled):active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-top-trigger:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
		}
	}

	.ds-export-caret {
		display: inline-flex;
	}

	.ds-device-group {
		box-sizing: border-box;
		display: inline-flex;
		align-items: center;
		height: 32px;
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
		height: 26px;
		border-radius: var(--nv-r-xs);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ds-device-icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.ds-device-icon[data-rotated='true'] {
		transform: rotate(90deg);
	}

	.ds-device-btn::after {
		content: '';
		position: absolute;
		inset: -3px 0;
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
		gap: 4px;
		min-width: 224px;
	}

	.ds-palette-menu {
		min-width: min(264px, calc(100cqi - 24px));
	}

	.ds-menu-heading {
		padding: 8px 8px 4px;
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.ds-menu-item,
	.ds-palette-item {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		width: 100%;
		min-height: 36px;
		padding: 8px 12px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		font: 500 var(--nv-text-control) / 1.3 inherit;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ds-menu-item[data-active='true'],
	.ds-palette-item[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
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
		gap: 0;
	}

	.ds-menu-item-title {
		font-weight: var(--nv-weight-medium, 500);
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

	.ds-swatches {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
	}

	.ds-swatch-lg {
		width: 10px;
		height: 10px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
	}

	.ds-notice-strip,
	.ds-handoff-strip {
		padding: 12px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ds-status-bar,
	.ds-handoff-strip {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.ds-status-copy {
		font-size: var(--nv-text-control);
		color: var(--nv-text-2);
	}

	.ds-handoff-strip {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-handoff-copy {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.ds-embedded-bar {
		position: relative;
		z-index: 30;
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 8px 16px max(8px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
		flex-shrink: 0;
	}

	.ds-embedded-row {
		display: flex;
		width: 100%;
		align-items: center;
		justify-content: flex-end;
		gap: 12px;
	}

	.ds-embedded-bar[data-unified='true'] .ds-embedded-row {
		justify-content: space-between;
	}

	.ds-embedded-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.ds-palette-wrap {
		display: inline-flex;
	}

	@media (min-width: 641px) {
		.ds-palette-wrap :global(.nv-pop-panel) {
			top: auto;
			bottom: calc(100% + 8px);
			transform-origin: bottom right;
		}
	}

	.ds-action-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		min-height: 38px;
		padding-inline: 16px;
		border-radius: var(--nv-r-md);
		border: 1px solid transparent;
		font: 500 var(--nv-text-control) / 1 inherit;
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

	.ds-action-full {
		width: 100%;
		min-height: 42px;
	}

	.ds-action-btn:not(:disabled):active {
		transform: scale(0.96);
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
		gap: 8px;
		margin: 0;
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-accent-text);
	}

	@container (max-width: 480px) {
		.ds-embedded-actions[data-count='3'] {
			display: grid;
			width: 100%;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}

		.ds-embedded-actions[data-count='2'] {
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

		.ds-palette-wrap :global(.nv-pop-panel) {
			inset-inline-start: 0;
			inset-inline-end: auto;
			transform-origin: bottom left;
		}

		.ds-embedded-actions .ds-action-btn {
			width: 100%;
			min-height: 44px;
			padding-inline: 12px;
			font-size: var(--nv-text-control);
		}

		.ds-embedded-actions[data-count='3'] .ds-action-primary {
			grid-column: 1 / -1;
		}
	}

	@container (min-width: 711px) and (max-width: 840px) {
		.ds-embedded-row .ds-fit-text {
			display: none;
		}
	}

	@container (max-width: 710px) {
		.ds-embedded-bar[data-unified='true'] .ds-embedded-row {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
		}

		.ds-embedded-row .ds-toolbar[data-inline='true'] {
			align-self: center;
		}

		.ds-embedded-bar[data-unified='true'] .ds-embedded-actions[data-count] {
			display: flex;
		}

		.ds-embedded-bar[data-unified='true'] .ds-palette-wrap,
		.ds-embedded-bar[data-unified='true'] .ds-palette-wrap :global(.nv-pop-wrap),
		.ds-embedded-bar[data-unified='true'] .ds-embedded-actions .ds-action-btn {
			display: flex;
			width: auto;
			flex: 1 1 auto;
		}
	}

	@container (max-width: 480px) {
		.ds-embedded-bar[data-unified='true'] .ds-action-secondary :global(svg) {
			display: none;
		}
	}

	@container (max-width: 340px) {
		.ds-embedded-actions .ds-action-btn {
			padding-inline: 8px;
			gap: 4px;
			font-size: var(--nv-text-meta);
		}
	}

	.ds-loading-stage {
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		align-items: center;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 24px 16px;
	}

	.ds-loading-inner {
		display: flex;
		width: 100%;
		margin-block: auto;
		flex-direction: column;
		align-items: center;
		gap: 20px;
	}

	.ds-loading-head {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 12px;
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
		gap: 16px;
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
		font-weight: var(--nv-weight-medium, 500);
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
		gap: 12px;
		padding: 28px 24px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-panel-shadow);
		text-align: center;
	}

	.ds-empty-title {
		margin: 4px 0 0;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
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
		padding: 24px;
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
		gap: 24px;
		transform-origin: top left;
	}

	.ds-compare-row {
		display: inline-flex;
		align-items: flex-start;
		gap: 20px;
	}

	.ds-frames-plane[data-single-artboard='true'] {
		width: 100%;
	}

	.ds-artboard {
		display: flex;
		min-width: 0;
		flex-shrink: 0;
		flex-direction: column;
		gap: 8px;
		overflow: visible;
	}

	.ds-inline-radio {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		align-self: flex-start;
		max-width: 100%;
		min-height: 28px;
		padding: 4px 8px 4px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font: 500 var(--nv-text-control) / 1.2 inherit;
		white-space: nowrap;
		overflow: hidden;
		cursor: pointer;
		touch-action: manipulation;
	}

	.ds-inline-radio[data-chosen='true'] {
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-inline-radio-slot {
		flex-shrink: 0;
		color: inherit;
		font-weight: var(--nv-weight-medium, 500);
	}

	.ds-inline-radio-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--nv-text-3);
		font-weight: 400;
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
		overflow: hidden;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
		outline: 1px solid var(--nv-border-strong);
		outline-offset: -1px;
		box-shadow: var(--nv-shadow-float);
	}

	.ds-artboard-frame-box {
		position: relative;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		background: var(--nv-surface);
		outline: 1px solid var(--nv-img-outline);
		outline-offset: -1px;
		box-shadow: var(--nv-shadow-card);
		transition:
			box-shadow var(--nv-dur-fast) var(--nv-ease-out),
			outline-color var(--nv-dur-fast) var(--nv-ease-out),
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ds-artboard-hit {
		position: absolute;
		inset: 0;
		z-index: 3;
		border: 0;
		padding: 0;
		background: transparent;
		cursor: pointer;
		touch-action: manipulation;
	}

	.ds-artboard-frame-box[data-chosen='true'] {
		outline: 2px solid var(--nv-accent);
		outline-offset: 0;
		box-shadow: 0 0 0 4px var(--nv-accent-soft), var(--nv-shadow-float);
	}

	@media (hover: hover) and (pointer: fine) {
		.ds-artboard[data-selectable='true']:not([data-chosen='true']):hover .ds-artboard-frame-box {
			outline: 2px solid color-mix(in oklab, var(--nv-accent) 55%, var(--nv-border-strong));
			outline-offset: 0;
			box-shadow: var(--nv-shadow-float);
			transform: translateY(-2px);
		}

		.ds-artboard[data-selectable='true']:not([data-chosen='true']):hover .ds-inline-radio {
			color: var(--nv-text);
		}

		.ds-artboard[data-selectable='true']:not([data-chosen='true']):hover .ds-radio-dot {
			border-color: var(--nv-accent);
		}
	}

	.ds-artboard[data-selectable='true']:active .ds-artboard-frame-box {
		transform: scale(0.992);
	}

	@media (prefers-reduced-motion: reduce) {
		.ds-artboard[data-selectable='true']:not([data-chosen='true']):hover .ds-artboard-frame-box,
		.ds-artboard[data-selectable='true']:active .ds-artboard-frame-box {
			transform: none;
		}
	}

	.ds-artboard-frame-scaled {
		display: block;
		border: 0;
		background: var(--nv-surface);
		transform-origin: top left;
	}

	.ds-artboard-frame-scaled[data-inert='true'],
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
		gap: 12px;
		padding: 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.ds-pin-head {
		display: flex;
		flex-direction: column;
		gap: 0;
	}

	.ds-pin-title {
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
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
		gap: 12px;
	}

	.ds-pin-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
	}

	.ds-revise-bar {
		position: absolute;
		bottom: calc(68px + env(safe-area-inset-bottom, 0px));
		left: 50%;
		z-index: 24;
		display: inline-flex;
		max-width: calc(100% - 24px);
		transform: translateX(-50%);
		align-items: center;
		gap: 12px;
		padding: 8px 8px 8px 12px;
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

	.ds-stage-frame {
		display: flex;
		min-height: 0;
		flex: 1;
	}

	.ds-stage-frame[data-tools] {
		--cst-bar-bottom: calc(68px + env(safe-area-inset-bottom, 0px));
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
		padding: 4px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		pointer-events: auto;
	}

	.ds-toolbar[data-inline='true'] {
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		box-shadow: none;
	}

	.ds-tool-btn,
	.ds-fit-pill {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 4px;
		height: 32px;
		border-radius: var(--nv-r-pill);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font: 500 var(--nv-text-meta) / 1 inherit;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.ds-tool-btn {
		width: 32px;
	}

	.ds-fit-pill {
		padding-inline: 12px;
	}

	.ds-tool-btn:not(:disabled):active,
	.ds-fit-pill:not(:disabled):active {
		transform: scale(0.96);
	}

	.ds-fit-pill:disabled {
		opacity: 0.5;
		cursor: default;
	}

	.ds-fit-pill[data-active='true'],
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
		.ds-tool-btn:hover:not([data-active='true']),
		.ds-fit-pill:hover:not(:disabled, [data-active='true']) {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ds-tool-sep {
		width: 1px;
		height: 18px;
		flex-shrink: 0;
		margin-inline: 4px;
		background: var(--nv-border);
	}

	.ds-zoom-label {
		min-width: 40px;
		flex-shrink: 0;
		text-align: center;
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: var(--nv-text-meta);
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-2);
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

	@media (min-width: 641px) and (max-width: 1023px) {
		.ds-workspace {
			flex-direction: column;
		}

		.ds-canvas-pane {
			flex: 1 1 62%;
			min-height: 55%;
		}

		.ds-rail {
			width: 100%;
			flex: 0 0 38%;
			max-height: 410px;
			border-left: 0;
			border-top: 1px solid var(--nv-border);
		}

		.ds-rail-scroll {
			gap: 12px;
			padding: 12px 16px 24px;
		}

		.ds-frames-viewport {
			padding: 24px;
		}

		.ds-sora-identity {
			flex-direction: row;
			justify-content: flex-start;
			gap: 8px;
			padding-bottom: 0;
			text-align: left;
		}

		.ds-palette-grid {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}

		.ds-rail-footer {
			gap: 8px;
			padding: 12px 16px max(12px, env(safe-area-inset-bottom, 0px));
		}

		.ds-top-trigger {
			height: 38px;
			min-height: 38px;
		}

		.ds-device-group {
			height: 38px;
		}

		.ds-device-btn {
			min-width: 34px;
			height: 32px;
			min-height: 32px;
		}

		.ds-tool-btn,
		.ds-fit-pill {
			min-width: 38px;
			min-height: 38px;
		}
	}

	@media (max-width: 768px) {
		.ds-skeleton-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 768px), (pointer: coarse) {
		.ds-composer-input,
		.ds-pin-form :global(textarea) {
			font-size: 16px;
		}
	}

	@media (max-width: 640px) {
		.ds-rail {
			width: 100%;
			border-left: 0;
		}

		.ds-shell :global(.tb-bar) {
			padding-inline: 12px;
			gap: 8px;
		}

		.ds-shell :global(.ds-back-btn) {
			width: 44px;
			height: 44px;
			margin-inline-start: -8px;
		}

		.ds-rail-footer {
			gap: 8px;
			padding: 8px 12px max(8px, env(safe-area-inset-bottom, 0px));
		}

		.ds-choice-stack {
			gap: 8px;
		}

		.ds-choice-pills {
			display: grid;
			width: 100%;
			grid-template-columns: repeat(6, minmax(0, 1fr));
			gap: 8px;
		}

		.ds-choice-pill {
			grid-column: span 3;
			width: 100%;
			min-width: 0;
			justify-content: center;
			padding: 8px;
			gap: 4px;
			font-size: var(--nv-text-meta);
			white-space: nowrap;
		}

		.ds-choice-pills[data-step-layout='3-2'] .ds-choice-pill-dir,
		.ds-choice-pills[data-step-layout='3-1'] .ds-choice-pill-dir {
			grid-column: span 2;
		}

		.ds-choice-pills[data-step-layout='3-1'] .ds-choice-pill-action,
		.ds-choice-pills[data-step-layout='1-2'] .ds-choice-pill-full {
			grid-column: 1 / -1;
		}

		.ds-composer-inner {
			padding: 4px 4px 4px 12px;
		}

		.ds-frames-viewport {
			padding: 12px;
		}

		.ds-top-trigger {
			height: 44px;
			min-height: 44px;
			padding-inline: 8px;
			border-radius: var(--nv-r-md);
		}

		.ds-menu-item,
		.ds-palette-item,
		.ds-palette-chip,
		.ds-choice-pill,
		.ds-radio-pill,
		.ds-artboard-btn {
			min-height: 44px;
		}

		.ds-action-full {
			min-height: 44px;
		}

		.ds-embedded-bar {
			gap: 8px;
			max-height: 30dvh;
			overflow-y: auto;
			overscroll-behavior: contain;
			padding: 8px 12px max(12px, env(safe-area-inset-bottom, 0px));
		}

		.ds-mobile-switcher :global(.nv-seg[data-size='md'] .nv-seg-opt) {
			height: 44px;
			min-height: 44px;
		}

		.ds-composer-send {
			width: 44px;
			height: 44px;
		}

		.ds-toolbar {
			gap: 2px;
			padding: 4px;
		}

		.ds-tool-btn {
			width: 38px;
			height: 44px;
		}

		.ds-fit-pill {
			height: 44px;
			padding-inline: 12px;
		}

		.ds-zoom-label {
			min-width: 36px;
		}

		.ds-tool-sep {
			margin-inline: 4px;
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
			bottom: calc(76px + env(safe-area-inset-bottom, 0px));
		}
	}

	@media (max-width: 440px) {
		.ds-sub-approved {
			display: inline-flex;
		}

		.ds-sub-dir-desktop {
			display: none;
		}

		.ds-rail-scroll {
			gap: 12px;
			padding: 12px 12px 24px;
		}

		.ds-rail-footer {
			gap: 8px;
			padding: 8px 12px max(8px, env(safe-area-inset-bottom, 0px));
		}

		.ds-choice-pills {
			gap: 8px;
		}

		.ds-choice-pill {
			padding: 8px;
			gap: 4px;
		}

		.ds-top-approved-badge {
			display: none;
		}

		.ds-export-label,
		.ds-export-caret {
			display: none;
		}

		.ds-fit-text {
			display: none;
		}

		.ds-fit-pill {
			width: 38px;
			padding-inline: 0;
		}
	}

	@media (max-width: 360px) {
		.ds-palette-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.ds-choice-pills {
			gap: 4px;
		}

		.ds-choice-pill {
			padding: 8px 4px;
			gap: 4px;
			font-size: var(--nv-text-meta);
		}

		.ds-tool-btn,
		.ds-fit-pill {
			width: 38px;
		}

		.ds-zoom-label {
			display: none;
		}

		.ds-tool-sep {
			margin-inline: 2px;
		}
	}
</style>
