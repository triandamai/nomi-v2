<script lang="ts">
	import '$lib/ui/tokens.css';
	import '$lib/ui/scrim.css';
	import { tick, untrack } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import {
		AlertTriangle,
		BarChart3,
		Brain,
		Check,
		ChevronDown,
		ChevronLeft,
		ChevronRight,
		Code,
		Coins,
		Copy,
		Database,
		Download,
		Eye,
		FileCode,
		FileText,
		Folder,
		FolderKanban,
		FolderPlus,
		Globe,
		History,
		Hourglass,
		Image,
		KeyRound,
		LayoutGrid,
		ListChecks,
		Mail,
		MessageSquare,
		Network,
		Palette,
		PanelLeftClose,
		PanelLeftOpen,
		PenLine,
		Play,
		Plus,
		Presentation,
		Rocket,
		Search,
		Settings,
		Share2,
		SlidersHorizontal,
		Sparkles,
		SquareKanban,
		SquareTerminal,
		Trash2,
		Upload,
		Users,
		Wand2,
		X,
	} from '@lucide/svelte';
	import { beforeNavigate, goto, invalidate, replaceState } from '$app/navigation';
	import { page } from '$app/state';
	import { saveAbout } from '$lib/onboarding/about';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { getThemeContext, setThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/toasts';
	import { toastPlace } from '$lib/chat/toastPlace.svelte';
	import { leavesByFullLoad } from '$lib/projects/isolation';
	import { fromChat } from '$lib/projects/fromChat';
	import { terminalLines } from '$lib/projects/terminal';
	import { initials as initialsOf, whereLabel } from '$lib/projects/peers';
	import { requestMeta } from '$lib/projects/asks';
	import { ago } from '$lib/adapters/time';
	import ChatView from '$lib/chat/ChatView.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import WorkspaceModeSwitch from '$lib/ui/blocks/WorkspaceModeSwitch.svelte';
	import AppSpine from '$lib/ui/blocks/AppSpine.svelte';
	import ProfileButton from '../../ProfileButton.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import AppShell from '$lib/ui/shells/AppShell.svelte';
	import BuildConsole, { type ConsoleLine } from '$lib/ui/blocks/BuildConsole.svelte';
	import MilestoneCard from '$lib/ui/blocks/MilestoneCard.svelte';
	import PresenceStrip, {
		type PresenceMember,
		type PresenceTone,
	} from '$lib/ui/blocks/PresenceStrip.svelte';
	import CanvasPanel from '$lib/ui/blocks/CanvasPanel.svelte';
	import CanvasSaveBar from '$lib/ui/blocks/CanvasSaveBar.svelte';
	import CanvasToolbar from '$lib/ui/blocks/CanvasToolbar.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import type { CommentThread } from '$lib/canvas/comments';
	import PreviewBar, { type PreviewVersion, type PreviewViewTab } from '$lib/ui/blocks/PreviewBar.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import CanvasStage from '$lib/canvas/CanvasStage.svelte';
	import type { Attachment } from 'svelte/attachments';
	import AppPeek from '$lib/chat/build/AppPeek.svelte';
	import LineNote from '$lib/chat/build/LineNote.svelte';
	import { helpDraft } from '$lib/settings/helpDraft.svelte';
	import { awayLine } from '$lib/chat/build/whileAway';
	import SplitPane from './components/SplitPane.svelte';
	import PreviewComments from './components/PreviewComments.svelte';
	import PreviewSketch from './components/PreviewSketch.svelte';
	import PreviewStage, {
		type PreviewFollowSync,
		type PreviewStageCursor,
	} from './components/PreviewStage.svelte';
	import CodeBrowser, {
		FILE_DRAG_TYPE,
		type CodeBrowserCursor,
		type CodeLine,
	} from './components/CodeBrowser.svelte';
	import AboutYou from './components/AboutYou.svelte';
	import TurnQueueTray, {
		type TurnPublishRequest,
		type TurnQueueAsk,
	} from './components/TurnQueueTray.svelte';
	import type FilesMediaPanel from './panels/FilesMediaPanel.svelte';
	import type SkillsPanel from './panels/SkillsPanel.svelte';
	import { failedStep, type PublishData } from '$lib/projects/publishSteps';
	import LazyPanel from './panels/LazyPanel.svelte';
	import { loadPanelAhead } from './panels/load';
	import PublishShareExportDialogs from './panels/PublishShareExportDialogs.svelte';
	import ShareDialog from './components/ShareDialog.svelte';
	import PublishDialog from './components/PublishDialog.svelte';
	import VersionHistory from './components/VersionHistory.svelte';
	import { sanitizeUiError } from './panels/plainError';
	import {
		failedPublish,
		runningPublish as publishGoingOn,
		phoneTree,
		publishPill,
		settledLive,
		type PhonePill,
		type PhoneSheet,
	} from './phone';
	import { Workspace, type PaneView, type ToolSheet } from './workspace.svelte';
	import type { PageData } from './$types';
	import type { WorkspaceExtras } from './+page.server';

	type WorkspaceData = Exclude<PageData, { kind: 'presentation' } | { kind: 'video' }>;
	type MobileScreen = 'code' | 'file' | 'terminal' | 'log' | 'design';

	type Props = {
		data: Omit<WorkspaceData, 'extras' | 'modelsReady' | 'deployReady'> & {
			deployReady?: WorkspaceData['deployReady'];
			extras?: Promise<WorkspaceExtras>;
			modelsReady?: WorkspaceData['modelsReady'];
		};
		themeOverride?: 'dark' | 'light' | 'system';
	};

	let { data: rawData, themeOverride }: Props = $props();
	let streamed = $state.raw<{ project: string; extras: WorkspaceExtras } | null>(null);
	$effect(() => {
		const pending = rawData.extras;
		const project = rawData.project.id;
		if (!pending) return;
		let active = true;
		void pending.then((loaded) => {
			if (active) streamed = { project, extras: loaded };
		});
		return () => {
			active = false;
		};
	});
	const streamedExtras = $derived(rawData.extras && streamed?.project === rawData.project.id ? streamed.extras : null);
	const data = $derived<WorkspaceData>(
		(streamedExtras ? { ...rawData, ...streamedExtras } : rawData) as WorkspaceData,
	);

	const themeCtx = getThemeContext();
	let systemLight = $state(false);
	$effect(() => {
		if (typeof window === 'undefined') return;
		const mq = window.matchMedia('(prefers-color-scheme: light)');
		systemLight = mq.matches;
		const onChange = (event: MediaQueryListEvent) => (systemLight = event.matches);
		mq.addEventListener('change', onChange);
		return () => mq.removeEventListener('change', onChange);
	});
	const rawTheme = $derived(themeOverride ?? themeCtx?.theme ?? data.theme ?? 'system');
	const resolvedPropTheme = $derived<'dark' | 'light'>(
		rawTheme === 'light' || rawTheme === 'dark' ? rawTheme : systemLight ? 'light' : 'dark',
	);
	let wsRootEl = $state<HTMLDivElement>();
	let observedTheme = $state<'dark' | 'light' | null>(null);
	const theme = $derived<'dark' | 'light'>(observedTheme ?? resolvedPropTheme);
	$effect(() => {
		void resolvedPropTheme;
		observedTheme = null;
	});
	$effect(() => {
		if (typeof MutationObserver === 'undefined') return;
		const root = wsRootEl;
		const docEl = typeof document !== 'undefined' ? document.documentElement : null;
		const onMutate = (records: MutationRecord[]) => {
			for (const record of records) {
				if (record.attributeName !== 'data-theme') continue;
				const next = (record.target as HTMLElement).getAttribute('data-theme');
				if ((next === 'dark' || next === 'light') && next !== theme) {
					observedTheme = next;
				}
			}
		};
		const observer = new MutationObserver(onMutate);
		if (root) observer.observe(root, { attributes: true, attributeFilter: ['data-theme'] });
		if (docEl) observer.observe(docEl, { attributes: true, attributeFilter: ['data-theme'] });
		return () => observer.disconnect();
	});
	setThemeContext({
		get theme() {
			return theme;
		},
		changeTheme: (next) => themeCtx?.changeTheme(next),
	});

	let announcedFrom: string | null = null;
	$effect(() => {
		const came = fromChat(page.url);
		if (!came || announcedFrom === came.href) return;
		announcedFrom = came.href;
		untrack(() => {
			replaceState(came.rest, page.state);
			toasts.show({
				kind: 'info',
				title: m.project_opened_from_chat(),
				action: { label: m.project_back_to_chat(), onclick: () => void goto(came.href) },
			});
		});
	});

	const ws = new Workspace(() => data, () => rawData);
	const phoneMq = new MediaQuery('(max-width: 768px)', untrack(() => Boolean(data.phone)));
	const touch = new MediaQuery('(pointer: coarse)');
	let viewportMobile = $state(
		typeof window === 'undefined' ? untrack(() => Boolean(data.phone)) : window.innerWidth <= 768,
	);
	const isMobile = $derived(phoneMq.current || viewportMobile);
	const phone = {
		get current() {
			return isMobile;
		},
	};
	let lastPhone = untrack(() => phone.current);
	if (lastPhone) {
		ws.device = 'phone';
	}
	$effect(() => {
		ws.phone = phone.current;
		if (phone.current !== lastPhone) {
			lastPhone = phone.current;
			ws.device = phone.current ? 'phone' : 'desktop';
		}
	});

	let railOpen = $state(typeof window === 'undefined' ? true : window.innerWidth >= 1024);
	let isTablet = $state(
		typeof window !== 'undefined' && window.innerWidth <= 1023 && window.innerWidth > 768,
	);
	const onePaneUntil = $derived(ws.build ? 819 : 840);
	let isSinglePaneTablet = $state(
		typeof window !== 'undefined' && window.innerWidth <= untrack(() => onePaneUntil) && window.innerWidth > 768,
	);
	let compactPlaceholder = $state(typeof window !== 'undefined' && window.innerWidth <= 380);
	let chatWidth = $state(typeof window !== 'undefined' && window.innerWidth < 1024 ? 320 : 350);
	let chatOpen = $state(true);
	let tabletPane = $state<'leading' | 'trailing'>('leading');
	let dropping = $state(false);
	let consoleOpen = $state(false);
	let consoleClearedAt = $state(0);
	let appSwitcherOpen = $state(false);
	let splitAvailWidth = $state(0);
	let splitHandleActive = $state(false);
	let renameDraft = $state('');
	let inlinePanelEl = $state<HTMLElement>();
	let toolsSheetEl = $state<HTMLDivElement>();
	let toolsBackdropEl = $state<HTMLDivElement>();
	let toolsScrollEl = $state<HTMLDivElement>();
	let toolsSwiping = $state(false);
	let toolsDrag: { id: number; startX: number; startY: number; lastY: number; lastT: number; vel: number; active: boolean; lockY: number } | null = null;

	const topbarChatWidth = $derived(
		splitAvailWidth > 0
			? Math.round(Math.min(Math.max(270, Math.min(620, splitAvailWidth - 360)), Math.max(270, chatWidth)))
			: Math.round(Math.min(620, Math.max(270, chatWidth))),
	);

	$effect(() => {
		if (typeof window === 'undefined') return;
		const mqTablet = window.matchMedia('(max-width: 1023px)');
		const mqSinglePane = window.matchMedia(`(max-width: ${onePaneUntil}px)`);
		const mqMobile = window.matchMedia('(max-width: 768px)');
		const mqCompact = window.matchMedia('(max-width: 380px)');
		let wasNarrow: boolean | null = null;
		const sync = () => {
			const narrow = mqTablet.matches;
			const mobile = mqMobile.matches || window.innerWidth <= 768;
			viewportMobile = mobile;
			isTablet = narrow && !mobile;
			isSinglePaneTablet = mqSinglePane.matches && !mobile;
			compactPlaceholder = mqCompact.matches;
			if (narrow === wasNarrow) return;
			wasNarrow = narrow;
			if (narrow) {
				railOpen = false;
				if (chatWidth > 320) chatWidth = 320;
			} else {
				railOpen = true;
				if (chatWidth === 320) chatWidth = 350;
			}
		};
		untrack(sync);
		mqTablet.addEventListener('change', sync);
		mqSinglePane.addEventListener('change', sync);
		mqMobile.addEventListener('change', sync);
		mqCompact.addEventListener('change', sync);
		window.addEventListener('resize', sync);
		return () => {
			mqTablet.removeEventListener('change', sync);
			mqSinglePane.removeEventListener('change', sync);
			mqMobile.removeEventListener('change', sync);
			mqCompact.removeEventListener('change', sync);
			window.removeEventListener('resize', sync);
		};
	});

	let mobileSheet = $state<PhoneSheet | null>(null);
	let mobileScreen = $state<MobileScreen | null>(null);
	let openFolders = $state<string[]>([]);
	let mobileSwitchBtns = $state<HTMLButtonElement[]>([]);
	let mobileLineRange = $state<[number, number] | null>(null);
	let mobileLineAnchor = $state<number | null>(null);
	let mobileLineEls = $state<HTMLButtonElement[]>([]);
	let addingSecret = $state(false);
	let roleFor = $state<{ id: string; name: string; role: string } | null>(null);
	let removingPerson = $state<{ id: string; name: string } | null>(null);
	let removingSecret = $state<string | null>(null);
	let rollingTo = $state<{ id: string; number: number } | null>(null);

	const FROM_MOBILE_SETTINGS: PhoneSheet[] = [
		'people',
		'environment',
		'transfer',
		'delete',
		'visibility',
		'access',
		'takedown',
	];

	function plainLines(text: string): CodeLine[] {
		return text.split('\n').map((line) => (line ? [{ text: line }] : []));
	}

	const MOBILE_BUBBLES = 2;

	function peerTone(peer?: 1 | 2): PresenceTone {
		if (peer === 1) return 'teal';
		if (peer === 2) return 'orange';
		return 'plain';
	}

	function openMobileSheet(next: PhoneSheet) {
		mobileSheet = next;
		const tool =
			next === 'deployments' ||
			next === 'issues' ||
			next === 'domain' ||
			next === 'branding' ||
			next === 'seo' ||
			next === 'media' ||
			next === 'email' ||
			next === 'showcase' ||
			next === 'analytics' ||
			next === 'roadmap' ||
			next === 'personalize' ||
			next === 'skills' ||
			next === 'memory' ||
			next === 'usage' ||
			next === 'database' ||
			next === 'hosting' ||
			next === 'settings' ||
			next === 'people' ||
			next === 'environment';
		ws.sheet = tool ? (next as ToolSheet) : null;
		if (next === 'database') {
			ws.dbSource = ws.liveUrl ? 'production' : 'development';
			ws.dbTable = null;
		}
		if (next === 'transfer') {
			ws.confirmName = '';
			ws.actError = undefined;
			ws.target = null;
			void ws.findTargets('');
		}
		if (next === 'delete') {
			ws.confirmName = '';
			ws.actError = undefined;
		}
		if (next === 'environment') {
			addingSecret = false;
		}
	}

	function closeMobileSheet(kind: PhoneSheet) {
		if (mobileSheet !== kind) return;
		if (FROM_MOBILE_SETTINGS.includes(kind)) {
			openMobileSheet('settings');
			return;
		}
		if (kind === 'invite') {
			openMobileSheet('people');
			return;
		}
		mobileSheet = null;
		ws.sheet = null;
	}

	function shutMobileSheet() {
		mobileSheet = null;
		ws.sheet = null;
	}

	async function toMobileChat(focus = false) {
		ws.workspaceView = 'chat';
		mobileScreen = null;
		if (!focus) return;
		await tick();
		document.querySelector<HTMLTextAreaElement>('textarea[aria-label="Message"]')?.focus();
	}

	function openMobileFile(path: string) {
		ws.openFile(path);
		ws.phoneFile = true;
		mobileLineRange = null;
		mobileLineAnchor = null;
		mobileScreen = 'file';
	}

	function resetToolsSheetTransform() {
		toolsSwiping = false;
		toolsDrag = null;
		if (toolsSheetEl) {
			toolsSheetEl.style.transform = '';
			toolsSheetEl.style.transition = '';
		}
		if (toolsBackdropEl) {
			toolsBackdropEl.style.opacity = '';
			toolsBackdropEl.style.transition = '';
		}
	}

	function onToolsSheetPointerDown(event: PointerEvent) {
		if (!toolsSheetEl || event.button !== 0) return;
		const target = event.target as HTMLElement | null;
		if (target?.closest('button, a, input, select, textarea')) return;
		const inHeader = Boolean(target?.closest('.ws-m-sheet-grab, .ws-m-sheet-head'));
		if (!inHeader && (toolsScrollEl?.scrollTop ?? 0) > 1) return;
		toolsDrag = {
			id: event.pointerId,
			startX: event.clientX,
			startY: event.clientY,
			lastY: event.clientY,
			lastT: performance.now(),
			vel: 0,
			active: false,
			lockY: 0,
		};
		const onMove = (ev: PointerEvent) => {
			if (!toolsDrag || ev.pointerId !== toolsDrag.id || !toolsSheetEl) return;
			const dx = ev.clientX - toolsDrag.startX;
			const rawDy = ev.clientY - toolsDrag.startY;
			if (!toolsDrag.active) {
				if (Math.hypot(dx, rawDy) < 6) return;
				if (Math.abs(dx) > Math.abs(rawDy) * 1.15) {
					cleanup();
					return;
				}
				if (rawDy < 0 && toolsScrollEl && toolsScrollEl.scrollHeight > toolsScrollEl.clientHeight + 2) {
					cleanup();
					return;
				}
				toolsDrag.active = true;
				toolsDrag.lockY = rawDy;
				toolsSwiping = true;
				toolsSheetEl.style.transition = 'none';
				if (toolsBackdropEl) toolsBackdropEl.style.transition = 'none';
			}
			const now = performance.now();
			const dt = Math.max(1, now - toolsDrag.lastT);
			toolsDrag.vel = (ev.clientY - toolsDrag.lastY) / dt;
			toolsDrag.lastY = ev.clientY;
			toolsDrag.lastT = now;
			const dy = rawDy - toolsDrag.lockY;
			const offset = dy >= 0 ? dy : -Math.min(18, Math.abs(dy) * 0.14);
			toolsSheetEl.style.transform = `translateY(${offset}px)`;
			if (toolsBackdropEl) {
				const h = Math.max(240, toolsSheetEl.offsetHeight);
				toolsBackdropEl.style.opacity = String(Math.max(0.15, 1 - Math.max(0, offset) / h));
			}
		};
		const cleanup = () => {
			window.removeEventListener('pointermove', onMove);
			window.removeEventListener('pointerup', onEnd);
			window.removeEventListener('pointercancel', onEnd);
		};
		const onEnd = (ev: PointerEvent) => {
			if (!toolsDrag || ev.pointerId !== toolsDrag.id) return;
			cleanup();
			const active = toolsDrag.active;
			const vel = toolsDrag.vel;
			const dy = ev.clientY - toolsDrag.startY - toolsDrag.lockY;
			toolsDrag = null;
			if (!active || !toolsSheetEl) {
				resetToolsSheetTransform();
				return;
			}
			const h = Math.max(240, toolsSheetEl.offsetHeight);
			const shouldDismiss = dy > h * 0.35 || vel > 0.45;
			if (shouldDismiss) {
				resetToolsSheetTransform();
				closeMobileSheet('tools');
				return;
			}
			toolsSwiping = false;
			toolsSheetEl.style.transition = '';
			toolsSheetEl.style.transform = 'translateY(0)';
			if (toolsBackdropEl) {
				toolsBackdropEl.style.transition = '';
				toolsBackdropEl.style.opacity = '';
			}
		};
		window.addEventListener('pointermove', onMove);
		window.addEventListener('pointerup', onEnd);
		window.addEventListener('pointercancel', onEnd);
	}

	$effect(() => {
		if (!phone.current || mobileScreen !== 'file') ws.phoneFile = false;
	});

	$effect(() => {
		if (!phone.current) return;
		const where = ws.followedView;
		if (!where) return;
		untrack(() => {
			if (where === 'code' && ws.followedPath) {
				ws.phoneFile = true;
				mobileScreen = 'file';
			} else if (where === 'terminal' && ws.sandboxOn) {
				mobileScreen = 'terminal';
			} else if (where === 'design') {
				mobileScreen = 'design';
			} else {
				mobileScreen = null;
				ws.workspaceView = 'pane';
			}
		});
	});

	$effect(() => {
		if (!phone.current) return;
		ws.view =
			mobileScreen === 'code' || mobileScreen === 'file'
				? 'code'
				: mobileScreen === 'terminal'
					? 'terminal'
					: mobileScreen === 'design'
						? 'design'
						: 'preview';
	});

	$effect(() => {
		const asked = ws.opened;
		if (!asked) return;
		ws.opened = null;
		untrack(() => {
			if (phone.current) {
				if (asked.open === 'settings') openMobileSheet('settings');
				else if (asked.open === 'export') {
					shutMobileSheet();
					void ws.openExport();
				} else if (asked.open === 'share' && ws.canShare) {
					shutMobileSheet();
					ws.share();
				} else if (asked.open === 'takedown' && ws.liveUrl) {
					openMobileSheet('takedown');
				} else if (asked.open === 'code') {
					if (asked.file && ws.project.files.some((one) => one.path === asked.file)) {
						openMobileFile(asked.file);
					} else {
						mobileScreen = 'code';
					}
				} else if (asked.open === 'design') {
					mobileScreen = 'design';
				}
			} else {
				if (asked.open === 'settings') ws.sheet = 'settings';
				else if (asked.open === 'export') void ws.openExport();
				else if (asked.open === 'share' && ws.canShare) ws.share();
				else if (asked.open === 'takedown' && ws.liveUrl) {
					ws.sheet = 'settings';
					ws.openDialog('takedown');
				} else if (asked.open === 'code') {
					ws.view = 'code';
					if (asked.file && ws.project.files.some((one) => one.path === asked.file)) {
						ws.openFile(asked.file);
					}
				} else if (asked.open === 'design') {
					ws.view = 'design';
				}
			}
		});
	});

	$effect(() => {
		if (!phone.current && ws.sheet) {
			void tick().then(() => inlinePanelEl?.focus());
		}
	});

	let toolsReturnFocus: HTMLElement | null = null;
	$effect(() => {
		if (mobileSheet !== 'tools') return;
		toolsReturnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		void tick().then(() => toolsSheetEl?.focus());
		return () => {
			const prev = toolsReturnFocus;
			toolsReturnFocus = null;
			if (prev && prev.isConnected) prev.focus();
		};
	});

	function handleToolsSheetKeyDown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			shutMobileSheet();
			return;
		}
		if (event.key !== 'Tab' || !toolsSheetEl) return;
		const focusables = Array.from(
			toolsSheetEl.querySelectorAll<HTMLElement>(
				'button:not(:disabled), a[href], input:not(:disabled), [tabindex]:not([tabindex="-1"])',
			),
		);
		if (focusables.length === 0) return;
		const first = focusables[0];
		const last = focusables[focusables.length - 1];
		if (event.shiftKey && (document.activeElement === first || document.activeElement === toolsSheetEl)) {
			event.preventDefault();
			last.focus();
		} else if (!event.shiftKey && document.activeElement === last) {
			event.preventDefault();
			first.focus();
		}
	}

	let wentLive = $state<string | null>(null);
	let previousDeploy = untrack(() => ws.deploy);
	$effect(() => {
		const now = ws.deploy;
		const live = settledLive(previousDeploy, now);
		if (live) wentLive = live;
		previousDeploy = now;
	});

	const liveCard = $derived(
		ws.deploy?.publishes.find((one) => one.id === wentLive && one.is_live) ?? null,
	);
	const failure = $derived(ws.deploy ? failedPublish(ws.deploy, ws.time.timeZone) : null);
	const runningPublish = $derived(
		publishGoingOn(ws.deploy, ws.nextNumber, ws.button.state === 'publishing' ? ws.button.elapsed : ''),
	);

	const publishData = $derived<PublishData>(ws.project.backend === 'relay' ? 'relay' : ws.deploy?.database === 'postgres' ? 'own' : 'none');

	const workspaceRole = $derived<'admin' | 'member' | 'viewer' | null>(
		ws.role === 'admin' || ws.role === 'member' || ws.role === 'viewer' ? ws.role : null,
	);
	const kodaMood = $derived<'thinking' | 'happy' | 'idle'>(
		ws.button.state === 'publishing' || ws.project.status === 'building'
			? 'thinking'
			: ws.liveUrl
				? 'happy'
				: 'idle',
	);

	const appVersionLabel = $derived(`v${ws.liveNumber ?? ws.project.version}`);

	const peopleCount = $derived(
		ws.people?.people.filter((one) => one.project_role || one.is_owner).length ?? 0,
	);
	const toolNames = $derived<Record<ToolSheet, string>>({
		branding: m.workspace_branding(),
		seo: m.workspace_seo(),
		media: m.tool_media(),
		email: m.tool_email(),
		domain: m.workspace_domain(),
		showcase: m.tool_showcase(),
		analytics: m.tool_analytics(),
		roadmap: m.ws_tool_roadmap(),
		personalize: m.ws_tool_personalize(),
		skills: m.ws_tool_skills(),
		memory: m.ws_tool_memory(),
		database: m.workspace_database(),
		hosting: m.workspace_hosting(),
		deployments: m.workspace_deployments(),
		issues: m.workspace_issues(),
		environment: 'Secrets',
		people: 'Team & Access',
		usage: m.workspace_usage(),
		settings: `App ${m.project_settings()}`,
	});
	const railAppTools = $derived([
		{ id: 'branding' as ToolSheet, label: toolNames.branding, icon: Sparkles, count: 0 },
		{ id: 'seo' as ToolSheet, label: toolNames.seo, icon: Search, count: 0 },
		{ id: 'media' as ToolSheet, label: toolNames.media, icon: Image, count: 0 },
		{ id: 'email' as ToolSheet, label: toolNames.email, icon: Mail, count: 0 },
		...(data.address
			? [{ id: 'domain' as ToolSheet, label: toolNames.domain, icon: Globe, count: 0 }]
			: []),
		{ id: 'showcase' as ToolSheet, label: toolNames.showcase, icon: Presentation, count: 0 },
		{ id: 'analytics' as ToolSheet, label: toolNames.analytics, icon: BarChart3, count: 0 },
	]);
	const railCrewTools = $derived([
		{ id: 'roadmap' as ToolSheet, label: toolNames.roadmap, icon: ListChecks, count: 0 },
		{ id: 'personalize' as ToolSheet, label: toolNames.personalize, icon: SlidersHorizontal, count: 0 },
		{ id: 'skills' as ToolSheet, label: toolNames.skills, icon: Wand2, count: 0 },
		{ id: 'memory' as ToolSheet, label: toolNames.memory, icon: Brain, count: 0 },
	]);
	const railAdvancedTools = $derived([
		...(data.database
			? [{ id: 'database' as ToolSheet, label: toolNames.database, icon: Database, count: 0 }]
			: []),
		{ id: 'hosting' as ToolSheet, label: toolNames.hosting, icon: Network, count: 0 },
		{ id: 'deployments' as ToolSheet, label: toolNames.deployments, icon: History, count: ws.rows.length },
		{ id: 'issues' as ToolSheet, label: toolNames.issues, icon: SquareKanban, count: 0 },
		...(ws.secrets
			? [
					{
						id: 'environment' as ToolSheet,
						label: toolNames.environment,
						icon: KeyRound,
						count: ws.secrets.secrets.length,
					},
				]
			: []),
		...(ws.people
			? [{ id: 'people' as ToolSheet, label: toolNames.people, icon: Users, count: peopleCount }]
			: []),
		{ id: 'usage' as ToolSheet, label: toolNames.usage, icon: Coins, count: 0 },
		{ id: 'settings' as ToolSheet, label: toolNames.settings, icon: Settings, count: 0 },
	]);

	const railBuildViews = $derived([
		{ id: 'preview' as PaneView, label: m.workspace_preview(), icon: Eye },
		{ id: 'code' as PaneView, label: m.workspace_code(), icon: Code },
		{ id: 'design' as PaneView, label: m.workspace_design(), icon: Palette },
	]);

	const previewBarTab = $derived<PreviewViewTab>(
		ws.view === 'code' ? 'code' : ws.view === 'design' ? 'design' : 'preview',
	);

	const previewBarVersions = $derived<PreviewVersion[]>(
		ws.rows.slice(0, 6).map((row) => ({
			id: row.id,
			label: row.number,
			summary: row.title,
			time: row.meta,
			current: row.state === 'live',
		})),
	);

	const mobileStageLabel = $derived(
		mobileScreen === 'code' || mobileScreen === 'file'
			? m.workspace_code()
			: mobileScreen === 'design'
				? m.workspace_design()
				: mobileScreen === 'terminal'
					? m.workspace_terminal()
					: m.ws_preview(),
	);

	const hasConsole = (view: PaneView) => view === 'preview' || view === 'code';

	function selectStageView(next: PaneView) {
		ws.sheet = null;
		ws.view = next;
		if (!hasConsole(next)) consoleOpen = false;
		chatOpen = true;
		tabletPane = 'trailing';
		if (isTablet) railOpen = false;
	}

	function selectRailTool(id: ToolSheet) {
		const next = ws.sheet === id ? null : id;
		ws.sheet = next;
		chatOpen = next === null;
		tabletPane = 'trailing';
		if (isTablet) railOpen = false;
	}

	function toggleConsoleFromRail() {
		if (ws.sheet || !hasConsole(ws.view)) {
			ws.sheet = null;
			if (!hasConsole(ws.view)) ws.view = 'code';
			chatOpen = true;
			consoleOpen = true;
		} else {
			consoleOpen = !consoleOpen;
		}
		tabletPane = 'trailing';
		if (isTablet) railOpen = false;
	}

	const selfPresenceName = $derived(
		ws.myName.trim().toLowerCase() === m.workspace_you().trim().toLowerCase()
			? ws.myName.trim() || m.workspace_you()
			: m.presence_you({ name: ws.myName }),
	);

	const presenceMembers = $derived<PresenceMember[]>([
		...ws.peers.map((person) => ({
			id: person.user_id,
			name: person.name,
			initials: person.initials,
			where: whereLabel(person.view, person.path, ws.where),
			tone: peerTone(person.peer),
			online: true,
		})),
		{
			id: ws.me ?? 'self',
			name: selfPresenceName,
			initials: ws.faces[0] ?? ws.initials,
			where: whereLabel(ws.view, ws.view === 'code' ? ws.codePath : null, ws.where),
			tone: 'plain',
			online: true,
			self: true,
		},
	]);

	const presenceBannerMembers = $derived<PresenceMember[]>(
		ws.followed
			? [
					{
						id: ws.followed.user_id,
						name: `${ws.followed.name} · ${whereLabel(ws.followed.view, ws.followed.path, ws.where)}`,
						initials: ws.followed.initials,
						tone: peerTone(ws.followed.peer),
						online: true,
					},
				]
			: [],
	);

	const presenceAriaLabel = $derived(
		m.presence_open({ names: ws.peers.map((person) => person.name).join(', ') }),
	);

	const stageCursors = $derived<(PreviewStageCursor & CodeBrowserCursor)[]>(
		ws.pointers.map((pointer) => ({
			id: pointer.user_id,
			name: pointer.name,
			x: Math.round(pointer.x * 1000) / 10,
			y: Math.round(pointer.y * 1000) / 10,
			unit: 'percent',
			tone: pointer.peer === 2 ? 'orange' : 'teal',
			active: true,
		})),
	);

	const previewFollowSync = $derived<PreviewFollowSync | null>(
		ws.followedPreviewFocus
			? {
					scrollX: ws.followedPreviewFocus.scroll_x,
					scrollY: ws.followedPreviewFocus.scroll_y,
					path: ws.followedPreviewFocus.preview_path,
					device: ws.followedPreviewFocus.device,
				}
			: null,
	);

	const consoleRawLines = $derived<ConsoleLine[]>(
		terminalLines(ws.runtime?.log ?? '')
			.filter((entry) => entry.kind !== 'blank')
			.map((entry) => ({
				time: new Intl.DateTimeFormat('en-GB', {
					timeZone: ws.time.timeZone,
					hour: '2-digit',
					minute: '2-digit',
					second: '2-digit',
					hour12: false,
				}).format(ws.now),
				level:
					entry.kind === 'error' || entry.kind === 'fail'
						? 'err'
						: entry.kind === 'warn'
							? 'warn'
							: entry.kind === 'ok'
								? 'ok'
								: 'info',
				text: entry.text ?? '',
			})),
	);
	const consoleLines = $derived(consoleRawLines.slice(consoleClearedAt));
	const consoleErrorCount = $derived(consoleLines.filter((line) => line.level === 'err').length);

	let aboutYou = $state.raw(untrack(() => data.askLater));
	$effect(() => {
		const asked = data.askLater;
		if (asked) untrack(() => (aboutYou ??= asked));
	});

	let whileAway = $state(untrack(() => (ws.build ? awayLine(data.messages, data.project.away_since) : null)));
	$effect(() => {
		if (ws.asks.length > 0) whileAway = null;
	});

	const trayAsks = $derived<TurnQueueAsk[]>(
		ws.line.map((ask, index) => ({
			id: ws.shownAsks[index]?.id ?? `ask-${index}`,
			text: ask.text,
			who: {
				name: ask.who.name,
				initials: ask.who.initials,
				tone: peerTone(ask.who.peer),
			},
			state: ask.state,
			meta: ask.meta,
		})),
	);

	const trayRequests = $derived<TurnPublishRequest[]>(
		ws.theirs.map((row) => ({
			id: row.id,
			requestedByName: row.requested_by_name,
			meta: requestMeta(row, ws.deploy?.unpublished_changes ?? null, ws.time.timeZone),
			note: row.note,
			filesCount: ws.deploy?.unpublished_changes ?? null,
			environment: row.environment,
			status: row.status,
		})),
	);

	const codeMeta = $derived(
		ws.codePath
			? ws.codeBinary
				? m.code_binary()
				: ws.codeText === null
					? m.code_reading()
					: ws.codeText.split('\n').length === 1
						? m.code_meta_one()
						: m.code_meta({ count: ws.codeText.split('\n').length })
			: '',
	);

	const FILLS_THE_PAGE = new Set<ToolSheet>(['database', 'memory', 'roadmap']);
	let mediaPanel = $state<FilesMediaPanel>();
	let skillsPanel = $state<SkillsPanel>();
	const audited = $derived(Boolean(ws.seoAudit?.latest) || ws.seoAuditRunning);
	const hasMedia = $derived(Boolean(ws.mediaList?.items.length) || ws.mediaUploading);
	const hasSkills = $derived(Boolean(ws.skillsData?.skills.length));

	const mobileTab = $derived<'chat' | 'preview'>(ws.workspaceView === 'chat' ? 'chat' : 'preview');
	const mobileKind = $derived(ws.site ? m.pb_kind_site() : m.pb_kind_app());
	const mobileStatusLine = $derived(
		ws.liveUrl && ws.liveNumber ? m.pb_live_deploy({ number: ws.liveNumber }) : ws.status.label,
	);
	const mobileChanges = $derived(ws.button.state === 'ready' ? ws.button.count : 0);
	const ownDomain = $derived(
		ws.ownDomains.find((one) => one.primary) ?? ws.ownDomains[0] ?? null,
	);
	const mobileTreeRows = $derived(phoneTree(ws.tree, openFolders));
	const mobileFileLines = $derived(
		ws.codeText === null ? [] : (ws.codeLines ?? plainLines(ws.codeText)),
	);
	const mobileLineRangeLabel = $derived(
		mobileLineRange
			? mobileLineRange[0] === mobileLineRange[1]
				? String(mobileLineRange[0])
				: `${mobileLineRange[0]}–${mobileLineRange[1]}`
			: '',
	);
	const mobilePill = $derived<PhonePill>(
		ws.deploy
			? publishPill(ws.button, ws.role, Boolean(ws.mine), {
					onpublish: () => (ws.confirming = true),
					onask: () => void ws.askPublish(),
					onopen: () => (ws.mineOpen = true),
					asking: ws.asking,
				})
			: { kind: 'loading' },
	);
	const mobileToastEntries = $derived<ToastEntry[]>(
		toasts.items.map((item) => ({
			id: item.id,
			title: item.title,
			detail: item.detail,
			tone: item.kind === 'error' ? 'danger' : item.kind === 'info' ? 'info' : 'ok',
			action: item.action,
		})),
	);

	function isToolActive(id: ToolSheet): boolean {
		return ws.sheet === id;
	}

	function closeDesktopSheet() {
		ws.sheet = null;
		chatOpen = true;
	}

	function startInlineRename() {
		renameDraft = ws.project.name;
		ws.projectRenaming = true;
	}

	function submitInlineRename(event: SubmitEvent) {
		event.preventDefault();
		ws.projectRenaming = false;
		void ws.renameFromBar(renameDraft);
	}

	async function reloadPreview() {
		if (ws.stacked) return ws.frames.reload();
		if (!ws.sandboxOn && !ws.liveUrl) await invalidate('app:workspace-project');
		ws.reloads += 1;
	}

	let mobileToolsOpen = $state(false);
	let mobilePencil = $state<HTMLButtonElement | null>(null);
	const mobileFloating = $derived(Boolean(ws.frame) && !mobileToolsOpen && ws.canvas.edit.count === 0);

	async function closeMobileTools() {
		mobileToolsOpen = false;
		await tick();
		mobilePencil?.focus({ preventScroll: true });
	}

	function askFromPreview() {
		mobileToolsOpen = false;
		void toMobileChat(true);
	}

	const hasPeek = $derived(Boolean(ws.build && (ws.frame || (ws.liveStage?.note === 'asleep' && ws.picture))));
	const peekNote = $derived(ws.liveStage?.note === 'starter' ? m.preview_starter() : ws.liveStage?.note === 'updating' ? m.peek_updating() : undefined);
	let peekAt = $state<{ x: number; y: number; scale: number; height: number } | null>(null);

	const followPeek: Attachment<HTMLElement> = (slot) => {
		const place = () => {
			const at = slot.getBoundingClientRect();
			if (!wsRootEl || at.width === 0) return void (peekAt = null);
			const root = wsRootEl.getBoundingClientRect();
			const scale = at.width / root.width;
			peekAt = { x: at.left - root.left, y: at.top - root.top, scale, height: at.height / scale };
		};
		const sizes = new ResizeObserver(place);
		for (const element of [slot, slot.closest('[data-chat-dock]'), slot.closest('.ws-m-chat-pane')]) if (element) sizes.observe(element);
		return () => {
			sizes.disconnect();
			peekAt = null;
		};
	};

	$effect(() => {
		const commenting = ws.canvas.mode === 'comment';
		untrack(commenting ? ws.openComments : ws.closeComments);
	});

	$effect(() => {
		if (ws.view !== 'preview' || ws.sheet || !ws.frame) untrack(() => ws.canvas.use('browse'));
	});

	const pickedLine = $derived.by(() => {
		const count = ws.canvas.about.length;
		return count === 0 ? m.canvas_select_hint() : count === 1 ? m.canvas_picked_one() : m.canvas_picked_many({ count });
	});

	function askAboutPicked() {
		ws.canvas.use('browse');
		backToChat();
	}

	function askAboutChosen() {
		ws.canvas.discuss();
		backToChat();
	}

	let leaving = $state<URL | null>(null);
	let isLeaving = false;

	beforeNavigate((navigation) => {
		if (navigation.to?.url.pathname === page.url.pathname) return;
		if (isLeaving || ws.canvas.edit.count === 0) {
			leavesByFullLoad(navigation, page.url.pathname);
			return;
		}
		navigation.cancel();
		if (!navigation.willUnload) leaving = navigation.to?.url ?? null;
	});

	function leave() {
		if (!leaving) return;
		isLeaving = true;
		void goto(leaving);
	}

	function backToChat() {
		mobileToolsOpen = false;
		if (phone.current) void toMobileChat(true);
	}

	function sendDrawing(file: File) {
		ws.sendDrawingToKoda(file);
		backToChat();
	}

	function askAboutComment(thread: CommentThread) {
		ws.sendCommentToKoda(thread);
		backToChat();
	}

	function handlePreviewPointerTrack(coords: { rx: number; ry: number }) {
		if (ws.view === 'preview' && ws.device === 'phone') return;
		ws.live?.point(ws.view, coords.rx, coords.ry);
		if (ws.view === 'preview' && ws.device === 'desktop') {
			ws.previewFocus = { ...ws.previewFocus, rx: coords.rx, ry: coords.ry };
			ws.publishFocus(false);
		}
	}

	function handleWindowKeyDown(event: KeyboardEvent) {
		if (event.key !== 'Escape') return;
		if (phone.current) {
			if (mobileSheet === 'tools') {
				event.preventDefault();
				shutMobileSheet();
			}
			return;
		}
		if (appSwitcherOpen) return;
		if (isTablet && railOpen) {
			event.preventDefault();
			railOpen = false;
			return;
		}
		if (
			!ws.sheet ||
			ws.dialog ||
			ws.removingDomain ||
			ws.confirming ||
			ws.sharing ||
			ws.sharingToTry ||
			ws.versionsOpen ||
			ws.exporting ||
			ws.pushing ||
			ws.mineOpen
		) {
			return;
		}
		event.preventDefault();
		closeDesktopSheet();
	}

	function handleMobileSwitchKeyDown(event: KeyboardEvent) {
		if (!['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return;
		event.preventDefault();
		const next = mobileTab === 'chat' ? 'preview' : 'chat';
		ws.workspaceView = next === 'chat' ? 'chat' : 'pane';
		mobileSwitchBtns[next === 'chat' ? 0 : 1]?.focus();
	}

	function mobileLineSelected(line: number): boolean {
		return Boolean(mobileLineRange && line >= mobileLineRange[0] && line <= mobileLineRange[1]);
	}

	function pickMobileLine(line: number, extend: boolean) {
		if (extend && mobileLineAnchor !== null) {
			mobileLineRange = [Math.min(mobileLineAnchor, line), Math.max(mobileLineAnchor, line)];
		} else {
			mobileLineAnchor = line;
			mobileLineRange = [line, line];
		}
		ws.reportCodeLine(line);
	}

	function handleMobileLineKeyDown(event: KeyboardEvent, line: number) {
		if (event.key === 'Escape' && mobileLineRange) {
			event.preventDefault();
			mobileLineRange = null;
			mobileLineAnchor = null;
			return;
		}
		const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
		if (!step) return;
		const next = Math.min(mobileFileLines.length, Math.max(1, line + step));
		event.preventDefault();
		if (event.shiftKey) {
			if (mobileLineAnchor === null) mobileLineAnchor = line;
			mobileLineRange = [Math.min(mobileLineAnchor, next), Math.max(mobileLineAnchor, next)];
			ws.reportCodeLine(next);
		}
		mobileLineEls[next - 1]?.focus();
	}

	function inviteDays(until: string | null): number {
		return until ? Math.max(1, Math.round((Date.parse(until) - Date.now()) / 86_400_000)) : 7;
	}

	async function sendMobileInvite() {
		const email = ws.inviteEmail.trim();
		if (!email) return;
		if (await ws.peopleAct('invite', { email, role: ws.inviteRole }, m.people_invited({ email }))) {
			openMobileSheet('people');
		}
	}

	function fixPublishFailure(item: NonNullable<typeof failure>) {
		ws.quote = {
			file: m.pb_log_title(),
			range: item.number > 0 ? m.projects_deploy({ number: item.number }) : ws.project.name,
			snippet: item.message,
			text: m.sandbox_fix_text({ error: item.message }),
		};
		if (phone.current) {
			void toMobileChat(true);
		} else {
			ws.sheet = null;
			ws.workspaceView = 'chat';
			void tick().then(() => {
				document.querySelector<HTMLTextAreaElement>('textarea[aria-label="Message"]')?.focus();
			});
		}
	}

	$effect(() => {
		if (!phone.current && ws.followed) {
			tabletPane = 'trailing';
		}
	});

	function reviewInPreview() {
		ws.review();
		if (!phone.current) tabletPane = 'trailing';
	}

	function followPeer(userId: string) {
		ws.following = userId;
		if (phone.current) shutMobileSheet();
		else tabletPane = 'trailing';
	}
</script>

{#snippet pageActs(sheet: ToolSheet)}
	{#if ws.canEditSeo}
		{#if sheet === 'seo' && audited}
			<Button variant="primary" size="sm" loading={ws.seoAuditRunning} onclick={() => void ws.runSeoAudit()}>
				<Icon icon={Play} size={14} />
				{ws.seoAuditRunning ? m.seo_audit_running() : m.seo_audit_run()}
			</Button>
		{:else if sheet === 'media'}
			<Button variant="secondary" size="sm" onclick={() => mediaPanel?.newFolder()}>
				<Icon icon={FolderPlus} size={14} />
				{m.media_new_folder()}
			</Button>
			{#if hasMedia}
				<Button variant="primary" size="sm" loading={ws.mediaUploading} onclick={() => mediaPanel?.pickFiles()}>
					<Icon icon={Upload} size={14} />
					{ws.mediaUploading ? m.media_uploading() : m.media_upload()}
				</Button>
			{/if}
		{:else if sheet === 'skills' && hasSkills}
			<Button variant="primary" size="sm" onclick={() => skillsPanel?.openCreate()}>
				<Icon icon={Plus} size={14} />
				{m.skills_add()}
			</Button>
		{/if}
	{/if}
{/snippet}

<svelte:window onkeydown={handleWindowKeyDown} onbeforeunload={(event) => ws.canvas.edit.count > 0 && event.preventDefault()} />
<svelte:head><title>{ws.project.name} · {m.app_name()}</title></svelte:head>

{#snippet onTheApp()}
	{#if ws.canvas.mode === 'draw'}
		<PreviewSketch projectId={ws.project.id} page={ws.currentPreviewPath} viewport={ws.device === 'phone' ? 'mobile' : 'desktop'} onsend={sendDrawing} />
	{:else if ws.canvas.mode === 'comment'}
		<PreviewComments
			comments={ws.comments}
			page={ws.currentPreviewPath}
			placing
			catchClicks={ws.canvas.pointing !== 'ready'}
			loading={ws.commentsLoading}
			error={ws.commentsError}
			pin={ws.pin}
			selected={ws.selectedCommentId}
			onselect={(id) => (ws.selectedCommentId = id)}
			onpin={ws.placePin}
			oncreate={ws.createComment}
			onstatus={ws.updateCommentStatus}
			ondelete={ws.deleteComment}
			onask={askAboutComment}
			onretry={() => void ws.loadComments()}
		/>
	{/if}
{/snippet}

{#snippet editPanel()}
	<CanvasPanel editing={ws.canvas.edit} phone={phone.current} onask={askAboutChosen} onclose={() => ws.canvas.use('browse')} />
{/snippet}

{#snippet canvasBar()}
	{#if ws.canvas.edit.count > 0}
		<CanvasSaveBar editing={ws.canvas.edit} onsave={() => void ws.canvas.edit.save()} />
	{:else}
		<CanvasToolbar mode={ws.canvas.mode} pointing={ws.canvas.pointing} comments={ws.openCommentsCount} tools={ws.canvasTools} onmode={ws.canvas.use} />
	{/if}
{/snippet}

<ConfirmDialog
	open={leaving !== null}
	title={m.canvas_leave_title()}
	body={ws.canvas.edit.count === 1 ? m.canvas_leave_one() : m.canvas_leave_many({ count: ws.canvas.edit.count })}
	confirm={m.canvas_leave()}
	cancel={m.canvas_stay()}
	danger
	onconfirm={leave}
	onclose={() => (leaving = null)}
/>

{#snippet peek()}
	{#if hasPeek}<AppPeek note={peekNote} place={followPeek} onopen={() => (ws.workspaceView = 'pane')} />{/if}
{/snippet}

{#snippet together()}
	{#if whileAway}
		<div class="ws-away"><LineNote text={whileAway} /></div>
	{/if}
	{#if aboutYou && !ws.viewer}
		<div class="ws-about" hidden={ws.asks.length > 0}>
			<AboutYou known={aboutYou} save={saveAbout} onclose={() => (aboutYou = null)} />
		</div>
	{/if}
	{#if liveCard || failure || trayRequests.length > 0 || trayAsks.length > (ws.build ? 0 : 1)}
		<div class="ws-together">
			{#if liveCard && ws.liveUrl}
				<MilestoneCard
					version={`#${liveCard.version}`}
					title={m.pb_live_summary()}
					time={new Intl.DateTimeFormat('en-GB', {
						timeZone: ws.time.timeZone,
						hour: '2-digit',
						minute: '2-digit',
						hour12: false,
					}).format(new Date(liveCard.finished_at ?? liveCard.created_at))}
					duration={m.deploy_state_live()}
					status="live"
					historyLabel={m.workspace_share()}
					onHistory={() => (ws.sharing = true)}
				/>
			{/if}

			{#if failure}
				{@const failMeta = [
					failure.number > 0 ? m.projects_deploy({ number: failure.number }) : null,
					m.pb_failed_step({ step: failedStep(failure.step) }),
					failure.elapsed,
				]
					.filter(Boolean)
					.join(' · ')}
				<div class="ws-fail-wrap">
					<p class="ws-fail-lead">
						{failure.live
							? m.pb_failed_said_live({ step: failedStep(failure.step), number: failure.live })
							: m.pb_failed_first({ step: failedStep(failure.step) })}
					</p>
					<div class="ws-fail-card" role="alert">
						<div class="ws-fail-body">
							<div class="ws-fail-head">
								<span class="ws-fail-ic" aria-hidden="true">
									<Icon icon={AlertTriangle} size={15} />
								</span>
								<strong class="ws-fail-title">{m.pb_build_failed()}</strong>
								<Badge tone="danger">{failedStep(failure.step)}</Badge>
							</div>
							{#if failure.message}
								<p class="ws-fail-reason">{sanitizeUiError(failure.message, m.deploy_failed_body())}</p>
							{/if}
							{#if failMeta}
								<span class="ws-fail-meta">{failMeta}</span>
							{/if}
						</div>
						<div class="ws-fail-foot">
							<Button
								variant="secondary"
								size="sm"
								onclick={() => {
									if (phone.current) mobileScreen = 'log';
									else ws.sheet = 'deployments';
								}}
							>
								<span>{m.pb_view_log()}</span>
							</Button>
							<Button variant="primary" size="sm" onclick={() => fixPublishFailure(failure)}>
								<span>{m.pb_fix_it()}</span>
							</Button>
						</div>
					</div>
				</div>
			{/if}

			<TurnQueueTray
				asks={trayAsks}
				movableIndex={ws.movable}
				minQueueVisible={ws.build ? 1 : 2}
				role={workspaceRole}
				requests={trayRequests}
				myRequest={null}
				canAskPublish={false}
				answeringId={ws.answering}
				collapsibleMobile={false}
				onFirst={(index) => void ws.letFirst(index)}
				onNow={ws.build && !ws.viewer ? (index) => void ws.letFirst(index) : undefined}
				onRemove={ws.viewer ? undefined : (index) => void ws.removeAsk(ws.shownAsks[index])}
				onApprove={(id) => {
					const row = ws.theirs.find((one) => one.id === id);
					if (row) void ws.answerRequest(row, 'approve');
				}}
				onDecline={(id) => {
					const row = ws.theirs.find((one) => one.id === id);
					if (row) void ws.answerRequest(row, 'decline');
				}}
				onReview={reviewInPreview}
			/>
		</div>
	{/if}
{/snippet}

<div
	bind:this={wsRootEl}
	class="ws-root"
	data-nv-root
	data-theme={theme}
	data-mobile={phone.current ? 'true' : undefined}
	data-mobile-pane={phone.current ? (mobileTab === 'chat' ? 'chat' : 'stage') : undefined}
>
	{#if phone.current}
		<div class="contents" style:--nv-toast-bottom={toastPlace.bottom === null ? undefined : `${toastPlace.bottom}px`}>
			<Toast items={mobileToastEntries} dismissLabel={m.toast_dismiss()} onDismiss={(id) => toasts.dismiss(Number(id))} />
		</div>

		{#if ws.followed}
			<div class="ws-m-follow">
				<PresenceStrip
					display="banner"
					members={presenceBannerMembers}
					followingId={ws.following}
					followingLabel="Following"
					stopFollowingLabel="Stop following"
					onStopFollow={() => (ws.following = null)}
				/>
			</div>
		{/if}

		{#if mobileScreen === 'code'}
			<header class="ws-m-nav">
				<button
					type="button"
					class="ws-m-icon-btn"
					aria-label={m.mobile_back()}
					onclick={() => (mobileScreen = null)}
				>
					<Icon icon={ChevronLeft} size={20} />
				</button>
				<div class="ws-m-id">
					<h1 class="ws-m-title">{m.workspace_code()}</h1>
					<p class="ws-m-status">
						<Mascot agent="koda" size={16} live={false} />
						<span>{m.pb_read_only()}</span>
					</p>
				</div>
			</header>
			<div class="ws-m-scroll" data-nv-scroll>
				{#if ws.project.files.length}
					<p class="ws-m-kicker">{m.pb_all_files()}</p>
					<div class="ws-m-list" role="list" aria-label={m.workspace_code()}>
						{#each mobileTreeRows as entry (entry.path)}
							<button
								type="button"
								class="ws-m-row"
								data-open={entry.kind === 'folder' && entry.open ? 'true' : undefined}
								onclick={() => {
									if (entry.kind !== 'folder') {
										openMobileFile(entry.path);
										return;
									}
									openFolders = entry.open
										? openFolders.filter((one) => one !== entry.path)
										: [...openFolders, entry.path];
								}}
							>
								<span class="ws-m-row-ic" aria-hidden="true">
									<Icon
										icon={entry.kind === 'folder' ? Folder : entry.kind === 'text' ? FileText : FileCode}
										size={16}
									/>
								</span>
								<span class="ws-m-row-copy">
									<span class="ws-m-row-title ws-mono">{entry.label}</span>
									{#if entry.meta}
										<span class="ws-m-row-meta">{entry.meta}</span>
									{/if}
								</span>
								<Icon icon={entry.kind === 'folder' && entry.open ? ChevronDown : ChevronRight} size={15} />
							</button>
						{/each}
					</div>
					<p class="ws-m-note">{m.pb_code_note()}</p>
				{:else}
					<StateBanner
						kind="empty"
						title={m.workspace_no_files_title()}
						detail={m.workspace_no_files_body()}
					/>
				{/if}
			</div>
		{:else if mobileScreen === 'file' && ws.codePath}
			<header class="ws-m-nav">
				<button
					type="button"
					class="ws-m-icon-btn"
					aria-label={m.mobile_back()}
					onclick={() => (mobileScreen = 'code')}
				>
					<Icon icon={ChevronLeft} size={20} />
				</button>
				<div class="ws-m-id">
					<h1 class="ws-m-title ws-mono">{ws.codePath.split('/').pop() ?? ws.codePath}</h1>
					<p class="ws-m-status">
						<span>
							{ws.codeBinary
								? m.code_binary()
								: ws.codeText === null
									? m.code_reading()
									: m.pb_read_only()}
						</span>
					</p>
				</div>
			</header>
			<div class="ws-m-file-stage">
				{#if ws.codeBinary}
					<div class="ws-m-pad">
						<StateBanner kind="empty" title={m.code_binary()} detail={m.pb_code_note()} />
					</div>
				{:else if ws.codeText === null}
					<div class="ws-m-pad">
						<StateBanner kind="loading" title={m.code_reading()} />
					</div>
				{:else}
					<div class="ws-m-code-scroll" data-nv-scroll role="region" aria-label={ws.codePath}>
						<code class="ws-m-code-block">
							{#each mobileFileLines as line, idx (idx)}
								{@const n = idx + 1}
								<span class="ws-m-code-row" data-selected={mobileLineSelected(n) ? 'true' : undefined}>
									<button
										bind:this={mobileLineEls[idx]}
										type="button"
										class="ws-m-ln-btn"
										aria-label={m.code_line({ n: String(n) })}
										aria-pressed={mobileLineSelected(n)}
										onclick={(event) => pickMobileLine(n, event.shiftKey)}
										onkeydown={(event) => handleMobileLineKeyDown(event, n)}
									>
										{n}
									</button>
									<span class="ws-m-code-text">
										{#each line as tok, tIdx (tIdx)}<span>{tok.text}</span>{/each}
									</span>
								</span>
							{/each}
						</code>
					</div>
					{#if mobileLineRange}
						<div class="ws-m-code-dock">
							<Button
								variant="primary"
								size="lg"
								width="full"
								onclick={() => {
									if (!mobileLineRange) return;
									ws.askAbout(mobileLineRange[0], mobileLineRange[1]);
									void toMobileChat(false);
								}}
							>
								<Mascot agent="koda" size={16} live />
								<span>{m.code_ask_lines({ name: 'Koda', range: mobileLineRangeLabel })}</span>
							</Button>
						</div>
					{/if}
				{/if}
			</div>
		{:else if mobileScreen === 'terminal'}
			<header class="ws-m-nav">
				<button
					type="button"
					class="ws-m-icon-btn"
					aria-label={m.mobile_back()}
					onclick={() => (mobileScreen = null)}
				>
					<Icon icon={ChevronLeft} size={20} />
				</button>
				<div class="ws-m-id">
					<h1 class="ws-m-title">{m.workspace_console()}</h1>
				</div>
			</header>
			<div class="ws-m-scroll" data-nv-scroll>
				<BuildConsole
					open={true}
					lines={consoleLines}
					title={m.workspace_console()}
					emptyLabel={m.sandbox_terminal_empty()}
					onCopy={() => {}}
					onFix={ws.sandboxPhase === 'failed'
						? () => {
								ws.askToFix();
								void toMobileChat(false);
							}
						: undefined}
				/>
			</div>
		{:else if mobileScreen === 'log' && failure}
			<header class="ws-m-nav">
				<button
					type="button"
					class="ws-m-icon-btn"
					aria-label={m.mobile_back()}
					onclick={() => (mobileScreen = null)}
				>
					<Icon icon={ChevronLeft} size={20} />
				</button>
				<div class="ws-m-id">
					<h1 class="ws-m-title">{m.pb_log_title()}</h1>
					<p class="ws-m-status">
						<span>
							{failure.number > 0 ? m.projects_deploy({ number: failure.number }) : ws.project.name}
						</span>
					</p>
				</div>
			</header>
			<div class="ws-m-scroll" data-nv-scroll>
				<div role="log" aria-label={m.pb_log_title()} class="ws-m-log-box" data-nv-scroll>
					{#if failure.tail.length}
						{#each failure.tail as line, idx (idx)}
							<div class="ws-m-log-line">{line}</div>
						{/each}
					{:else}
						<p class="ws-m-note">{m.sandbox_terminal_empty()}</p>
					{/if}
				</div>
			</div>
		{:else if mobileScreen === 'design'}
			<header class="ws-m-nav">
				<button
					type="button"
					class="ws-m-icon-btn"
					aria-label={m.mobile_back()}
					onclick={() => (mobileScreen = null)}
				>
					<Icon icon={ChevronLeft} size={20} />
				</button>
				<div class="ws-m-id">
					<h1 class="ws-m-title">{m.workspace_design()}</h1>
					<p class="ws-m-status">
						<Mascot agent="sora" size={16} live={false} />
						<span>Sora</span>
					</p>
				</div>
			</header>
			<div class="ws-m-design-wrap">
				{#if ws.hasDesign || ws.soraActivity?.active}
					{#await import('$lib/design/DesignStudio.svelte') then { default: DesignStudio }}
						<DesignStudio
							sessionId={ws.project.session_id}
							directions={data.design?.directions ?? null}
							previews={data.design?.previews ?? []}
							feedback={data.design?.feedback ?? []}
							approval={data.design?.approval ?? null}
							appExists={data.design?.app_exists ?? false}
							soraActivity={ws.soraActivity}
							followFocus={ws.followedDesignFocus}
							onfocuschange={(focus) => untrack(() => ws.reportDesignFocus(focus))}
							onuserinteract={() => {
								if (ws.following) ws.following = null;
							}}
							embedded={true}
							onrefresh={async () => {
								await invalidate('app:workspace-project');
							}}
						/>
					{/await}
				{:else}
					<div class="ws-m-pad">
						<StateBanner
							kind="empty"
							title={ws.buildingOrPublished
								? m.workspace_no_design_artifact_title()
								: m.workspace_no_design_title()}
							detail={ws.buildingOrPublished
								? m.workspace_no_design_artifact_body()
								: m.workspace_no_design_body()}
						/>
					</div>
				{/if}
			</div>
		{:else}
			<header class="ws-m-build-bar">
				<div class="ws-m-build-top">
					<div class="ws-m-build-id">
						<button
							type="button"
							class="ws-m-back-btn"
							aria-label={m.mobile_back()}
							onclick={() => void goto('/projects')}
						>
							<Icon icon={ChevronLeft} size={18} />
						</button>
						<Mascot agent="koda" size={20} live mood={kodaMood} />
						<div class="ws-m-id">
							<h1 class="ws-m-title">{ws.project.name}</h1>
							{#if ws.liveUrl && ws.liveNumber}
								<p class="ws-m-status">{mobileStatusLine}</p>
							{/if}
						</div>
					</div>
					<div class="ws-m-trail">
						<button
							type="button"
							class="ws-m-tool-btn"
							aria-label={m.project_options()}
							aria-haspopup="dialog"
							onclick={() => openMobileSheet('tools')}
						>
							<Icon icon={LayoutGrid} size={16} />
						</button>
						{#if mobilePill.kind === 'ready'}
							<button
								type="button"
								class="ws-m-pub"
								aria-haspopup="dialog"
								onclick={mobilePill.onpublish}
							>
								<Icon icon={Rocket} size={13} />
								<span class="ws-m-pub-lbl">{m.ws_publish()}</span>
								<span class="ws-m-pub-num">{mobilePill.count}</span>
							</button>
						{:else if mobilePill.kind === 'loading'}
							<button type="button" class="ws-m-pill" aria-busy="true" aria-disabled="true">
								<span>{m.ws_publish()}</span>
								<span class="ws-spin" aria-hidden="true"></span>
							</button>
						{:else if mobilePill.kind === 'publishing'}
							<button
								type="button"
								class="ws-m-pill"
								aria-haspopup="dialog"
								onclick={() => (ws.confirming = true)}
							>
								<span class="ws-spin" aria-hidden="true"></span>
								<span>{m.ws_publishing({ elapsed: mobilePill.elapsed })}</span>
							</button>
						{:else if mobilePill.kind === 'failed'}
							{#if mobilePill.onretry}
								<button
									type="button"
									class="ws-m-pill"
									data-danger="true"
									aria-haspopup="dialog"
									onclick={mobilePill.onretry}
								>
									<Icon icon={AlertTriangle} size={13} />
									<span>{m.pb_failed_retry()}</span>
								</button>
							{:else}
								<Badge tone="danger">{m.pb_failed()}</Badge>
							{/if}
						{:else if mobilePill.kind === 'idle'}
							<Badge tone="neutral">{m.ws_up_to_date()}</Badge>
						{:else if mobilePill.kind === 'ask'}
							<button
								type="button"
								class="ws-m-tool-btn"
								aria-label={m.publish_ask()}
								disabled={mobilePill.busy}
								onclick={mobilePill.onask}
							>
								<Icon icon={Rocket} size={16} />
							</button>
						{:else if mobilePill.kind === 'asked'}
							<button
								type="button"
								class="ws-m-tool-btn"
								aria-label={m.publish_asked()}
								aria-haspopup="dialog"
								onclick={mobilePill.onopen}
							>
								<Icon icon={Hourglass} size={16} />
							</button>
						{/if}
					</div>
				</div>

				<div class="ws-m-seg-row">
					<div
						role="radiogroup"
						aria-label={m.ws_switch()}
						tabindex="-1"
						class="ws-m-switch"
						onkeydown={handleMobileSwitchKeyDown}
					>
						<button
							bind:this={mobileSwitchBtns[0]}
							type="button"
							role="radio"
							aria-checked={mobileTab === 'chat'}
							tabindex={mobileTab === 'chat' ? 0 : -1}
							class="ws-m-switch-btn"
							data-active={mobileTab === 'chat' ? 'true' : undefined}
							onclick={() => (ws.workspaceView = 'chat')}
						>
							<Icon icon={MessageSquare} size={14} />
							<span>{m.ws_chat()}</span>
						</button>
						<button
							bind:this={mobileSwitchBtns[1]}
							type="button"
							role="radio"
							aria-checked={mobileTab === 'preview'}
							tabindex={mobileTab === 'preview' ? 0 : -1}
							class="ws-m-switch-btn"
							data-active={mobileTab === 'preview' ? 'true' : undefined}
							onclick={() => (ws.workspaceView = 'pane')}
						>
							<Icon icon={Eye} size={14} />
							<span>{mobileStageLabel}</span>
							{#if mobileChanges > 0}
								<span class="ws-m-preview-dot" aria-hidden="true"></span>
							{/if}
						</button>
					</div>
					{#if ws.peers.length > 0}
						<button
							type="button"
							class="ws-m-presence-btn"
							aria-label={presenceAriaLabel}
							aria-haspopup="dialog"
							onclick={() => openMobileSheet('presence')}
						>
							{#each ws.peers.slice(0, MOBILE_BUBBLES) as person (person.user_id)}
								<span class="ws-m-peer-dot" data-tone={peerTone(person.peer)}>{person.initials}</span>
							{/each}
							{#if ws.peers.length > MOBILE_BUBBLES}
								<span class="ws-m-peer-dot">+{ws.peers.length - MOBILE_BUBBLES}</span>
							{/if}
						</button>
					{/if}
					<button
						type="button"
						class="ws-m-console-btn"
						data-open={consoleOpen || consoleErrorCount > 0 ? 'true' : undefined}
						data-err={consoleErrorCount > 0 ? 'true' : undefined}
						aria-label={consoleErrorCount > 0
							? `Toggle console (${consoleErrorCount})`
							: 'Toggle console'}
						aria-pressed={consoleOpen}
						onclick={() => {
							ws.workspaceView = 'pane';
							consoleOpen = !consoleOpen;
						}}
					>
						<Icon icon={SquareTerminal} size={15} />
						{#if consoleErrorCount > 0}
							<span class="ws-m-console-count">{consoleErrorCount}</span>
						{:else if consoleOpen}
							<span class="ws-m-console-dot" aria-hidden="true"></span>
						{/if}
					</button>
				</div>
			</header>

			<div class="ws-m-chat-pane" data-hidden={mobileTab !== 'chat' ? 'true' : undefined}>
				<ChatView
					{data}
					pane
					placeholder={compactPlaceholder || chatWidth <= 320 ? m.ws_ask_koda() : undefined}
					quote={ws.quote}
					onunquote={() => (ws.quote = null)}
					about={ws.canvas.about}
					onaboutremove={ws.canvas.unpick}
					onaboutsent={ws.canvas.sent}
					version={ws.project.version ?? null}
					me={ws.data.people?.me}
					onrestore={ws.viewer ? undefined : ws.restoreBefore}
					pendingAttachments={ws.pendingAttachments}
					onAttachmentsHandled={() => (ws.pendingAttachments = null)}
					onactivity={() => void ws.loadQueue()}
					onresumed={ws.handleChatResumed}
					onevent={ws.handleChatEvent}
					above={peek}
					after={together}
					buildable={ws.project.status === 'planning' && !ws.viewer && !ws.build}
					build={ws.build}
				/>
			</div>

			{#if mobileTab === 'preview' || hasPeek}
				<div
					class="ws-m-preview-pane"
					data-peek={mobileTab === 'preview' ? undefined : peekAt ? 'shown' : 'away'}
					inert={mobileTab !== 'preview'}
					style:--peek-height={mobileTab !== 'preview' && peekAt ? `${peekAt.height}px` : undefined}
					style:--peek-scale={mobileTab !== 'preview' && peekAt ? peekAt.scale : undefined}
					style:transform={mobileTab !== 'preview' && peekAt ? `translate(${peekAt.x}px, ${peekAt.y}px) scale(${peekAt.scale})` : undefined}
				>
					<PreviewStage
						title={ws.project.name}
						frameUrl={ws.frame}
						live={ws.liveStage}
						shownUrl={ws.sandboxOn
							? ws.onDevice
								? m.device_preview_shown()
								: m.workspace_preview_sandbox()
							: ws.shownUrl}
						openUrl={ws.sandboxOn ? null : ws.liveUrl}
						liveLabel={ws.liveUrl ? m.workspace_live() : undefined}
						sandboxOn={ws.stageOn}
						sandboxPhase={ws.stagePhase}
						creating={ws.creating}
						sandboxLog={ws.runtime?.log ?? ''}
						error={ws.stageError}
						bind:device={ws.device}
						mobileLayout={true}
						showAddressBar={mobileTab === 'preview' && Boolean(ws.frame) && ws.canvas.mode !== 'edit'}
						showDeviceSwitch={Boolean(ws.frame)}
						reloadKey={ws.reloads}
						deviceLink={ws.deviceLink}
						followSync={previewFollowSync}
						emptyTitle={ws.sandboxAllowanceExceeded ? m.sandbox_allowance_title() : undefined}
						emptyDetail={ws.sandboxAllowanceExceeded ? m.sandbox_allowance_body() : ws.project.status === 'building' ? m.workspace_nothing_building() : m.workspace_nothing_body()}
						path={ws.previewFocus.path}
						onNavigate={ws.goToPage}
						onReload={() => void reloadPreview()}
						onRetry={() => void ws.retrySandbox()}
						onAskToFix={ws.sandboxOn
							? () => {
									ws.askToFix();
									void toMobileChat(true);
								}
							: undefined}
						onUseDevice={ws.useDevice}
						bind:frame={ws.previewFrame}
						onFrameLoading={ws.frameLoading}
						onFrameLoaded={ws.canvas.loaded}
						onPreviewMessage={ws.reportPreviewMessage}
						overlay={onTheApp}
					/>
					{#if mobileFloating}
						<div class="ws-m-float">
							<button type="button" class="ws-m-tools-btn" bind:this={mobilePencil} aria-label={m.canvas_tools()} aria-expanded="false" onclick={() => (mobileToolsOpen = true)}>
								<Icon icon={PenLine} size={18} />
							</button>
						</div>
					{/if}
					{#if consoleOpen}
						<div class="ws-m-console-dock">
							<BuildConsole
								bind:open={consoleOpen}
								lines={consoleLines}
								title={m.workspace_console()}
								emptyLabel={m.sandbox_terminal_empty()}
								onCopy={() => {}}
								onClear={consoleLines.length ? () => (consoleClearedAt = consoleRawLines.length) : undefined}
								onFix={ws.sandboxPhase === 'failed'
									? () => {
											ws.askToFix();
											void toMobileChat(false);
										}
									: undefined}
							/>
						</div>
					{/if}
					{#if ws.canvas.mode === 'edit'}<div class="ws-m-edit">{@render editPanel()}</div>{/if}
					{#if !mobileFloating}
						<div class="ws-m-ask-wrap" data-empty={ws.canvas.mode === 'edit' && ws.canvas.edit.count === 0 ? '' : undefined}>
							{#if ws.frame}
								{#if ws.canvas.mode === 'select'}
									<div class="ws-m-picked" role="status">
										<span>{pickedLine}</span>
										{#if ws.canvas.about.length > 0}
											<Button size="sm" variant="primary" onclick={askAboutPicked}>{m.canvas_ask_koda()}</Button>
										{/if}
									</div>
								{/if}
								{#if ws.canvas.edit.count > 0}
									<CanvasSaveBar editing={ws.canvas.edit} phone onsave={() => void ws.canvas.edit.save()} />
								{:else if ws.canvas.mode !== 'edit'}
									<CanvasToolbar phone mode={ws.canvas.mode} pointing={ws.canvas.pointing} comments={ws.openCommentsCount} tools={ws.canvasTools} onmode={ws.canvas.use} onclose={closeMobileTools} />
								{/if}
							{/if}
							{#if !ws.frame || (ws.canvas.mode === 'browse' && ws.canvas.edit.count === 0)}
								<button type="button" class="ws-m-ask-btn" onclick={askFromPreview}>
									<Mascot agent="koda" size={20} live={false} />
									<span>{m.pb_ask_bar()}</span>
								</button>
							{/if}
						</div>
					{/if}
				</div>
			{/if}
		{/if}

		{#if mobileSheet === 'tools'}
			<div
				bind:this={toolsBackdropEl}
				class="ws-m-sheet-backdrop"
				role="presentation"
				onpointerdown={(event) => event.target === event.currentTarget && closeMobileSheet('tools')}
			>
				<div
					bind:this={toolsSheetEl}
					class="ws-m-sheet"
					data-swiping={toolsSwiping ? 'true' : undefined}
					role="dialog"
					aria-modal="true"
					aria-label={ws.project.name}
					tabindex="-1"
					onkeydown={handleToolsSheetKeyDown}
					onpointerdown={onToolsSheetPointerDown}
				>
					<span class="ws-m-sheet-grab" aria-hidden="true"></span>
					<div class="ws-m-sheet-head">
						<div class="ws-m-sheet-id">
							<h2 class="ws-m-sheet-title">{ws.project.name}</h2>
							<p class="ws-m-sheet-sub">
								{ws.liveUrl && ws.liveNumber
									? m.pb_tools_live({ kind: mobileKind, number: ws.liveNumber })
									: m.pb_tools_sub({ kind: mobileKind, status: ws.status.label })}
							</p>
						</div>
						<button
							type="button"
							class="ws-m-sheet-x"
							aria-label={m.action_close()}
							onclick={() => closeMobileSheet('tools')}
						>
							<Icon icon={X} size={16} />
						</button>
					</div>

					<div bind:this={toolsScrollEl} class="ws-m-sheet-scroll" data-nv-scroll>
						<div class="ws-m-sheet-group">
							<span class="ws-m-kicker">Build</span>
							<div class="ws-m-tools-grid">
								<button
									type="button"
									class="ws-m-tool-tile"
									data-active={!mobileScreen ? 'true' : undefined}
									onclick={() => {
										mobileScreen = null;
										ws.workspaceView = 'pane';
										shutMobileSheet();
									}}
								>
									<Icon icon={Eye} size={16} />
									<span>{m.workspace_preview()}</span>
								</button>
								<button
									type="button"
									class="ws-m-tool-tile"
									data-active={mobileScreen === 'code' || mobileScreen === 'file' ? 'true' : undefined}
									onclick={() => {
										mobileScreen = 'code';
										shutMobileSheet();
									}}
								>
									<Icon icon={Code} size={16} />
									<span>{m.workspace_code()}</span>
								</button>
								<button
									type="button"
									class="ws-m-tool-tile"
									data-active={mobileScreen === 'design' ? 'true' : undefined}
									onclick={() => {
										mobileScreen = 'design';
										shutMobileSheet();
									}}
								>
									<Icon icon={Palette} size={16} />
									<span>{m.workspace_design()}</span>
								</button>
								{#if ws.sandboxOn}
									<button
										type="button"
										class="ws-m-tool-tile"
										data-active={mobileScreen === 'terminal' ? 'true' : undefined}
										onclick={() => {
											mobileScreen = 'terminal';
											shutMobileSheet();
										}}
									>
										<Icon icon={SquareTerminal} size={16} />
										<span>{m.workspace_console()}</span>
									</button>
								{/if}
							</div>
						</div>

						<div class="ws-m-sheet-group">
							<span class="ws-m-kicker">{m.ws_group_app()}</span>
							<div class="ws-m-tools-grid">
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('branding')}>
									<Icon icon={Sparkles} size={16} />
									<span>{m.workspace_branding()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('seo')}>
									<Icon icon={Search} size={16} />
									<span>{m.workspace_seo()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('media')}>
									<Icon icon={Image} size={16} />
									<span>{m.tool_media()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('email')}>
									<Icon icon={Mail} size={16} />
									<span>{m.tool_email()}</span>
								</button>
								{#if data.address}
									<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('domain')}>
										<Icon icon={Globe} size={16} />
										<span>{m.workspace_domain()}</span>
									</button>
								{/if}
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('showcase')}>
									<Icon icon={Presentation} size={16} />
									<span>{m.tool_showcase()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('analytics')}>
									<Icon icon={BarChart3} size={16} />
									<span>{m.tool_analytics()}</span>
								</button>
							</div>
						</div>

						<div class="ws-m-sheet-group">
							<span class="ws-m-kicker">{m.ws_group_crew()}</span>
							<div class="ws-m-tools-grid">
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('roadmap')}>
									<Icon icon={ListChecks} size={16} />
									<span>{m.ws_tool_roadmap()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('personalize')}>
									<Icon icon={SlidersHorizontal} size={16} />
									<span>{m.ws_tool_personalize()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('skills')}>
									<Icon icon={Wand2} size={16} />
									<span>{m.ws_tool_skills()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('memory')}>
									<Icon icon={Brain} size={16} />
									<span>{m.ws_tool_memory()}</span>
								</button>
							</div>
						</div>

						<div class="ws-m-sheet-group">
							<span class="ws-m-kicker">{m.ws_group_advanced()}</span>
							<div class="ws-m-tools-grid">
								{#if data.database}
									<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('database')}>
										<Icon icon={Database} size={16} />
										<span>{m.workspace_database()}</span>
									</button>
								{/if}
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('hosting')}>
									<Icon icon={Network} size={16} />
									<span>{m.workspace_hosting()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('deployments')}>
									<Icon icon={History} size={16} />
									<span>{m.workspace_deployments()}</span>
									{#if ws.rows.length}<span class="ws-m-tile-pill">{ws.rows.length}</span>{/if}
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('issues')}>
									<Icon icon={SquareKanban} size={16} />
									<span>{m.workspace_issues()}</span>
								</button>
								{#if ws.secrets}
									<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('environment')}>
										<Icon icon={KeyRound} size={16} />
										<span>Secrets</span>
										{#if ws.secrets.secrets.length}<span class="ws-m-tile-pill">{ws.secrets.secrets.length}</span>{/if}
									</button>
								{/if}
								{#if ws.people}
									<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('people')}>
										<Icon icon={Users} size={16} />
										<span>Team &amp; Access</span>
										{#if peopleCount}<span class="ws-m-tile-pill">{peopleCount}</span>{/if}
									</button>
								{/if}
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('usage')}>
									<Icon icon={Coins} size={16} />
									<span>{m.workspace_usage()}</span>
								</button>
								<button type="button" class="ws-m-tool-tile" onclick={() => openMobileSheet('settings')}>
									<Icon icon={Settings} size={16} />
									<span>{m.project_settings()}</span>
								</button>
							</div>
							{#if ws.site && !data.database}
								<p class="ws-m-note">{m.pb_no_database()}</p>
							{/if}
						</div>
					</div>

					<div class="ws-m-sheet-foot" data-count={ws.canShare ? '2' : '1'}>
						{#if ws.canShare}
							<Button
								variant="secondary"
								size="md"
								onclick={() => {
									shutMobileSheet();
									ws.share();
								}}
							>
								<Icon icon={Share2} size={14} />
								<span>{m.workspace_share()}</span>
							</Button>
						{/if}
						<Button
							variant="secondary"
							size="md"
							onclick={() => {
								shutMobileSheet();
								void ws.openExport();
							}}
						>
							<Icon icon={Download} size={14} />
							<span>{m.projects_detail_export()}</span>
						</Button>
					</div>
				</div>
			</div>
		{/if}

		<Dialog
			open={mobileSheet === 'deployments'}
			plain
			title={m.workspace_deployments()}
			subtitle={!ws.deploy
				? undefined
				: ws.rows.length === 1
				? m.deploy_count_one({ name: ws.project.name })
				: m.deploy_count({ name: ws.project.name, count: ws.rows.length })}
			onclose={() => closeMobileSheet('deployments')}
		>
			<LazyPanel name="deployments">
				{#snippet children(DeploymentsPanel)}
					<DeploymentsPanel
						available={ws.deploy?.available ?? true}
						loading={!ws.deploy && !ws.deployFailed}
						unreachable={ws.deployFailed}
						liveUrl={ws.liveUrl}
						shownUrl={ws.shownUrl}
						rows={ws.rows}
						nextNumber={ws.nextNumber}
						role={ws.role}
						running={runningPublish}
						publishData={publishData}
						cancelling={ws.cancellingPublish}
						{failure}
						rollingBackId={ws.rollingBack ?? null}
						onPublish={() => {
							shutMobileSheet();
							ws.confirming = true;
						}}
						onStopPublish={(id) => void ws.cancelPublish(id)}
						onRollback={(id) => {
							const row = ws.rows.find((one) => one.id === id);
							if (row) rollingTo = { id: row.id, number: row.version };
						}}
						onFixFailure={fixPublishFailure}
						onViewLog={() => {
							shutMobileSheet();
							mobileScreen = 'log';
						}}
						onRetry={ws.retryDeploy}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={rollingTo !== null}
			title={m.pb_rollback_title({ number: rollingTo?.number ?? 0 })}
			subtitle={m.pb_rollback_body({ live: ws.liveNumber ?? 0 })}
			size="sm"
			onclose={() => (rollingTo = null)}
		>
			<p class="ws-m-note">{m.pb_rollback_note()}</p>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="2">
					<Button variant="secondary" size="md" onclick={() => (rollingTo = null)}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button
						variant="primary"
						size="md"
						onclick={() => {
							const target = rollingTo;
							rollingTo = null;
							if (target) void ws.rollBack(target.id);
						}}
					>
						<span>{m.deploy_roll_back_to({ number: rollingTo?.number ?? 0 })}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'domain'}
			plain
			title={m.workspace_domain()}
			subtitle={ownDomain ? ownDomain.hostname : m.pb_domain_sub()}
			onclose={() => closeMobileSheet('domain')}
		>
			<LazyPanel name="domain">
				{#snippet children(DomainSeoPanel)}
					<DomainSeoPanel
						mode="domain"
						address={ws.address}
						ownDomains={ws.ownDomains}
						liveUrl={ws.liveUrl}
						timeZone={ws.time.timeZone}
						renaming={ws.renaming}
						bind:subdomainName={ws.name}
						subdomainCheck={ws.check}
						savingSubdomain={ws.saving}
						bind:newDomain={ws.newDomain}
						domainBusy={ws.domainBusy}
						domainError={ws.domainError}
						removingDomain={ws.removingDomain}
						onStartRenaming={ws.startRenaming}
						onCancelRenaming={() => (ws.renaming = false)}
						onSubdomainInput={ws.checkSoon}
						onPickSuggestion={(picked) => {
							ws.name = picked;
							ws.checkSoon(picked);
						}}
						onSaveSubdomain={() => void ws.saveName()}
						onAddDomain={async (hostname) => {
							if (await ws.domainAction('domainAdd', hostname)) ws.newDomain = '';
						}}
						onCheckDomain={(hostname) => void ws.domainAction('domainCheck', hostname)}
						onMakePrimary={(hostname) =>
							void ws.domainAction('domainPrimary', hostname, m.domain_primary_done({ hostname }))}
						onRequestRemoveDomain={(hostname) => (ws.removingDomain = hostname)}
						onConfirmRemoveDomain={async (hostname) => {
							if (await ws.domainAction('domainRemove', hostname, m.domain_removed({ hostname }))) {
								ws.removingDomain = null;
							}
						}}
						onCancelRemoveDomain={() => (ws.removingDomain = null)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'branding'}
			plain
			title={m.workspace_branding()}
			onclose={() => closeMobileSheet('branding')}
		>
			<LazyPanel name="branding">
				{#snippet children(BrandingPanel)}
					<BrandingPanel
						bind:tabTitle={ws.seoTitle}
						bind:faviconUrl={ws.brandingFaviconUrl}
						bind:linkTitle={ws.seoOgTitle}
						bind:linkDescription={ws.seoOgDescription}
						bind:linkImageUrl={ws.seoOgImageUrl}
						bind:themeMode={ws.brandingTheme}
						bind:accentColor={ws.brandingAccent}
						bind:showBadge={ws.brandingShowBadge}
						canHideBadge={ws.brandingCanHideBadge}
						planName={ws.brandingPlanName}
						fallbackTitle={ws.project.name}
						fallbackDescription={ws.project.description ?? ''}
						previewHost={ws.liveUrl
							? ws.liveUrl.replace(/^https?:\/\//, '')
							: (ws.address?.hostname ?? 'your-app.nomi.app')}
						canEdit={ws.canEditSeo}
						loading={ws.brandingLoading}
						failed={ws.brandingFailed}
						saving={ws.brandingSaving}
						iconUploading={ws.brandingIconUploading}
						bannerUploading={ws.seoUploading}
						onRetry={() => void ws.loadBranding()}
						onUploadIcon={(file) => void ws.uploadBrandingIcon(file)}
						onRemoveIcon={() => void ws.removeBrandingIcon()}
						onUploadBanner={(file) => void ws.uploadSeoBanner(file)}
						onRemoveBanner={() => void ws.removeSeoBanner()}
						onSave={(payload) => void ws.saveBranding(payload)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'seo'}
			plain
			title={m.seo_audit_title()}
			onclose={() => closeMobileSheet('seo')}
		>
			{#snippet acts()}{@render pageActs('seo')}{/snippet}
			<LazyPanel name="seo">
				{#snippet children(SeoAuditPanel)}
					<SeoAuditPanel
						overview={ws.seoAudit}
						loading={ws.seoAuditLoading}
						failed={ws.seoAuditFailed}
						canEdit={ws.canEditSeo}
						onRetry={() => void ws.loadSeoAudit()}
						onRunAudit={() => void ws.runSeoAudit()}
						onAskKoda={(check) => {
							closeMobileSheet('seo');
							ws.askKodaToFixSeoCheck(check);
						}}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'media'}
			plain
			title={m.media_title()}
			onclose={() => closeMobileSheet('media')}
		>
			{#snippet acts()}{@render pageActs('media')}{/snippet}
			<LazyPanel name="media">
				{#snippet children(FilesMediaPanel)}
					<FilesMediaPanel
						bind:this={mediaPanel}
						media={ws.mediaList}
						loading={ws.mediaLoading}
						failed={ws.mediaFailed}
						canEdit={ws.canEditSeo}
						onRetry={() => void ws.loadMedia(ws.mediaFolder)}
						onOpenFolder={(folder) => void ws.loadMedia(folder)}
						onUpload={(files) => void ws.uploadMediaFiles(files)}
						onCreateFolder={(name) => ws.createMediaFolder(name)}
						onDelete={(ids) => void ws.deleteMediaItems(ids)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'email'}
			plain
			title={m.email_title()}
			onclose={() => closeMobileSheet('email')}
		>
			<LazyPanel name="email">
				{#snippet children(EmailPanel)}
					<EmailPanel
						projectId={ws.project.id}
						overview={ws.emailOverview}
						loading={ws.emailLoading}
						failed={ws.emailFailed}
						busy={ws.emailBusy}
						canEdit={ws.canEditSeo}
						onRetry={() => void ws.loadEmail()}
						onRefresh={() => void ws.loadEmail()}
						onAddIdentity={(kind, value) => ws.addEmailIdentity(kind, value)}
						onVerifyIdentity={(id) => void ws.verifyEmailIdentity(id)}
						onRemoveIdentity={(id) => void ws.removeEmailIdentity(id)}
						onSendEmail={(input) => ws.sendProjectEmail(input)}
						onAddSuppression={(email, reason) => ws.addEmailSuppression(email, reason)}
						onRemoveSuppression={(id) => void ws.removeEmailSuppression(id)}
						onImportSuppressions={(csv) => ws.importEmailSuppressions(csv)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'showcase'}
			plain
			title={toolNames.showcase}
			onclose={() => closeMobileSheet('showcase')}
		>
			<LazyPanel name="showcase">
				{#snippet children(ShowcasePanel)}
					<ShowcasePanel
						showcase={ws.showcaseDetail ?? data.showcase}
						fallbackName={ws.project.name}
						loading={ws.showcaseLoading}
						failed={ws.showcaseFailed}
						saving={ws.showcaseSaving}
						uploading={ws.showcaseUploading}
						onRetry={() => void ws.loadShowcaseDetail()}
						onSave={(input) => ws.saveShowcaseDetail(input)}
						onUploadScreenshot={(file) => void ws.uploadShowcaseScreenshot(file)}
						onRemoveScreenshot={(shotId) => void ws.removeShowcaseScreenshot(shotId)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'analytics'}
			plain
			title={m.analytics_title()}
			onclose={() => closeMobileSheet('analytics')}
		>
			<LazyPanel name="analytics">
				{#snippet children(AnalyticsPanel)}
					<AnalyticsPanel
						analytics={ws.analyticsData}
						range={ws.analyticsRange}
						loading={ws.analyticsLoading}
						failed={ws.analyticsFailed}
						onRetry={() => void ws.loadAnalytics(ws.analyticsRange)}
						onRangeChange={(next) => void ws.loadAnalytics(next)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'roadmap'}
			plain
			title={m.roadmap_title()}
			onclose={() => closeMobileSheet('roadmap')}
		>
			<LazyPanel name="roadmap">
				{#snippet children(RoadmapPanel)}
					<RoadmapPanel
						data={ws.roadmapData}
						loading={ws.roadmapLoading}
						failed={ws.roadmapFailed}
						busy={ws.roadmapBusy}
						canEdit={ws.canEditSeo}
						onretry={() => void ws.loadRoadmap()}
						oncreateinitiative={(input) => ws.createRoadmapInitiative(input)}
						onupdateinitiative={(id, patch) => ws.updateRoadmapInitiative(id, patch)}
						ondeleteinitiative={(id) => ws.deleteRoadmapInitiative(id)}
						oncreatemilestone={(initId, title) => ws.createRoadmapMilestone(initId, title)}
						onupdatemilestone={(msId, patch) => ws.updateRoadmapMilestone(msId, patch)}
						ondeletemilestone={(msId) => ws.deleteRoadmapMilestone(msId)}
						onaskkoda={(init, ms) => {
							closeMobileSheet('roadmap');
							ws.askKodaToBuildMilestone(init, ms);
						}}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'personalize'}
			plain
			title={m.personalize_title()}
			onclose={() => closeMobileSheet('personalize')}
		>
			<LazyPanel name="personalize">
				{#snippet children(PersonalizePanel)}
					<PersonalizePanel
						data={ws.personalizeData}
						loading={ws.personalizeLoading}
						failed={ws.personalizeFailed}
						savingScope={ws.personalizeSaving}
						canEdit={ws.canEditSeo}
						onretry={() => void ws.loadPersonalize()}
						onsave={(scope, content) => ws.savePersonalize(scope, content)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'skills'}
			plain
			title={m.skills_title()}
			onclose={() => closeMobileSheet('skills')}
		>
			{#snippet acts()}{@render pageActs('skills')}{/snippet}
			<LazyPanel name="skills">
				{#snippet children(SkillsPanel)}
					<SkillsPanel
						bind:this={skillsPanel}
						data={ws.skillsData}
						loading={ws.skillsLoading}
						failed={ws.skillsFailed}
						busy={ws.skillsBusy}
						canEdit={ws.canEditSeo}
						onretry={() => void ws.loadSkills()}
						oncreate={(input) => ws.createSkill(input)}
						onupdate={(id, patch) => ws.updateSkill(id, patch)}
						ondelete={(id) => ws.deleteSkill(id)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'memory'}
			plain
			title={m.memory_title()}
			onclose={() => closeMobileSheet('memory')}
		>
			<LazyPanel name="memory">
				{#snippet children(MemoryPanel)}
					<MemoryPanel
						data={ws.memoryDocsData}
						loading={ws.memoryDocsLoading}
						failed={ws.memoryDocsFailed}
						saving={ws.memorySaving}
						history={ws.memoryHistory}
						historyLoading={ws.memoryHistoryLoading}
						canEdit={ws.canEditSeo}
						onretry={() => void ws.loadMemoryDocs()}
						oncreate={(scope, filename) => ws.createMemoryDoc(scope, filename)}
						onsave={(docId, content) => ws.saveMemoryDoc(docId, content)}
						ondelete={(docId) => ws.deleteMemoryDoc(docId)}
						onloadhistory={(docId) => ws.loadMemoryHistory(docId)}
						onrestore={(docId, revId) => ws.restoreMemoryDoc(docId, revId)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'usage'}
			plain
			title={m.workspace_usage()}
			onclose={() => closeMobileSheet('usage')}
		>
			<LazyPanel name="usage">
				{#snippet children(MonitorUsagePanel)}
					<MonitorUsagePanel
						mode="usage"
						usage={ws.usage}
						usageLoading={ws.usageLoading}
						usageFailed={ws.usageFailed}
						onUsageMonthChange={(month) => void ws.loadUsage(month)}
						onRetryUsage={() => void ws.loadUsage(ws.usageMonth)}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'issues'}
			plain
			title={m.workspace_issues()}
			onclose={() => closeMobileSheet('issues')}
		>
			<LazyPanel name="issues">
				{#snippet children(IssuesPanel)}
					<IssuesPanel
						columns={ws.board}
						loading={!ws.board && !ws.boardFailed}
						failed={ws.boardFailed}
						timeZone={ws.time.timeZone}
						now={ws.now}
						onMove={(num, col, index) => void ws.moveIssue(num, col, index)}
						onRetryIssue={(num) => void ws.retryIssue(num)}
						onRetryLoad={() => void ws.loadBoard()}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'database'}
			plain
			title={m.workspace_database()}
			subtitle={ws.database && !('error' in ws.database)
				? m.pb_tables({ count: ws.database.tables.length })
				: undefined}
			onclose={() => closeMobileSheet('database')}
		>
			<LazyPanel name="database">
				{#snippet children(DatabaseStudio)}
					<DatabaseStudio
						compact={true}
						projectId={ws.project.id}
						source={ws.dbSource}
						published={Boolean(ws.liveUrl)}
						canRead={ws.canRead}
						section={ws.dbSection}
						database={ws.database}
						dbLoading={ws.dbLoading}
						relay={ws.relay}
						relayLoading={ws.relayLoading}
						relayRetrying={ws.relayRetrying}
						dbAutoconfiguring={ws.dbAutoconfiguring}
						editingRows={false}
						browsed={ws.browsed}
						dbKey={null}
						querySql={ws.querySql}
						queryRunning={ws.queryRunning}
						queryResult={ws.queryResult}
						queryError={ws.queryError}
						onSourceChange={ws.setDatabaseSource}
						onSectionChange={(next) => (ws.dbSection = next)}
						onTableSelect={ws.selectDatabaseTable}
						onToggleEdit={() => {}}
						onSaveCell={ws.saveCell}
						onRefresh={() => void ws.refreshDatabase()}
						onRetryRelay={() => void ws.retryRelay()}
						onAutoconfigDevDb={() => void ws.autoconfigDevDatabase()}
						onQuerySqlChange={(sql) => (ws.querySql = sql)}
						onRunQuery={(sql) => void ws.runQuery(sql)}
						onOpenTableInQuery={ws.openTableInQuery}
						onOpenSecrets={() => openMobileSheet('environment')}
					/>
				{/snippet}
			</LazyPanel>
			{#if ws.canRead && ws.dbSection === 'tables' && ws.database && !('error' in ws.database) && ws.database.tables.length}
				<p class="ws-m-note">{m.pb_db_note()}</p>
			{/if}
		</Dialog>

		<Dialog
			open={mobileSheet === 'hosting'}
			plain
			title={m.workspace_hosting()}
			onclose={() => closeMobileSheet('hosting')}
		>
			<LazyPanel name="hosting">
				{#snippet children(HostingPanel)}
					<HostingPanel
						map={ws.hosting?.map ?? null}
						loading={!ws.hosting && !ws.hostingFailed}
						failed={ws.hostingFailed}
						onPublish={ws.role === 'admin' && !runningPublish && (ws.deploy?.available ?? false) ? () => {
							shutMobileSheet();
							ws.confirming = true;
						} : undefined}
						onRetry={() => void ws.loadHosting()}
					/>
				{/snippet}
			</LazyPanel>
		</Dialog>

		<Dialog
			open={mobileSheet === 'settings'}
			plain
			title={m.project_settings()}
			onclose={() => closeMobileSheet('settings')}
		>
			<div class="ws-m-sheet-list">
				<LazyPanel name="settings">
					{#snippet children(AppMoreSettingsPanel)}
						<AppMoreSettingsPanel
							data={ws.generalSettings}
							loading={ws.generalSettingsLoading}
							failed={ws.generalSettingsFailed}
							saving={ws.generalSettingsSaving}
							canEdit={ws.canEditSeo}
							canAdmin={ws.projectAdmin}
							published={Boolean(ws.liveUrl)}
							onretry={() => void ws.loadGeneralSettings()}
							onsave={(patch) => ws.saveGeneralSettings(patch)}
							onopenpermissions={() => openMobileSheet('people')}
							onopenexport={() => {
								shutMobileSheet();
								void ws.openExport();
							}}
							onopentransfer={() => openMobileSheet('transfer')}
							onopensecrets={() => openMobileSheet('environment')}
							onopendomain={() => openMobileSheet('domain')}
							onopentakedown={() => openMobileSheet('takedown')}
							onopendelete={() => openMobileSheet('delete')}
						/>
					{/snippet}
				</LazyPanel>
				<button type="button" class="ws-m-row" onclick={() => openMobileSheet('people')}>
					<Icon icon={Users} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.people_title()}</span></span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				<button type="button" class="ws-m-row" onclick={() => openMobileSheet('environment')}>
					<Icon icon={KeyRound} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.env_title()}</span></span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				{#if ws.projectAdmin}
					<p class="ws-m-kicker">{m.settings_ownership()}</p>
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('transfer')}>
						<Icon icon={Users} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.settings_transfer()}</span></span>
						<Icon icon={ChevronRight} size={15} />
					</button>
					{#if ws.liveUrl}
						<button type="button" class="ws-m-row" onclick={() => openMobileSheet('takedown')}>
							<Icon icon={Globe} size={16} />
							<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.settings_takedown()}</span></span>
							<Icon icon={ChevronRight} size={15} />
						</button>
					{/if}
					<button
						type="button"
						class="ws-m-row"
						data-danger="true"
						onclick={() => openMobileSheet('delete')}
					>
						<Icon icon={Trash2} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.projects_menu_delete()}</span></span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
			</div>
		</Dialog>

		<Dialog
			open={mobileSheet === 'visibility'}
			title={m.pb_visibility_row()}
			subtitle={ws.project.name}
			size="sm"
			onclose={() => closeMobileSheet('visibility')}
		>
			<div class="ws-m-sheet-list">
				<button
					type="button"
					class="ws-m-option"
					aria-pressed={ws.showcased}
					onclick={() => data.showcase?.can_edit && void ws.setShown(true)}
				>
					<span class="ws-m-row-copy">
						<span class="ws-m-row-title">{m.pb_public()}</span>
						<span class="ws-m-row-meta">{m.pb_public_detail()}</span>
					</span>
					{#if ws.showcased}<Icon icon={Check} size={16} />{/if}
				</button>
				<button
					type="button"
					class="ws-m-option"
					aria-pressed={!ws.showcased}
					onclick={() => data.showcase?.can_edit && void ws.setShown(false)}
				>
					<span class="ws-m-row-copy">
						<span class="ws-m-row-title">{m.bshare_unlisted()}</span>
						<span class="ws-m-row-meta">{m.pb_unlisted_detail()}</span>
					</span>
					{#if !ws.showcased}<Icon icon={Check} size={16} />{/if}
				</button>
			</div>
		</Dialog>

		<Dialog
			open={mobileSheet === 'people' && Boolean(ws.people)}
			plain
			title={toolNames.people}
			subtitle={m.pb_people_sub({ name: ws.project.name, count: peopleCount })}
			onclose={() => closeMobileSheet('people')}
		>
			{#if ws.people}
				{@const people = ws.people}
				<div class="ws-m-stack">
					{#if ws.invited}
						{@const sent = ws.invited}
						<div class="ws-m-invite-banner" role="status">
							<div class="ws-m-row-copy">
								<span class="ws-m-row-title">{m.pb_invite_sent()}</span>
								<span class="ws-m-row-meta">
									{m.pb_invite_sent_to({ email: sent.email, days: inviteDays(sent.expiresAt) })}
								</span>
							</div>
							{#if sent.path}
								<Button
									variant="secondary"
									size="sm"
									onclick={() => void navigator.clipboard?.writeText(`${location.origin}${sent.path}`)}
								>
									<Icon icon={Copy} size={13} />
									<span>{m.share_copy()}</span>
								</Button>
							{/if}
						</div>
					{/if}

					{#if ws.projectAdmin}
						<form
							class="ws-m-invite-row"
							onsubmit={(event) => {
								event.preventDefault();
								openMobileSheet('invite');
							}}
						>
							<div class="ws-m-field-grow">
								<Input
									label={m.people_email()}
									type="email"
									autocomplete="email"
									bind:value={ws.inviteEmail}
									error={ws.peopleError}
								/>
							</div>
							<Button type="submit" variant="primary" size="md">
								<span>{m.pb_invite()}</span>
							</Button>
						</form>
					{/if}

					<div class="ws-m-list" role="list" aria-label={m.people_title()}>
						{#each people.people as person (person.user_id)}
							{@const roleLabel = person.is_owner
								? m.people_owner()
								: person.project_role
									? (ws.roles.find((one) => one.value === person.project_role)?.label ?? '')
									: people.access === 'org'
										? m.people_via_workspace()
										: m.people_not_added()}
							<div class="ws-m-person-row">
								<span class="ws-m-avatar" aria-hidden="true">{initialsOf(person.name)}</span>
								<div class="ws-m-row-copy">
									<span class="ws-m-row-title">{person.name}</span>
									{#if person.user_id === people.me || person.is_owner}
										<span class="ws-m-row-meta">
											{[
												person.user_id === people.me ? m.workspace_you() : null,
												person.is_owner ? m.people_started_it() : null,
											]
												.filter(Boolean)
												.join(' · ')}
										</span>
									{/if}
								</div>
								{#if ws.projectAdmin && !person.is_owner && person.user_id !== people.me}
									<button
										type="button"
										class="ws-m-role-btn"
										aria-haspopup="dialog"
										aria-label={`${roleLabel} — ${m.people_role_of({ name: person.name })}`}
										onclick={() =>
											(roleFor = {
												id: person.user_id,
												name: person.name,
												role: person.project_role ?? '',
											})}
									>
										{roleLabel}
									</button>
								{:else}
									<Badge tone="neutral">{roleLabel}</Badge>
								{/if}
							</div>
						{/each}
					</div>

					{#if ws.projectAdmin}
						<button type="button" class="ws-m-row" onclick={() => openMobileSheet('access')}>
							<Icon icon={Eye} size={16} />
							<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.people_access()}</span></span>
							<span class="ws-m-row-end">
								{people.access === 'org'
									? m.people_access_org({ workspace: ws.project.org_name })
									: m.people_access_members()}
							</span>
							<Icon icon={ChevronRight} size={15} />
						</button>
					{/if}
					<p class="ws-m-note">{m.people_note()}</p>
				</div>
			{/if}
		</Dialog>

		<Dialog
			open={roleFor !== null}
			title={m.people_role_of({ name: roleFor?.name ?? '' })}
			size="sm"
			onclose={() => (roleFor = null)}
		>
			<div class="ws-m-sheet-list">
				{#each ws.roles as role (role.value)}
					<button
						type="button"
						class="ws-m-option"
						aria-pressed={roleFor?.role === role.value}
						onclick={() => {
							const who = roleFor;
							roleFor = null;
							if (who) {
								void ws.peopleAct(
									'role',
									{ user: who.id, role: role.value },
									m.people_role_changed({ name: who.name }),
								);
							}
						}}
					>
						<span class="ws-m-row-title">{role.label}</span>
						{#if roleFor?.role === role.value}<Icon icon={Check} size={16} />{/if}
					</button>
				{/each}
				{#if roleFor?.role}
					<button
						type="button"
						class="ws-m-row"
						data-danger="true"
						onclick={() => {
							const who = roleFor;
							roleFor = null;
							if (who) removingPerson = { id: who.id, name: who.name };
						}}
					>
						<Icon icon={Trash2} size={16} />
						<span class="ws-m-row-title">{m.people_remove({ name: roleFor.name })}</span>
					</button>
				{/if}
			</div>
		</Dialog>

		<Dialog
			open={removingPerson !== null}
			title={m.people_remove({ name: removingPerson?.name ?? '' })}
			size="sm"
			onclose={() => (removingPerson = null)}
		>
			<p class="ws-m-note">{m.people_note()}</p>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="2">
					<Button variant="secondary" size="md" onclick={() => (removingPerson = null)}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button
						variant="danger"
						size="md"
						onclick={() => {
							const who = removingPerson;
							removingPerson = null;
							if (who) {
								void ws.peopleAct(
									'remove',
									{ user: who.id },
									m.people_removed({ name: who.name }),
								);
							}
						}}
					>
						<span>{m.people_remove({ name: removingPerson?.name ?? '' })}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'access'}
			title={m.people_access()}
			subtitle={ws.project.name}
			size="sm"
			onclose={() => openMobileSheet('people')}
		>
			{#if ws.people}
				{@const access = ws.people.access}
				<div class="ws-m-sheet-list">
					<button
						type="button"
						class="ws-m-option"
						aria-pressed={access === 'org'}
						onclick={() =>
							void ws
								.peopleAct('access', { access: 'org' }, m.people_access_opened())
								.then(() => openMobileSheet('people'))}
					>
						<span class="ws-m-row-title">{m.people_access_org({ workspace: ws.project.org_name })}</span>
						{#if access === 'org'}<Icon icon={Check} size={16} />{/if}
					</button>
					<button
						type="button"
						class="ws-m-option"
						aria-pressed={access === 'members'}
						onclick={() =>
							void ws
								.peopleAct('access', { access: 'members' }, m.people_access_limited())
								.then(() => openMobileSheet('people'))}
					>
						<span class="ws-m-row-title">{m.people_access_members()}</span>
						{#if access === 'members'}<Icon icon={Check} size={16} />{/if}
					</button>
				</div>
			{/if}
		</Dialog>

		<Dialog
			open={mobileSheet === 'invite'}
			title={m.pb_invite_title({ name: ws.project.name })}
			subtitle={m.pb_invite_sub()}
			onclose={() => closeMobileSheet('invite')}
		>
			<form
				id="ws-m-invite-form"
				class="ws-m-stack"
				onsubmit={(event) => {
					event.preventDefault();
					void sendMobileInvite();
				}}
			>
				<Input
					label={m.people_email()}
					type="email"
					autocomplete="email"
					bind:value={ws.inviteEmail}
					error={ws.peopleError}
				/>
				<div role="group" aria-label={m.people_invite_as()} class="ws-m-sheet-list">
					<button
						type="button"
						class="ws-m-option"
						aria-pressed={ws.inviteRole === 'build'}
						onclick={() => (ws.inviteRole = 'build')}
					>
						<span class="ws-m-row-copy">
							<span class="ws-m-row-title">{m.role_build()}</span>
							<span class="ws-m-row-meta">{m.pb_role_build_help()}</span>
						</span>
						{#if ws.inviteRole === 'build'}<Icon icon={Check} size={16} />{/if}
					</button>
					<button
						type="button"
						class="ws-m-option"
						aria-pressed={ws.inviteRole === 'prompt'}
						onclick={() => (ws.inviteRole = 'prompt')}
					>
						<span class="ws-m-row-copy">
							<span class="ws-m-row-title">{m.role_prompt()}</span>
							<span class="ws-m-row-meta">{m.pb_role_prompt_help()}</span>
						</span>
						{#if ws.inviteRole === 'prompt'}<Icon icon={Check} size={16} />{/if}
					</button>
					<button
						type="button"
						class="ws-m-option"
						aria-pressed={ws.inviteRole === 'view'}
						onclick={() => (ws.inviteRole = 'view')}
					>
						<span class="ws-m-row-copy">
							<span class="ws-m-row-title">{m.role_view()}</span>
							<span class="ws-m-row-meta">{m.pb_role_view_help()}</span>
						</span>
						{#if ws.inviteRole === 'view'}<Icon icon={Check} size={16} />{/if}
					</button>
				</div>
			</form>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="1">
					<Button
						type="submit"
						form="ws-m-invite-form"
						variant="primary"
						size="md"
						loading={ws.busyPeople}
						disabled={!ws.inviteEmail.trim()}
					>
						<span>{m.projects_send_invite()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'environment' && Boolean(ws.secrets)}
			plain
			title={toolNames.environment}
			subtitle={m.pb_env_sub({ count: ws.secrets?.secrets.length ?? 0 })}
			onclose={() => closeMobileSheet('environment')}
		>
			{#if ws.secrets}
				{@const secrets = ws.secrets}
				<div class="ws-m-stack">
					{#if secrets.secrets.length}
						<div class="ws-m-list" role="list" aria-label={m.env_title()}>
							{#each secrets.secrets as secret (secret.name)}
								<div class="ws-m-person-row">
									<div class="ws-m-row-copy">
										<span class="ws-m-row-title ws-mono">{secret.name}</span>
										<span class="ws-m-row-meta">
											{[
												m.env_updated({ when: ago(secret.updated_at, new Date()) }),
												secret.updated_by_name,
											]
												.filter(Boolean)
												.join(' · ')}
										</span>
									</div>
									{#if secrets.can_edit}
										<button
											type="button"
											class="ws-m-icon-btn"
											aria-label={m.env_remove({ name: secret.name })}
											onclick={() => (removingSecret = secret.name)}
										>
											<Icon icon={Trash2} size={16} />
										</button>
									{/if}
								</div>
							{/each}
						</div>
					{:else}
						<p class="ws-m-note">{m.env_none()}</p>
					{/if}

					{#if secrets.can_edit}
						{#if addingSecret}
							<form
								class="ws-m-stack"
								onsubmit={async (event) => {
									event.preventDefault();
									if (await ws.saveSecret()) addingSecret = false;
								}}
							>
								<Input
									label={m.env_name()}
									bind:value={ws.envName}
									autocomplete="off"
									placeholder="ADMIN_PIN"
									error={ws.envError?.field === 'name' ? ws.envError.message : undefined}
								/>
								<Input
									label={m.env_value()}
									type="password"
									bind:value={ws.envValue}
									autocomplete="off"
									error={ws.envError && ws.envError.field !== 'name' ? ws.envError.message : undefined}
								/>
								<Button
									type="submit"
									variant="primary"
									size="md"
									width="full"
									loading={ws.savingEnv}
									disabled={!ws.envName.trim() || !ws.envValue}
								>
									<span>{m.env_add()}</span>
								</Button>
							</form>
						{:else}
							<Button variant="secondary" size="md" width="full" onclick={() => (addingSecret = true)}>
								<Icon icon={Plus} size={14} />
								<span>{m.env_add()}</span>
							</Button>
						{/if}
					{/if}
					<p class="ws-m-note">{m.env_note()}</p>
				</div>
			{/if}
		</Dialog>

		<Dialog
			open={removingSecret !== null}
			title={m.env_remove({ name: removingSecret ?? '' })}
			size="sm"
			onclose={() => (removingSecret = null)}
		>
			<p class="ws-m-note">{m.env_note()}</p>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="2">
					<Button variant="secondary" size="md" onclick={() => (removingSecret = null)}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button
						variant="danger"
						size="md"
						onclick={() => {
							const target = removingSecret;
							removingSecret = null;
							if (target) void ws.removeSecret(target);
						}}
					>
						<span>{m.env_remove({ name: removingSecret ?? '' })}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'transfer'}
			title={m.transfer_title({ name: ws.project.name })}
			subtitle={m.transfer_body()}
			onclose={() => closeMobileSheet('transfer')}
		>
			<div class="ws-m-stack">
				{#if ws.targets.length}
					<div role="group" aria-label={m.transfer_to()} class="ws-m-sheet-list">
						{#each ws.targets as one (one.id)}
							<button
								type="button"
								class="ws-m-option"
								aria-pressed={ws.target === one.id}
								onclick={() => (ws.target = one.id)}
							>
								<span class="ws-m-row-copy">
									<span class="ws-m-row-title">{one.name}</span>
									{#if one.owner_name}
										<span class="ws-m-row-meta">{m.transfer_owner({ name: one.owner_name })}</span>
									{/if}
								</span>
								{#if ws.target === one.id}<Icon icon={Check} size={16} />{/if}
							</button>
						{/each}
					</div>
				{:else}
					<p class="ws-m-note">{m.transfer_none()}</p>
				{/if}
				<Input
					label={m.confirm_type_name({ name: ws.project.name })}
					bind:value={ws.confirmName}
					autocomplete="off"
					error={ws.actError ? sanitizeUiError(ws.actError, m.action_failed()) : undefined}
				/>
			</div>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="1">
					<Button
						variant="primary"
						size="md"
						loading={ws.acting}
						disabled={!ws.target || ws.confirmName.trim() !== ws.project.name}
						onclick={() =>
							void ws.act('transfer', { to: ws.target ?? '', name: ws.confirmName.trim() })}
					>
						<span>{m.transfer_send()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'takedown'}
			title={m.takedown_title({ name: ws.project.name })}
			size="sm"
			onclose={() => closeMobileSheet('takedown')}
		>
			<p class="ws-m-note">{m.pb_takedown_body()}</p>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="2">
					<Button variant="secondary" size="md" onclick={() => closeMobileSheet('takedown')}>
						<span>{m.action_cancel()}</span>
					</Button>
					<Button variant="danger" size="md" loading={ws.acting} onclick={() => void ws.act('takedown', {})}>
						<span>{m.settings_takedown()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'delete'}
			title={m.delete_title({ name: ws.project.name })}
			subtitle={m.delete_body()}
			onclose={() => closeMobileSheet('delete')}
		>
			<div class="ws-m-stack">
				<div class="ws-m-export-tip">
					<span class="ws-m-row-meta">{m.delete_export_first()}</span>
					<Button
						variant="secondary"
						size="sm"
						onclick={() => {
							shutMobileSheet();
							void ws.openExport();
						}}
					>
						<Icon icon={Download} size={13} />
						<span>{m.projects_detail_export()}</span>
					</Button>
				</div>
				<Input
					label={m.confirm_type_name({ name: ws.project.name })}
					bind:value={ws.confirmName}
					autocomplete="off"
					error={ws.actError ? sanitizeUiError(ws.actError, m.action_failed()) : undefined}
				/>
			</div>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count="1">
					<Button
						variant="danger"
						size="md"
						loading={ws.acting}
						disabled={ws.confirmName.trim() !== ws.project.name}
						onclick={() => void ws.act('delete', { name: ws.confirmName.trim() })}
					>
						<span>{m.projects_menu_delete()}</span>
					</Button>
				</div>
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'presence'}
			title={m.pb_presence_title()}
			subtitle={m.pb_presence_sub({ count: ws.peers.length + 1 })}
			onclose={() => closeMobileSheet('presence')}
		>
			<div class="ws-m-stack">
				{#each ws.peers as person (person.user_id)}
					{@const where = whereLabel(person.view, person.path, ws.where)}
					<div class="ws-m-person-row">
						<span class="ws-m-peer-dot" data-tone={peerTone(person.peer)}>{person.initials}</span>
						<div class="ws-m-row-copy">
							<span class="ws-m-row-title">{person.name}</span>
							<span class="ws-m-row-meta">{m.pb_viewing({ where })}</span>
						</div>
						<Button
							variant="primary"
							size="sm"
							ariaLabel={m.pb_follow_name({ name: person.name })}
							onclick={() => followPeer(person.user_id)}
						>
							<span>{m.presence_follow()}</span>
						</Button>
					</div>
				{/each}
				<div class="ws-m-person-row">
					<span class="ws-m-avatar" aria-hidden="true">{ws.faces[0] ?? ws.initials}</span>
					<div class="ws-m-row-copy">
						<span class="ws-m-row-title">{ws.myName}</span>
						<span class="ws-m-row-meta">
							{m.pb_you_where({
								where: whereLabel(ws.view, ws.view === 'code' ? ws.codePath : null, ws.where),
							})}
						</span>
					</div>
				</div>
			</div>
		</Dialog>
	{:else}
		<AppShell
			{railOpen}
			railLabel={m.workspace_tools()}
			spineLabel="Primary navigation"
			onBackdropClick={() => (railOpen = false)}
		>
			{#snippet spine()}
				<AppSpine
					active="projects"
					streaming={kodaMood === 'thinking'}
					unread={data.unread}
					labels={{
						appName: m.app_name(),
						home: m.nav_home(),
						chats: m.nav_chats(),
						schedule: m.nav_schedule(),
						projects: m.workspace_back(),
						inbox: m.nav_inbox(),
					}}
				>
					{#snippet profile()}
						<ProfileButton
							name={ws.myName || m.nav_account()}
							initials={ws.initials}
							onTheme={(next) => void themeCtx?.changeTheme(next)}
						/>
					{/snippet}
				</AppSpine>
			{/snippet}

			{#snippet rail()}
				<div class="ws-rail-head">
					<WorkspaceModeSwitch
						active="app"
						onSelect={(mode) => {
							if (mode === 'crew') void goto('/chats');
						}}
					/>
				</div>

				<div class="ws-rail-scroll" data-nv-scroll>
					<a href="/projects" class="ws-rail-create">
						<Icon icon={Plus} size={14} />
						<span>Create new app</span>
					</a>

					<div class="ws-switcher-wrap">
						<Popover bind:open={appSwitcherOpen} align="start" ariaLabel="Switch app">
							{#snippet trigger()}
								<button
									type="button"
									class="ws-app-card"
									aria-haspopup="dialog"
									aria-expanded={appSwitcherOpen}
									onclick={() => (appSwitcherOpen = !appSwitcherOpen)}
								>
									<Mascot agent="koda" size={20} live mood={kodaMood} />
									<span class="ws-app-card-copy">
										<span class="ws-app-card-name">{ws.project.name}</span>
										<span class="ws-app-card-meta">
											<span class="ws-app-dot" data-live={ws.liveUrl ? 'true' : undefined} aria-hidden="true"></span>
											<span class="sr-only">{ws.liveUrl ? m.workspace_live() : 'Draft'}</span>
											{#if ws.project.org_name}
												<span>{ws.project.org_name}</span>
											{/if}
											<span>{appVersionLabel}</span>
										</span>
									</span>
									<span class="ws-app-chevron" data-open={appSwitcherOpen ? 'true' : undefined} aria-hidden="true">
										<Icon icon={ChevronDown} size={14} />
									</span>
								</button>
							{/snippet}
							{#snippet content()}
								<div class="ws-switcher-menu">
									<button
										type="button"
										class="ws-switcher-option"
										data-active="true"
										onclick={() => (appSwitcherOpen = false)}
									>
										<span class="ws-app-dot" data-live={ws.liveUrl ? 'true' : undefined} aria-hidden="true"></span>
										<span class="ws-switcher-opt-name">{ws.project.name}</span>
										<span class="ws-switcher-opt-ver">{appVersionLabel}</span>
									</button>
									<div class="ws-switcher-links">
										<a href="/projects" class="ws-switcher-link" onclick={() => (appSwitcherOpen = false)}>
											<Icon icon={FolderKanban} size={13} />
											<span>View all apps</span>
										</a>
										<a href="/projects?new=1" class="ws-switcher-link" onclick={() => (appSwitcherOpen = false)}>
											<Icon icon={Plus} size={13} />
											<span>Create new app</span>
										</a>
									</div>
								</div>
							{/snippet}
						</Popover>
					</div>

					<div class="ws-rail-section">
						<span class="sr-only">Build</span>
						<div class="ws-rail-list">
							{#each railBuildViews as item (item.id)}
								<button
									type="button"
									class="ws-tool-row"
									data-active={!ws.sheet && ws.view === item.id ? 'true' : undefined}
									aria-pressed={!ws.sheet && ws.view === item.id}
									onclick={() => selectStageView(item.id)}
								>
									<Icon icon={item.icon} size={15} />
									<span>{item.label}</span>
								</button>
							{/each}
							<button
								type="button"
								class="ws-tool-row"
								aria-pressed={consoleOpen}
								onclick={toggleConsoleFromRail}
							>
								<Icon icon={SquareTerminal} size={15} />
								<span>{m.workspace_console()}</span>
								<span class="ws-tool-pill" data-open={consoleOpen ? 'true' : undefined} data-err={consoleErrorCount > 0 ? 'true' : undefined}>
									{#if consoleErrorCount > 0}
										<Icon icon={AlertTriangle} size={12} />
									{:else if consoleOpen}
										<span class="ws-pill-dot" aria-hidden="true"></span>
									{/if}
									<span>{consoleErrorCount > 0 ? consoleErrorCount : consoleLines.length}</span>
									<span class="sr-only">
										{consoleErrorCount > 0 ? 'errors' : 'lines'}
									</span>
								</span>
							</button>
						</div>
					</div>

					<div class="ws-rail-section ws-rail-section-sep">
						<span class="ws-rail-group-label">{m.ws_group_app()}</span>
						<span class="sr-only">Publish &amp; Ownership</span>
						<div class="ws-rail-list">
							{#each railAppTools as tool (tool.id)}
								<button
									type="button"
									class="ws-tool-row"
									data-active={isToolActive(tool.id) ? 'true' : undefined}
									aria-pressed={isToolActive(tool.id)}
									onclick={() => selectRailTool(tool.id)}
									onpointerenter={() => loadPanelAhead(tool.id)}
									onfocus={() => loadPanelAhead(tool.id)}
								>
									<Icon icon={tool.icon} size={15} />
									<span>{tool.label}</span>
									{#if tool.count > 0}
										<span class="ws-tool-pill">{tool.count}</span>
									{/if}
								</button>
							{/each}
						</div>
					</div>

					<div class="ws-rail-section ws-rail-section-sep">
						<span class="ws-rail-group-label">{m.ws_group_crew()}</span>
						<div class="ws-rail-list">
							{#each railCrewTools as tool (tool.id)}
								<button
									type="button"
									class="ws-tool-row"
									data-active={isToolActive(tool.id) ? 'true' : undefined}
									aria-pressed={isToolActive(tool.id)}
									onclick={() => selectRailTool(tool.id)}
									onpointerenter={() => loadPanelAhead(tool.id)}
									onfocus={() => loadPanelAhead(tool.id)}
								>
									<Icon icon={tool.icon} size={15} />
									<span>{tool.label}</span>
									{#if tool.count > 0}
										<span class="ws-tool-pill">{tool.count}</span>
									{/if}
								</button>
							{/each}
						</div>
					</div>

					<div class="ws-rail-section ws-rail-section-sep">
						<span class="ws-rail-group-label">{m.ws_group_advanced()}</span>
						<span class="sr-only">Data &amp; Ops</span>
						<div class="ws-rail-list">
							{#each railAdvancedTools as tool (tool.id)}
								<button
									type="button"
									class="ws-tool-row"
									data-active={isToolActive(tool.id) ? 'true' : undefined}
									aria-pressed={isToolActive(tool.id)}
									onclick={() => selectRailTool(tool.id)}
									onpointerenter={() => loadPanelAhead(tool.id)}
									onfocus={() => loadPanelAhead(tool.id)}
								>
									<Icon icon={tool.icon} size={15} />
									<span>{tool.label}</span>
									{#if tool.count > 0}
										<span class="ws-tool-pill">{tool.count}</span>
									{/if}
								</button>
							{/each}
						</div>
					</div>
				</div>

				<div class="ws-rail-foot">
					<button type="button" class="ws-rail-export" onclick={() => void ws.openExport()}>
						<Icon icon={Download} size={14} />
						<span>Export full repo</span>
					</button>
				</div>
			{/snippet}

			{#snippet topbar()}
				{#if !ws.sheet}
				<header
					class="ws-topbar"
					data-chat-open={chatOpen && !isSinglePaneTablet ? 'true' : 'false'}
					data-beside={ws.build && !isSinglePaneTablet ? 'true' : undefined}
					data-split-active={splitHandleActive && chatOpen ? 'true' : undefined}
					style:--ws-chat-w={`${topbarChatWidth}px`}
				>
					<div class="ws-topbar-left">
						<div class="ws-bar-who">
							<button
								type="button"
								class="ws-tools-trigger"
								data-rail-open={railOpen ? 'true' : undefined}
								aria-label="Workspace tools"
								aria-expanded={railOpen}
								onclick={() => (railOpen = !railOpen)}
							>
								<Icon icon={LayoutGrid} size={15} />
							</button>

							<Mascot agent="koda" size={20} live mood={kodaMood} />
							{#if ws.projectRenaming}
								<form class="ws-rename-form" onsubmit={submitInlineRename}>
									<input
										type="text"
										class="ws-rename-input"
										aria-label={m.projects_rename_label()}
										bind:value={renameDraft}
										onkeydown={(event) => {
											if (event.key === 'Escape') {
												event.stopPropagation();
												ws.projectRenaming = false;
											}
										}}
									/>
									<Button type="submit" variant="primary" size="sm">
										<span>{m.workspace_rename_save()}</span>
									</Button>
								</form>
							{:else}
								<button
									type="button"
									class="ws-title-btn"
									title={m.projects_rename()}
									onclick={startInlineRename}
								>
									<span class="ws-project-name">{ws.project.name}</span>
								</button>
								<span class="ws-builder-ver">{appVersionLabel}</span>
							{/if}
						</div>

						{#if !ws.projectRenaming}
							<div class="ws-topbar-actions">
								{#if !isSinglePaneTablet}
									<button
										type="button"
										class="ws-icon-mini"
										aria-label={chatOpen ? m.ws_chat_close() : m.ws_chat_open()}
										title={chatOpen ? m.ws_chat_close() : m.ws_chat_open()}
										aria-pressed={chatOpen}
										onclick={() => (chatOpen = !chatOpen)}
									>
										<Icon icon={chatOpen ? PanelLeftClose : PanelLeftOpen} size={14} />
									</button>
								{/if}
								<button
									type="button"
									class="ws-icon-mini ws-history-btn"
									aria-label="Open deployment history"
									title="Open deployment history"
									onclick={() => {
										ws.sheet = 'deployments';
										tabletPane = 'trailing';
									}}
								>
									<Icon icon={History} size={14} />
								</button>
							</div>
						{/if}
					</div>

					<div class="ws-topbar-right">
						<PreviewBar
							surface="flush"
							tabRole="radio"
							tabsAriaLabel={m.workspace_views()}
							tabLabels={{
								preview: m.workspace_preview(),
								code: m.workspace_code(),
								design: m.workspace_design(),
							}}
							tabs={['preview', 'code', 'design']}
							activeTab={ws.sheet ? null : previewBarTab}
							device={ws.device}
							showDeviceToggle={!isSinglePaneTablet && !ws.sheet && ws.view === 'preview' && Boolean(ws.frame)}
							version={`v${ws.liveNumber ?? ws.rows[0]?.version ?? ws.project.version}`}
							versions={previewBarVersions}
							showVersion={!isSinglePaneTablet && (ws.rows.length > 0 || (ws.project.version ?? 0) > 0)}
							showShare={ws.canShare}
							showExport={true}
							shareLabel={m.workspace_share()}
							exportLabel={m.workspace_export()}
							onTabChange={(next) => selectStageView(next)}
							onDeviceChange={(next) => (ws.device = next)}
							onVersion={() => {
								ws.sheet = 'deployments';
								tabletPane = 'trailing';
							}}
							onShare={ws.share}
							onExport={() => void ws.openExport()}
						>
							{#snippet trailLead()}
								{#if isSinglePaneTablet}
									<div class="ws-tablet-pane-switch">
										<Segmented
											ariaLabel="Workspace pane"
											size="sm"
											options={[
												{ value: 'leading', label: m.ws_chat() },
												{ value: 'trailing', label: 'Stage' },
											]}
											value={tabletPane}
											onchange={(next) => (tabletPane = next as 'leading' | 'trailing')}
										/>
									</div>
								{/if}
							{/snippet}
							{#snippet presence()}
								{#if ws.peers.length > 0}
									<div class="ws-bar-trail">
										<PresenceStrip
											display="avatars"
											members={presenceMembers}
											followingId={ws.following}
											ariaLabel={presenceAriaLabel}
											menuLabel={m.presence_here({ count: ws.peers.length + 1 })}
											followLabel={m.presence_follow()}
											stopFollowingLabel="Stop following"
											youLabel={m.workspace_you()}
											onFollow={(id) => (ws.following = id)}
											onStopFollow={() => (ws.following = null)}
										/>
									</div>
								{/if}
							{/snippet}
							{#snippet publishAction()}
								{#if !ws.deploy}
									<Button variant="secondary" size="sm" loading>
										<Icon icon={Rocket} size={13} />
										<span>{m.ws_publish()}</span>
									</Button>
								{:else if ws.role === 'viewer'}
									{#if ws.button.state === 'publishing'}
										<Badge tone="warn" dot>{m.ws_publishing({ elapsed: ws.button.elapsed })}</Badge>
									{:else if ws.button.state === 'idle'}
										<Badge tone="neutral">{m.ws_up_to_date()}</Badge>
									{/if}
								{:else if ws.role === 'member'}
									{#if ws.button.state === 'publishing'}
										<Badge tone="warn" dot>{m.ws_publishing({ elapsed: ws.button.elapsed })}</Badge>
									{:else if ws.mine}
										<Button variant="secondary" size="sm" onclick={() => (ws.mineOpen = true)}>
											<Icon icon={Hourglass} size={13} />
											<span>{m.publish_asked()}</span>
										</Button>
									{:else if ws.button.state === 'idle'}
										<Badge tone="neutral">{m.ws_up_to_date()}</Badge>
									{:else}
										<Button variant="primary" size="sm" loading={ws.asking} onclick={ws.askPublish}>
											<Icon icon={Rocket} size={13} />
											<span>{m.publish_ask()}</span>
										</Button>
									{/if}
								{:else if ws.button.state === 'ready'}
									<Button variant="primary" size="sm" onclick={() => (ws.confirming = true)}>
										<Icon icon={Rocket} size={13} />
										<span>{m.ws_publish()}</span>
										<span class="ws-pub-badge">{ws.button.count}</span>
									</Button>
								{:else if ws.button.state === 'publishing'}
									<Button variant="secondary" size="sm" onclick={() => (ws.confirming = true)}>
										<span class="ws-spin" aria-hidden="true"></span>
										<span class="ws-tabular">{m.ws_publishing({ elapsed: ws.button.elapsed })}</span>
									</Button>
								{:else if ws.button.state === 'failed'}
									<Button variant="danger" size="sm" onclick={() => (ws.confirming = true)}>
										<Icon icon={AlertTriangle} size={13} />
										<span>{m.ws_publish_failed()}</span>
									</Button>
								{:else if ws.button.state === 'idle'}
									<Badge tone="accent" dot>{m.ws_up_to_date()}</Badge>
								{/if}
							{/snippet}
						</PreviewBar>
					</div>
				</header>
				{/if}
			{/snippet}

			<div class="ws-split-wrap" bind:clientWidth={splitAvailWidth}>
				<SplitPane
					bind:width={chatWidth}
					min={270}
					max={620}
					defaultWidth={350}
					stageMin={360}
					mobilePane={tabletPane}
					leadingCollapsed={!isSinglePaneTablet && !chatOpen}
					onActiveChange={(active) => (splitHandleActive = active)}
					leadingLabel={m.workspace_chat()}
					trailingLabel={m.workspace_preview()}
				>
					{#snippet leading()}
						<div
							class="ws-chat-body"
							role="presentation"
							ondragover={(event) => {
								if (!event.dataTransfer?.types.includes(FILE_DRAG_TYPE)) return;
								event.preventDefault();
								event.dataTransfer.dropEffect = 'copy';
								dropping = true;
							}}
							ondragleave={(event) => {
								if (!(event.currentTarget as HTMLElement).contains(event.relatedTarget as Node)) {
									dropping = false;
								}
							}}
							ondrop={(event) => {
								const path = event.dataTransfer?.getData(FILE_DRAG_TYPE);
								dropping = false;
								if (!path) return;
								event.preventDefault();
								ws.quoteFile(path);
							}}
						>
							<ChatView
								{data}
								pane
								placeholder={compactPlaceholder || chatWidth <= 320 ? m.ws_ask_koda() : m.ws_ask_koda_long()}
								quote={ws.quote}
								onunquote={() => (ws.quote = null)}
								about={ws.canvas.about}
								onaboutremove={ws.canvas.unpick}
								onaboutsent={ws.canvas.sent}
								version={ws.project.version ?? null}
								me={ws.data.people?.me}
								onrestore={ws.viewer ? undefined : ws.restoreBefore}
								pendingAttachments={ws.pendingAttachments}
								onAttachmentsHandled={() => (ws.pendingAttachments = null)}
								onactivity={() => void ws.loadQueue()}
								onresumed={ws.handleChatResumed}
								onevent={ws.handleChatEvent}
								after={together}
								buildable={ws.project.status === 'planning' && !ws.viewer && !ws.build}
								build={ws.build}
							/>
							{#if dropping}
								<div class="ws-drop-overlay">
									<p class="ws-drop-label">{m.code_drop_here()}</p>
								</div>
							{/if}
						</div>
					{/snippet}

					{#snippet trailing()}
						<div class="ws-stage-col">
							{#if ws.sheet}
								<section
									bind:this={inlinePanelEl}
									class="ws-inline-panel"
									aria-label={toolNames[ws.sheet]}
									tabindex="-1"
									data-nv-scroll
								>
									<div class="ws-inline-head">
										<div class="ws-inline-title-wrap">
											<button
												type="button"
												class="ws-tools-trigger"
												data-rail-open={railOpen ? 'true' : undefined}
												aria-label="Workspace tools"
												aria-expanded={railOpen}
												onclick={() => (railOpen = !railOpen)}
											>
												<Icon icon={LayoutGrid} size={15} />
											</button>
											<h2 class="ws-inline-title">{toolNames[ws.sheet]}</h2>
										</div>
										<div class="ws-inline-acts">{@render pageActs(ws.sheet)}</div>
										<button
											type="button"
											class="ws-inline-close"
											aria-label={m.action_close()}
											onclick={closeDesktopSheet}
										>
											<Icon icon={X} size={16} />
										</button>
									</div>

									<div class="ws-inline-body" data-fills={FILLS_THE_PAGE.has(ws.sheet) ? '' : undefined}>
										{#if ws.sheet === 'deployments'}
											<LazyPanel name="deployments">
												{#snippet children(DeploymentsPanel)}
													<DeploymentsPanel
														available={ws.deploy?.available ?? true}
						loading={!ws.deploy && !ws.deployFailed}
						unreachable={ws.deployFailed}
														liveUrl={ws.liveUrl}
														shownUrl={ws.shownUrl}
														rows={ws.rows}
														nextNumber={ws.nextNumber}
														role={ws.role}
														running={runningPublish}
						publishData={publishData}
														cancelling={ws.cancellingPublish}
														{failure}
														rollingBackId={ws.rollingBack ?? null}
														onPublish={() => (ws.confirming = true)}
														onStopPublish={(id) => void ws.cancelPublish(id)}
														onRollback={(id) => void ws.rollBack(id)}
														onFixFailure={fixPublishFailure}
														onRetry={ws.retryDeploy}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'issues'}
											<LazyPanel name="issues">
												{#snippet children(IssuesPanel)}
													<IssuesPanel
														columns={ws.board}
														loading={!ws.board && !ws.boardFailed}
														failed={ws.boardFailed}
														timeZone={ws.time.timeZone}
														now={ws.now}
														onMove={(num, col, index) => void ws.moveIssue(num, col, index)}
														onRetryIssue={(num) => void ws.retryIssue(num)}
														onRetryLoad={() => void ws.loadBoard()}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'domain' && ws.address}
											<LazyPanel name="domain">
												{#snippet children(DomainSeoPanel)}
													<DomainSeoPanel
														mode="domain"
														address={ws.address}
														ownDomains={ws.ownDomains}
														liveUrl={ws.liveUrl}
														timeZone={ws.time.timeZone}
														renaming={ws.renaming}
														bind:subdomainName={ws.name}
														subdomainCheck={ws.check}
														savingSubdomain={ws.saving}
														bind:newDomain={ws.newDomain}
														domainBusy={ws.domainBusy}
														domainError={ws.domainError}
														removingDomain={ws.removingDomain}
														onStartRenaming={ws.startRenaming}
														onCancelRenaming={() => (ws.renaming = false)}
														onSubdomainInput={ws.checkSoon}
														onPickSuggestion={(picked) => {
															ws.name = picked;
															ws.checkSoon(picked);
														}}
														onSaveSubdomain={() => void ws.saveName()}
														onAddDomain={async (hostname) => {
															if (await ws.domainAction('domainAdd', hostname)) ws.newDomain = '';
														}}
														onCheckDomain={(hostname) => void ws.domainAction('domainCheck', hostname)}
														onMakePrimary={(hostname) =>
															void ws.domainAction(
																'domainPrimary',
																hostname,
																m.domain_primary_done({ hostname }),
															)}
														onRequestRemoveDomain={(hostname) => (ws.removingDomain = hostname)}
														onConfirmRemoveDomain={async (hostname) => {
															if (
																await ws.domainAction(
																	'domainRemove',
																	hostname,
																	m.domain_removed({ hostname }),
																)
															) {
																ws.removingDomain = null;
															}
														}}
														onCancelRemoveDomain={() => (ws.removingDomain = null)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'branding'}
											<LazyPanel name="branding">
												{#snippet children(BrandingPanel)}
													<BrandingPanel
														bind:tabTitle={ws.seoTitle}
														bind:faviconUrl={ws.brandingFaviconUrl}
														bind:linkTitle={ws.seoOgTitle}
														bind:linkDescription={ws.seoOgDescription}
														bind:linkImageUrl={ws.seoOgImageUrl}
														bind:themeMode={ws.brandingTheme}
														bind:accentColor={ws.brandingAccent}
														bind:showBadge={ws.brandingShowBadge}
														canHideBadge={ws.brandingCanHideBadge}
														planName={ws.brandingPlanName}
														fallbackTitle={ws.project.name}
														fallbackDescription={ws.project.description ?? ''}
														previewHost={ws.liveUrl
															? ws.liveUrl.replace(/^https?:\/\//, '')
															: (ws.address?.hostname ?? 'your-app.nomi.app')}
														canEdit={ws.canEditSeo}
														loading={ws.brandingLoading}
														failed={ws.brandingFailed}
														saving={ws.brandingSaving}
														iconUploading={ws.brandingIconUploading}
														bannerUploading={ws.seoUploading}
														onRetry={() => void ws.loadBranding()}
														onUploadIcon={(file) => void ws.uploadBrandingIcon(file)}
														onRemoveIcon={() => void ws.removeBrandingIcon()}
														onUploadBanner={(file) => void ws.uploadSeoBanner(file)}
														onRemoveBanner={() => void ws.removeSeoBanner()}
														onSave={(payload) => void ws.saveBranding(payload)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'seo'}
											<LazyPanel name="seo">
												{#snippet children(SeoAuditPanel)}
													<SeoAuditPanel
														overview={ws.seoAudit}
														loading={ws.seoAuditLoading}
														failed={ws.seoAuditFailed}
														canEdit={ws.canEditSeo}
														onRetry={() => void ws.loadSeoAudit()}
														onRunAudit={() => void ws.runSeoAudit()}
														onAskKoda={(check) => {
															chatOpen = true;
															ws.askKodaToFixSeoCheck(check);
														}}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'media'}
											<LazyPanel name="media">
												{#snippet children(FilesMediaPanel)}
													<FilesMediaPanel
														bind:this={mediaPanel}
														media={ws.mediaList}
														loading={ws.mediaLoading}
														failed={ws.mediaFailed}
														canEdit={ws.canEditSeo}
														onRetry={() => void ws.loadMedia(ws.mediaFolder)}
														onOpenFolder={(folder) => void ws.loadMedia(folder)}
														onUpload={(files) => void ws.uploadMediaFiles(files)}
														onCreateFolder={(name) => ws.createMediaFolder(name)}
														onDelete={(ids) => void ws.deleteMediaItems(ids)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'email'}
											<LazyPanel name="email">
												{#snippet children(EmailPanel)}
													<EmailPanel
														projectId={ws.project.id}
														overview={ws.emailOverview}
														loading={ws.emailLoading}
														failed={ws.emailFailed}
														busy={ws.emailBusy}
														canEdit={ws.canEditSeo}
														onRetry={() => void ws.loadEmail()}
														onRefresh={() => void ws.loadEmail()}
														onAddIdentity={(kind, value) => ws.addEmailIdentity(kind, value)}
														onVerifyIdentity={(id) => void ws.verifyEmailIdentity(id)}
														onRemoveIdentity={(id) => void ws.removeEmailIdentity(id)}
														onSendEmail={(input) => ws.sendProjectEmail(input)}
														onAddSuppression={(email, reason) => ws.addEmailSuppression(email, reason)}
														onRemoveSuppression={(id) => void ws.removeEmailSuppression(id)}
														onImportSuppressions={(csv) => ws.importEmailSuppressions(csv)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'showcase'}
											<LazyPanel name="showcase">
												{#snippet children(ShowcasePanel)}
													<ShowcasePanel
														showcase={ws.showcaseDetail ?? data.showcase}
														fallbackName={ws.project.name}
														loading={ws.showcaseLoading}
														failed={ws.showcaseFailed}
														saving={ws.showcaseSaving}
														uploading={ws.showcaseUploading}
														onRetry={() => void ws.loadShowcaseDetail()}
														onSave={(input) => ws.saveShowcaseDetail(input)}
														onUploadScreenshot={(file) => void ws.uploadShowcaseScreenshot(file)}
														onRemoveScreenshot={(shotId) => void ws.removeShowcaseScreenshot(shotId)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'analytics'}
											<LazyPanel name="analytics">
												{#snippet children(AnalyticsPanel)}
													<AnalyticsPanel
														analytics={ws.analyticsData}
														range={ws.analyticsRange}
														loading={ws.analyticsLoading}
														failed={ws.analyticsFailed}
														onRetry={() => void ws.loadAnalytics(ws.analyticsRange)}
														onRangeChange={(next) => void ws.loadAnalytics(next)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'roadmap'}
											<LazyPanel name="roadmap">
												{#snippet children(RoadmapPanel)}
													<RoadmapPanel
														data={ws.roadmapData}
														loading={ws.roadmapLoading}
														failed={ws.roadmapFailed}
														busy={ws.roadmapBusy}
														canEdit={ws.canEditSeo}
														onretry={() => void ws.loadRoadmap()}
														oncreateinitiative={(input) => ws.createRoadmapInitiative(input)}
														onupdateinitiative={(id, patch) => ws.updateRoadmapInitiative(id, patch)}
														ondeleteinitiative={(id) => ws.deleteRoadmapInitiative(id)}
														oncreatemilestone={(initId, title) => ws.createRoadmapMilestone(initId, title)}
														onupdatemilestone={(msId, patch) => ws.updateRoadmapMilestone(msId, patch)}
														ondeletemilestone={(msId) => ws.deleteRoadmapMilestone(msId)}
														onaskkoda={(init, ms) => {
															chatOpen = true;
															ws.askKodaToBuildMilestone(init, ms);
														}}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'personalize'}
											<LazyPanel name="personalize">
												{#snippet children(PersonalizePanel)}
													<PersonalizePanel
														data={ws.personalizeData}
														loading={ws.personalizeLoading}
														failed={ws.personalizeFailed}
														savingScope={ws.personalizeSaving}
														canEdit={ws.canEditSeo}
														onretry={() => void ws.loadPersonalize()}
														onsave={(scope, content) => ws.savePersonalize(scope, content)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'skills'}
											<LazyPanel name="skills">
												{#snippet children(SkillsPanel)}
													<SkillsPanel
														bind:this={skillsPanel}
														data={ws.skillsData}
														loading={ws.skillsLoading}
														failed={ws.skillsFailed}
														busy={ws.skillsBusy}
														canEdit={ws.canEditSeo}
														onretry={() => void ws.loadSkills()}
														oncreate={(input) => ws.createSkill(input)}
														onupdate={(id, patch) => ws.updateSkill(id, patch)}
														ondelete={(id) => ws.deleteSkill(id)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'memory'}
											<LazyPanel name="memory">
												{#snippet children(MemoryPanel)}
													<MemoryPanel
														data={ws.memoryDocsData}
														loading={ws.memoryDocsLoading}
														failed={ws.memoryDocsFailed}
														saving={ws.memorySaving}
														history={ws.memoryHistory}
														historyLoading={ws.memoryHistoryLoading}
														canEdit={ws.canEditSeo}
														onretry={() => void ws.loadMemoryDocs()}
														oncreate={(scope, filename) => ws.createMemoryDoc(scope, filename)}
														onsave={(docId, content) => ws.saveMemoryDoc(docId, content)}
														ondelete={(docId) => ws.deleteMemoryDoc(docId)}
														onloadhistory={(docId) => ws.loadMemoryHistory(docId)}
														onrestore={(docId, revId) => ws.restoreMemoryDoc(docId, revId)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'usage'}
											<LazyPanel name="usage">
												{#snippet children(MonitorUsagePanel)}
													<MonitorUsagePanel
														mode="usage"
														usage={ws.usage}
														usageLoading={ws.usageLoading}
														usageFailed={ws.usageFailed}
														onUsageMonthChange={(month) => void ws.loadUsage(month)}
														onRetryUsage={() => void ws.loadUsage(ws.usageMonth)}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'database'}
											<LazyPanel name="database">
												{#snippet children(DatabaseStudio)}
													<DatabaseStudio
														projectId={ws.project.id}
														source={ws.dbSource}
														published={Boolean(ws.liveUrl)}
														canRead={ws.canRead}
														section={ws.dbSection}
														database={ws.database}
														dbLoading={ws.dbLoading}
														relay={ws.relay}
														relayLoading={ws.relayLoading}
														relayRetrying={ws.relayRetrying}
														dbAutoconfiguring={ws.dbAutoconfiguring}
														editingRows={ws.editingRows}
														browsed={ws.browsed}
														dbKey={ws.dbKey}
														querySql={ws.querySql}
														queryRunning={ws.queryRunning}
														queryResult={ws.queryResult}
														queryError={ws.queryError}
														onSourceChange={ws.setDatabaseSource}
														onSectionChange={(next) => (ws.dbSection = next)}
														onTableSelect={ws.selectDatabaseTable}
														onToggleEdit={() => (ws.editingRows = !ws.editingRows)}
														onSaveCell={ws.saveCell}
														onRefresh={() => void ws.refreshDatabase()}
														onRetryRelay={() => void ws.retryRelay()}
														onAutoconfigDevDb={() => void ws.autoconfigDevDatabase()}
														onQuerySqlChange={(sql) => (ws.querySql = sql)}
														onRunQuery={(sql) => void ws.runQuery(sql)}
														onOpenTableInQuery={ws.openTableInQuery}
														onOpenSecrets={() => (ws.sheet = 'environment')}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'hosting'}
											<LazyPanel name="hosting">
												{#snippet children(HostingPanel)}
													<HostingPanel
														map={ws.hosting?.map ?? null}
														loading={!ws.hosting && !ws.hostingFailed}
														failed={ws.hostingFailed}
														onPublish={ws.role === 'admin' && !runningPublish && (ws.deploy?.available ?? false) ? () => (ws.confirming = true) : undefined}
														onRetry={() => void ws.loadHosting()}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'settings'}
											<LazyPanel name="settings">
												{#snippet children(AppMoreSettingsPanel)}
													<AppMoreSettingsPanel
														data={ws.generalSettings}
														loading={ws.generalSettingsLoading}
														failed={ws.generalSettingsFailed}
														saving={ws.generalSettingsSaving}
														canEdit={ws.canEditSeo}
														canAdmin={ws.projectAdmin}
														published={Boolean(ws.liveUrl)}
														onretry={() => void ws.loadGeneralSettings()}
														onsave={(patch) => ws.saveGeneralSettings(patch)}
														onopenpermissions={() => (ws.sheet = 'people')}
														onopenexport={() => void ws.openExport()}
														onopentransfer={() => {
															ws.sheet = 'people';
															ws.openDialog('transfer');
														}}
														onopensecrets={() => (ws.sheet = 'environment')}
														onopendomain={() => (ws.sheet = 'domain')}
														onopentakedown={() => {
															ws.sheet = 'people';
															ws.openDialog('takedown');
														}}
														onopendelete={() => {
															ws.sheet = 'people';
															ws.openDialog('delete');
														}}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'people'}
											<LazyPanel name="people">
												{#snippet children(TeamSettingsPanel)}
													<TeamSettingsPanel
														mode="people"
														projectId={ws.project.id}
														projectName={ws.project.name}
														orgName={ws.project.org_name}
														liveUrl={ws.liveUrl}
														shownUrl={ws.shownUrl}
														fileCount={ws.project.files.length}
														deployCount={ws.rows.length}
														people={ws.people}
														secretsCount={ws.secrets ? ws.secrets.secrets.length : null}
														showcased={ws.showcased}
														canEditShowcase={Boolean(data.showcase?.can_edit)}
														projectAdmin={ws.projectAdmin}
														bind:inviteEmail={ws.inviteEmail}
														bind:inviteRole={ws.inviteRole}
														peopleError={ws.peopleError ?? null}
														busyPeople={ws.busyPeople}
														invited={ws.invited}
														activeDialog={ws.dialog}
														targets={ws.targets}
														bind:targetQuery={ws.targetQuery}
														bind:selectedTarget={ws.target}
														bind:confirmName={ws.confirmName}
														bind:renameName={ws.renameName}
														acting={ws.acting}
														actError={ws.actError ?? null}
														onOpenPeople={() => (ws.sheet = 'people')}
														onOpenSecrets={() => (ws.sheet = 'environment')}
														onToggleShowcase={data.showcase ? (next) => void ws.setShown(next) : undefined}
														onInviteSubmit={(email, role) =>
															void ws.peopleAct('invite', { email, role }, m.people_invited({ email }))}
														onChangeRole={(userId, role, name) =>
															void ws.peopleAct('role', { user: userId, role }, m.people_role_changed({ name }))}
														onRemovePerson={(userId, name) =>
															void ws.peopleAct('remove', { user: userId }, m.people_removed({ name }))}
														onAccessChange={(access) =>
															void ws.peopleAct(
																'access',
																{ access },
																access === 'members' ? m.people_access_limited() : m.people_access_opened(),
															)}
														onOpenDialog={(which) => ws.openDialog(which)}
														onCloseDialog={() => (ws.dialog = null)}
														onTargetQueryChange={(q) => {
															clearTimeout(ws.findTimer);
															ws.findTimer = setTimeout(() => void ws.findTargets(q.trim()), 300);
														}}
														onSubmitRename={(name) => void ws.act('rename', { name })}
														onSubmitTransfer={(to, name) => void ws.act('transfer', { to, name })}
														onSubmitTakedown={() => void ws.act('takedown', {})}
														onSubmitDelete={(name) => void ws.act('delete', { name })}
													/>
												{/snippet}
											</LazyPanel>
										{:else if ws.sheet === 'environment'}
											<LazyPanel name="environment">
												{#snippet children(SecretsPanel)}
													<SecretsPanel
														secrets={ws.secrets}
														bind:envName={ws.envName}
														bind:envValue={ws.envValue}
														envError={ws.envError ?? null}
														saving={ws.savingEnv}
														onSave={ws.saveSecret}
														onRemove={(name) => void ws.removeSecret(name)}
													/>
												{/snippet}
											</LazyPanel>
										{/if}
									</div>
								</section>
							{:else}
								{#if ws.followed}
									<div class="ws-follow-slot">
										<PresenceStrip
											display="banner"
											members={presenceBannerMembers}
											followingId={ws.following}
											followingLabel="Following"
											stopFollowingLabel="Stop following"
											onStopFollow={() => (ws.following = null)}
										/>
									</div>
								{/if}

								<div class="ws-stage-main">
									{#if ws.view === 'design'}
										{#if ws.hasDesign || ws.soraActivity?.active}
											{#await import('$lib/design/DesignStudio.svelte') then { default: DesignStudio }}
												<DesignStudio
													sessionId={ws.project.session_id}
													directions={data.design?.directions ?? null}
													previews={data.design?.previews ?? []}
													feedback={data.design?.feedback ?? []}
													approval={data.design?.approval ?? null}
							appExists={data.design?.app_exists ?? false}
													soraActivity={ws.soraActivity}
													followFocus={ws.followedDesignFocus}
													onfocuschange={(focus) => untrack(() => ws.reportDesignFocus(focus))}
													onuserinteract={() => {
														if (ws.following) ws.following = null;
													}}
													embedded={true}
													onrefresh={async () => {
														await invalidate('app:workspace-project');
													}}
												/>
											{/await}
										{:else}
											<div class="ws-stage-empty">
												<StateBanner
													kind="empty"
													title={ws.buildingOrPublished
														? m.workspace_no_design_artifact_title()
														: m.workspace_no_design_title()}
													detail={ws.buildingOrPublished
														? m.workspace_no_design_artifact_body()
														: m.workspace_no_design_body()}
												/>
											</div>
										{/if}
									{:else if ws.view === 'code'}
										{#if (ws.project.files.length && ws.codePath) || ws.canEditCode}
											<CodeBrowser
												tree={ws.tree}
												path={ws.codePath ?? ''}
												meta={codeMeta}
												lines={ws.codeText === null ? [] : (ws.codeLines ?? plainLines(ws.codeText))}
												editable={ws.canEditCode}
												content={ws.codeText}
												binary={ws.codeBinary}
												saving={ws.codeSaving}
												followLine={ws.followedCodeLine}
												followName={ws.followed?.name ?? null}
												followTone={ws.followed?.peer === 2 ? 'orange' : 'teal'}
												cursors={stageCursors}
												onOpen={(index) => {
													const entry = ws.tree[index];
													if (entry && entry.kind !== 'folder') ws.openFile(entry.path);
												}}
												onAskFile={() => ws.codePath && ws.quoteFile(ws.codePath)}
												onAskLines={ws.askAbout}
												onSave={ws.saveFile}
												onCreate={ws.createFile}
												onDelete={ws.deleteFile}
												onImportFiles={ws.importFiles}
												onImportUrl={ws.importFromUrl}
												onImportGit={ws.importFromGit}
												onFocusLine={ws.reportCodeLine}
											/>
										{:else}
											<div class="ws-stage-empty">
												<StateBanner
													kind="empty"
													title={m.workspace_no_files_title()}
													detail={m.workspace_no_files_body()}
												/>
											</div>
										{/if}
									{:else if ws.view === 'terminal' && ws.runtime}
										<div class="ws-stage-term">
											<BuildConsole
												open={true}
												lines={consoleLines}
												title={m.workspace_console()}
												emptyLabel={m.sandbox_terminal_empty()}
												onCopy={() => {}}
												onClear={consoleLines.length ? () => (consoleClearedAt = consoleRawLines.length) : undefined}
												onFix={ws.sandboxPhase === 'failed' ? () => ws.askToFix() : undefined}
											/>
										</div>
									{:else}
										<CanvasStage panel={ws.canvas.mode === 'edit' ? editPanel : undefined} bar={ws.frame ? canvasBar : undefined}>
											<PreviewStage
												title={ws.project.name}
												frameUrl={ws.frame}
												live={ws.liveStage}
												shownUrl={ws.sandboxOn
													? ws.onDevice
														? m.device_preview_shown()
														: m.workspace_preview_sandbox()
													: ws.shownUrl}
												openUrl={ws.sandboxOn ? null : ws.liveUrl}
												liveLabel={ws.liveUrl ? m.workspace_live() : undefined}
												sandboxOn={ws.stageOn}
												sandboxPhase={ws.stagePhase}
												creating={ws.creating}
												sandboxLog={ws.runtime?.log ?? ''}
												error={ws.stageError}
												bind:device={ws.device}
												mobileLayout={false}
												showAddressBar={Boolean(ws.frame || ws.sandboxOn)}
												showDeviceSwitch={false}
												reloadKey={ws.reloads}
												deviceLink={ws.deviceLink}
												cursors={stageCursors}
												followSync={previewFollowSync}
												emptyTitle={ws.sandboxAllowanceExceeded ? m.sandbox_allowance_title() : undefined}
												emptyDetail={ws.sandboxAllowanceExceeded ? m.sandbox_allowance_body() : ws.project.status === 'building' ? m.workspace_nothing_building() : m.workspace_nothing_body()}
												path={ws.previewFocus.path}
												onNavigate={ws.goToPage}
												onReload={() => void reloadPreview()}
												onRetry={() => void ws.retrySandbox()}
												onAskToFix={ws.sandboxOn ? ws.askToFix : undefined}
												onUseDevice={ws.useDevice}
												onPointerTrack={handlePreviewPointerTrack}
												bind:frame={ws.previewFrame}
												onFrameLoading={ws.frameLoading}
												onFrameLoaded={ws.canvas.loaded}
												onPreviewMessage={ws.reportPreviewMessage}
												overlay={onTheApp}
											/>
										</CanvasStage>
									{/if}
								</div>

								{#if hasConsole(ws.view)}
									<div class="ws-console-dock">
										<BuildConsole
											bind:open={consoleOpen}
											lines={consoleLines}
											title={m.workspace_console()}
											emptyLabel={m.sandbox_terminal_empty()}
											onCopy={() => {}}
											onClear={consoleLines.length ? () => (consoleClearedAt = consoleRawLines.length) : undefined}
											onFix={ws.sandboxPhase === 'failed' ? () => ws.askToFix() : undefined}
										/>
									</div>
								{/if}
							{/if}
						</div>
					{/snippet}
				</SplitPane>
			</div>
		</AppShell>
	{/if}

	<ShareDialog
		bind:open={ws.sharingToTry}
		name={ws.project.name}
		closedBy={ws.tryLink?.closed_by ?? null}
		make={ws.makeTryLink}
		turnOff={ws.closeTryLink}
		language={getLocale()}
		timeZone={ws.time.timeZone}
		touch={touch.current}
		onhelp={() => helpDraft.fill({ text: '', project: { id: ws.project.id, name: ws.project.name } })}
		onclose={() => (ws.sharingToTry = false)}
	/>

	<VersionHistory
		bind:open={ws.versionsOpen}
		load={ws.loadVersions}
		busy={ws.asks.some((ask) => ask.state === 'running')}
		canChange={!ws.viewer}
		language={getLocale()}
		timeZone={ws.time.timeZone}
		onrestore={ws.goBack}
		onclose={() => (ws.versionsOpen = false)}
	/>

	<PublishDialog
		bind:open={ws.confirming}
		name={ws.project.name}
		address={ws.liveUrl ? ws.shownUrl : null}
		newAddress={ws.newAddress}
		lastFailed={ws.button.state === 'failed'}
		load={ws.checkBeforePublish}
		publish={ws.startPublish}
		running={ws.button.state === 'publishing' ? { elapsed: ws.button.elapsed, preparing: ws.button.preparing, step: runningPublish?.step } : null}
		data={publishData}
		stopping={ws.cancellingPublish}
		onstop={() => void ws.cancelPublish()}
		language={getLocale()}
		onclose={() => (ws.confirming = false)}
	/>

	<PublishShareExportDialogs
		projectId={ws.project.id}
		projectName={ws.project.name}
		liveUrl={ws.liveUrl}
		shownUrl={ws.shownUrl}
		shareOpen={ws.sharing}
		sharePreview={ws.sharePreview}
		showcased={ws.showcased}
		canEditShowcase={Boolean(data.showcase?.can_edit)}
		onCloseShare={() => (ws.sharing = false)}
		onToggleShowcase={data.showcase ? (next) => void ws.setShown(next) : undefined}
		onEditSeo={ws.canEditSeo
			? () => {
					ws.sharing = false;
					if (phone.current) openMobileSheet('seo');
					else ws.sheet = 'seo';
				}
			: undefined}
		onInvitePeople={ws.people && ws.projectAdmin
			? () => {
					ws.sharing = false;
					if (phone.current) openMobileSheet('invite');
					else ws.sheet = 'people';
				}
			: undefined}
		exportOpen={ws.exporting}
		exportSummary={ws.summary}
		exportLoading={ws.exporting && !ws.summary}
		onCloseExport={() => (ws.exporting = false)}
		onDownloadZip={() => (location.href = `/projects/${ws.project.id}/export`)}
		onOpenGithubPush={() => {
			ws.exporting = false;
			ws.pushError = undefined;
			ws.pushing = true;
		}}
		githubPushOpen={ws.pushing}
		bind:repo={ws.repo}
		bind:createRepo={ws.createRepo}
		bind:privateRepo={ws.privateRepo}
		pushError={ws.pushError ?? null}
		pushing={ws.sendingPush}
		onCloseGithubPush={() => (ws.pushing = false)}
		onPushGithub={() => void ws.push()}
	/>

	<Dialog
		open={ws.mineOpen && Boolean(ws.mine)}
		title={m.publish_request_mine_title()}
		subtitle={m.publish_request_mine_body()}
		size="sm"
		onclose={() => (ws.mineOpen = false)}
	>
		{#if ws.mine}
			<p class="ws-mine-meta">
				{requestMeta(ws.mine, ws.deploy?.unpublished_changes ?? null, ws.time.timeZone)}
			</p>
		{/if}
		{#snippet footer()}
			<div class="ws-m-sheet-foot" data-count="2">
				<Button variant="secondary" size="sm" onclick={() => (ws.mineOpen = false)}>
					<span>{m.publish_request_keep()}</span>
				</Button>
				<Button
					variant="danger"
					size="sm"
					loading={Boolean(ws.mine) && ws.answering === ws.mine?.id}
					onclick={() => ws.mine && void ws.answerRequest(ws.mine, 'cancel')}
				>
					<span>{m.publish_request_cancel()}</span>
				</Button>
			</div>
		{/snippet}
	</Dialog>
</div>

<style>
	.ws-root {
		display: flex;
		width: 100%;
		height: var(--viewport-height, 100dvh);
		min-width: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-rail);
		color: var(--nv-text);
		-webkit-tap-highlight-color: transparent;
	}

	.ws-root[data-mobile='true'] {
		position: relative;
		background: var(--nv-bg);
	}

	.ws-rail-head {
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		padding: 0 12px;
	}

	.ws-rail-scroll {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 4px 12px 8px;
	}

	.ws-rail-create {
		display: flex;
		height: 32px;
		width: 100%;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
		text-decoration: none;
		box-shadow: var(--nv-specular);
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-rail-create:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ws-switcher-wrap {
		position: relative;
		width: 100%;
	}

	.ws-switcher-wrap :global(.nv-pop-wrap) {
		display: flex;
		width: 100%;
	}

	.ws-switcher-wrap :global(.nv-pop-panel) {
		min-width: 100%;
		width: 100%;
		border-radius: 11px;
		border: 1px solid var(--nv-border-strong);
		padding: 8px;
	}

	.ws-app-card {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 8px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-app-card:hover {
			background: var(--nv-surface);
			border-color: var(--nv-border-strong);
		}
	}

	.ws-app-chevron {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	@media (prefers-reduced-motion: no-preference) {
		.ws-app-chevron {
			transition: transform var(--nv-dur-fast) var(--nv-ease-out);
		}
	}

	.ws-app-chevron[data-open='true'] {
		transform: rotate(180deg);
	}

	.ws-switcher-menu {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ws-switcher-option,
	.ws-switcher-link {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 8px;
		padding: 8px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		text-decoration: none;
		text-align: start;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.ws-switcher-option[data-active='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 500;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-switcher-option:hover,
		.ws-switcher-link:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ws-switcher-opt-name {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ws-switcher-opt-ver {
		flex-shrink: 0;
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ws-switcher-links {
		display: flex;
		flex-direction: column;
		gap: 4px;
		margin-top: 4px;
		padding-top: 4px;
		border-top: 1px solid var(--nv-border);
	}

	.ws-app-card-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.ws-app-card-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ws-app-card-meta {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 4px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ws-app-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
	}

	.ws-app-dot[data-live='true'] {
		background: var(--nv-accent);
	}

	.ws-rail-section {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ws-rail-section-sep {
		padding-top: 12px;
		border-top: 1px solid var(--nv-border);
	}

	.ws-rail-group-label {
		padding: 0 8px 4px;
		font-size: var(--nv-text-sm);
		font-weight: 400;
		color: var(--nv-text-3);
	}

	.ws-rail-list {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.ws-tool-row {
		display: flex;
		width: 100%;
		align-items: center;
		gap: 8px;
		padding: 4px 8px;
		min-height: 32px;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.ws-tool-row[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 500;
		box-shadow: var(--nv-specular);
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-tool-row:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ws-tool-pill {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		margin-inline-start: auto;
		padding: 0 8px;
		min-height: 20px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.ws-tool-pill[data-open='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ws-tool-pill[data-err='true'] {
		background: color-mix(in oklab, var(--nv-danger) 14%, transparent);
		color: var(--nv-danger);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ws-pill-dot {
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.ws-rail-foot {
		padding: 8px 12px 4px;
		flex-shrink: 0;
	}

	.ws-rail-export {
		display: flex;
		width: 100%;
		height: 36px;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-rail-export:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface);
			color: var(--nv-text);
		}
	}

	.ws-topbar {
		position: relative;
		z-index: 50;
		box-sizing: border-box;
		display: grid;
		grid-template-columns: calc(var(--ws-chat-w, 350px) + 1px) minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
		height: var(--nv-topbar-h);
		min-height: 52px;
		flex-shrink: 0;
		align-items: stretch;
		gap: 0;
		padding: 0;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
		min-width: 0;
	}

	.ws-topbar[data-chat-open='false'] {
		grid-template-columns: auto minmax(0, 1fr);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(12px);
	}

	.ws-topbar[data-chat-open='false'] .ws-topbar-left {
		border-inline-end: 0;
		background: transparent;
	}

	.ws-topbar[data-chat-open='false'] .ws-topbar-left::after {
		display: none;
	}

	.ws-topbar[data-chat-open='false'] .ws-topbar-right {
		background: transparent;
		backdrop-filter: none;
	}

	.ws-topbar-left {
		position: relative;
		box-sizing: border-box;
		display: flex;
		height: 100%;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 12px 0 16px;
		border-inline-end: 1px solid var(--nv-border);
		background: var(--nv-bg);
		transition: border-color var(--nv-dur-fast) ease;
	}

	.ws-topbar-left::after {
		position: absolute;
		inset-block: 0 -1px;
		inset-inline-end: -2px;
		width: 2px;
		content: '';
		background: transparent;
		pointer-events: none;
		z-index: 5;
		transition: background var(--nv-dur-fast) ease;
	}

	.ws-topbar[data-split-active='true'] .ws-topbar-left {
		border-inline-end-color: var(--nv-accent);
	}

	.ws-topbar[data-split-active='true'] .ws-topbar-left::after {
		background: var(--nv-accent);
	}

	.ws-bar-who {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 4px;
	}

	.ws-topbar-actions {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}

	.ws-builder-ver {
		display: inline-flex;
		height: 20px;
		align-items: center;
		flex-shrink: 0;
		padding: 0 8px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.ws-icon-mini {
		display: inline-flex;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-icon-mini:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ws-topbar-right {
		box-sizing: border-box;
		display: flex;
		height: 100%;
		min-width: 0;
		align-items: center;
		padding: 0;
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(12px);
	}

	.ws-bar-trail {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		min-width: 0;
		flex-shrink: 0;
	}

	.ws-bar-trail :global(.ps-trigger) {
		padding: 0;
	}

	.ws-bar-trail :global(.ps-stack) {
		gap: 8px;
	}

	.ws-tools-trigger {
		display: none;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	.ws-tools-trigger[data-rail-open='false'] {
		display: inline-flex;
	}

	.ws-split-wrap {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		overflow: hidden;
	}

	.ws-title-btn {
		display: inline-flex;
		min-width: 0;
		max-width: 190px;
		align-items: center;
		padding: 4px;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-title-btn:hover {
			background: var(--nv-surface);
			border-color: var(--nv-border);
		}
	}

	.ws-project-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		letter-spacing: -0.01em;
	}

	.ws-rename-form {
		display: flex;
		flex: 1;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ws-rename-input {
		height: 30px;
		flex: 1;
		min-width: 0;
		width: auto;
		padding: 0 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	@media (max-width: 768px), (pointer: coarse) {
		.ws-rename-input {
			font-size: 16px;
		}
	}

	.ws-tabular {
		font-variant-numeric: tabular-nums;
	}

	.ws-pub-badge {
		padding: 0 8px;
		border-radius: var(--nv-r-pill);
		background: oklch(0 0 0 / 0.18);
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
	}

	.ws-spin {
		width: 13px;
		height: 13px;
		flex-shrink: 0;
		border-radius: 50%;
		border: 2px solid currentColor;
		border-inline-end-color: transparent;
		opacity: 0.85;
	}

	@media (prefers-reduced-motion: no-preference) {
		.ws-spin {
			animation: ws-spin 0.8s linear infinite;
		}
	}

	@keyframes ws-spin {
		to {
			rotate: 1turn;
		}
	}

	.ws-inline-panel {
		--page-gutter: 32px;
		--page-width: 1080px;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		overscroll-behavior: contain;
		scrollbar-gutter: stable both-edges;
		background: var(--nv-bg);
		outline: none;
	}

	.ws-inline-head,
	.ws-inline-body {
		box-sizing: border-box;
		width: 100%;
		max-width: calc(var(--page-width) + 2 * var(--page-gutter));
		margin-inline: auto;
	}

	.ws-inline-head {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 40px var(--page-gutter) 0;
	}

	.ws-inline-title-wrap {
		display: flex;
		min-width: 0;
		min-height: 36px;
		flex: 1;
		align-items: center;
		gap: 12px;
	}

	.ws-inline-title {
		margin: 0;
		font-size: 24px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 32px;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.ws-inline-acts {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
	}

	.ws-inline-close {
		display: none;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid transparent;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-inline-close:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ws-inline-body {
		display: flex;
		flex: 1 0 auto;
		flex-direction: column;
		gap: 16px;
		padding: 24px var(--page-gutter) 40px;
	}

	.ws-inline-body[data-fills] {
		min-height: 480px;
		flex: 1 1 0;
	}

	.ws-chat-body :global(.overflow-y-auto),
	.ws-m-chat-pane :global(.overflow-y-auto) {
		padding-bottom: 24px;
	}

	.ws-chat-body :global(.overscroll-none)::before,
	.ws-m-chat-pane :global(.overscroll-none)::before {
		position: absolute;
		inset-inline: 0;
		bottom: 100%;
		height: 20px;
		background: linear-gradient(to top, var(--nv-bg), transparent);
		pointer-events: none;
		content: '';
	}

	.ws-m-chat-pane :global(.overscroll-none) {
		padding-bottom: env(safe-area-inset-bottom, 0px);
	}

	.ws-chat-body {
		position: relative;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.ws-drop-overlay {
		position: absolute;
		inset: 8px;
		z-index: 20;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		border: 2px dashed var(--nv-accent);
		background: var(--nv-accent-soft);
		pointer-events: none;
	}

	.ws-drop-label {
		margin: 0;
		font-size: var(--nv-text-body);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ws-stage-col {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-rail);
	}

	.ws-follow-slot {
		flex-shrink: 0;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-stage-main {
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.ws-stage-term {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		padding: 0;
		overflow: auto;
		overscroll-behavior: contain;
	}

	.ws-stage-empty {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		padding: 20px;
		overflow: auto;
		overscroll-behavior: contain;
		align-items: center;
		justify-content: center;
	}

	.ws-console-dock {
		flex-shrink: 0;
		padding: 0;
		border-top: 0;
		background: transparent;
	}

	.ws-about,
	.ws-away {
		padding-top: 8px;
	}

	.ws-together {
		display: flex;
		width: 100%;
		min-width: 0;
		flex-direction: column;
		gap: 12px;
		padding-top: 8px;
	}

	.ws-fail-wrap {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ws-fail-lead {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.5;
		color: var(--nv-text);
	}

	.ws-fail-card {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-danger) 35%, var(--nv-border));
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
	}

	.ws-fail-body {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px 16px;
	}

	.ws-fail-head {
		display: flex;
		align-items: center;
		gap: 8px;
		flex-wrap: wrap;
	}

	.ws-fail-ic {
		display: inline-flex;
		color: var(--nv-danger);
	}

	.ws-fail-title {
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ws-fail-reason {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
		overflow-wrap: anywhere;
	}

	.ws-fail-meta {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ws-fail-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	@container (max-width: 300px) {
		.ws-fail-foot {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.ws-fail-foot :global(.nv-btn) {
			width: 100%;
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.ws-fail-foot {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.ws-fail-foot :global(.nv-btn) {
			width: 100%;
			min-height: 44px;
			border-radius: var(--nv-r-md);
			font-size: var(--nv-text-control);
		}
	}

	.ws-mine-meta {
		margin: 0;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ws-m-follow {
		flex-shrink: 0;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-m-nav {
		display: flex;
		min-height: 52px;
		flex-shrink: 0;
		align-items: center;
		gap: 8px;
		padding: 4px 8px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
		min-width: 0;
	}

	.ws-m-icon-btn {
		display: inline-flex;
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-icon-btn:not(:disabled):active {
		transform: scale(0.96);
		background: var(--nv-surface-2);
	}

	.ws-m-id {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.ws-m-title {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1.25;
		color: var(--nv-text);
	}

	.ws-mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
	}

	.ws-m-status {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 4px;
		min-width: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ws-m-status > span:last-child {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ws-m-trail {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 4px;
	}

	.ws-m-pub,
	.ws-m-pill {
		display: inline-flex;
		min-height: 44px;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		font-size: var(--nv-text-control);
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-pub {
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.ws-m-pill {
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.ws-m-pill[data-danger='true'] {
		border-color: color-mix(in oklab, var(--nv-danger) 45%, var(--nv-border));
		color: var(--nv-danger);
	}

	.ws-m-pub:not(:disabled):active,
	.ws-m-pill:not(:disabled):active {
		transform: scale(0.96);
	}

	.ws-m-switch {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 4px;
		padding: 4px;
		border-radius: var(--nv-r-md);
		border: 0;
		background: var(--nv-surface-2);
	}

	.ws-m-switch-btn {
		display: inline-flex;
		min-height: 36px;
		align-items: center;
		justify-content: center;
		gap: 8px;
		border: 1px solid transparent;
		border-radius: calc(var(--nv-r-md) - 4px);
		background: transparent;
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		font-weight: 500;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			box-shadow var(--nv-dur-fast) ease;
	}

	.ws-m-switch-btn[data-active='true'] {
		border-color: var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: var(--nv-weight-medium, 500);
		box-shadow: var(--nv-specular), var(--nv-shadow-card);
	}

	.ws-m-preview-dot {
		width: 6px;
		height: 6px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.ws-m-presence-btn {
		display: inline-flex;
		min-width: 44px;
		height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		gap: 4px;
		padding: 0 4px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		cursor: pointer;
		touch-action: manipulation;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-presence-btn:active {
		transform: scale(0.96);
	}

	.ws-m-peer-dot,
	.ws-m-avatar {
		display: inline-flex;
		width: 28px;
		height: 28px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ws-m-peer-dot[data-tone='teal'] {
		border-color: color-mix(in oklab, var(--nv-accent) 45%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.ws-m-peer-dot[data-tone='orange'] {
		border-color: color-mix(in oklab, var(--nv-warn) 45%, transparent);
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.ws-m-chat-pane {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.ws-m-chat-pane[data-hidden='true'] {
		display: none;
	}

	.ws-m-preview-pane {
		position: relative;
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.ws-m-preview-pane[data-peek] {
		position: absolute;
		inset: 0 auto auto 0;
		width: 100%;
		height: 100%;
		clip-path: inset(0 0 calc(100% - var(--peek-height)) 0 round calc(var(--nv-r-sm) / var(--peek-scale)));
		pointer-events: none;
		transform-origin: 0 0;
	}

	.ws-m-preview-pane[data-peek='away'] {
		visibility: hidden;
	}

	.ws-m-picked {
		display: flex;
		min-height: 44px;
		flex: 1 0 100%;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
	}

	.ws-m-picked :global(.nv-btn) {
		min-height: 44px;
	}

	.ws-m-float {
		position: relative;
		z-index: 5;
		height: 0;
		flex-shrink: 0;
	}

	.ws-m-tools-btn {
		position: absolute;
		right: max(16px, env(safe-area-inset-right, 0px));
		bottom: max(16px, env(safe-area-inset-bottom, 0px));
		display: grid;
		width: 48px;
		height: 48px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-pill);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
		cursor: pointer;
		touch-action: manipulation;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-tools-btn:active {
		transform: scale(0.97);
	}

	.ws-m-ask-wrap {
		display: flex;
		flex-shrink: 0;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		padding: 8px 12px max(12px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-m-ask-wrap[data-empty] {
		padding: 0 0 env(safe-area-inset-bottom, 0px);
		border-top: 0;
	}

	.ws-m-edit {
		display: flex;
		min-height: 0;
		max-height: 46%;
		flex-shrink: 0;
		border-top: 1px solid var(--nv-border);
	}

	.ws-m-ask-btn {
		display: flex;
		min-width: 0;
		flex: 1;
		min-height: 46px;
		align-items: center;
		gap: 12px;
		padding: 0 16px;
		border-radius: var(--nv-r-xl);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
		text-align: start;
		box-shadow: var(--nv-shadow-float);
		cursor: pointer;
		pointer-events: auto;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition: transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-ask-btn:not(:disabled):active {
		transform: scale(0.96);
	}

	.ws-m-scroll {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 16px 16px max(24px, env(safe-area-inset-bottom, 0px));
	}

	.ws-m-pad {
		padding: 16px;
	}

	.ws-m-design-wrap {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.ws-m-kicker {
		margin: 8px 0 0;
		font-size: var(--nv-text-sm);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text-3);
	}

	.ws-m-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		line-height: 1.5;
		color: var(--nv-text-3);
	}

	.ws-m-list,
	.ws-m-sheet-list,
	.ws-m-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ws-m-row,
	.ws-m-option {
		display: flex;
		width: 100%;
		min-height: 46px;
		align-items: center;
		gap: 12px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease;
	}

	.ws-m-row[data-danger='true'] {
		color: var(--nv-danger);
	}

	.ws-m-option[aria-pressed='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
	}

	.ws-m-row-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.ws-m-row-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.ws-m-row-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-body);
		font-weight: 500;
	}

	.ws-m-row-meta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		overflow-wrap: anywhere;
	}

	.ws-m-row-end {
		flex-shrink: 0;
		max-width: 140px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ws-m-person-row {
		display: flex;
		min-height: 50px;
		align-items: center;
		gap: 12px;
		padding: 8px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ws-m-role-btn {
		display: inline-flex;
		min-height: 44px;
		align-items: center;
		padding: 0 8px;
		border: 0;
		background: transparent;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-2);
		text-decoration: underline;
		text-underline-offset: 2px;
		cursor: pointer;
	}

	.ws-m-invite-banner,
	.ws-m-export-tip {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.ws-m-invite-row {
		display: flex;
		align-items: flex-end;
		gap: 8px;
	}

	.ws-m-field-grow {
		min-width: 0;
		flex: 1;
	}

	.ws-m-sheet-foot {
		display: grid;
		flex-shrink: 0;
		width: 100%;
		grid-auto-flow: column;
		grid-auto-columns: minmax(0, 1fr);
		gap: 8px;
		padding-top: 8px;
	}

	.ws-m-sheet-foot[data-count='1'] {
		grid-template-columns: minmax(0, 1fr);
	}

	.ws-m-sheet-foot :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.ws-m-file-stage {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
	}

	.ws-m-code-scroll {
		min-height: 0;
		flex: 1;
		overflow: auto;
		overscroll-behavior: contain;
		touch-action: pan-x pan-y;
		padding: 8px 0;
		background: var(--nv-bg);
	}

	.ws-m-code-block {
		display: flex;
		flex-direction: column;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.6;
	}

	.ws-m-code-row {
		display: flex;
		align-items: stretch;
		min-height: 36px;
		padding-inline-end: 16px;
	}

	.ws-m-code-row[data-selected='true'] {
		background: var(--nv-accent-soft);
	}

	.ws-m-ln-btn {
		display: inline-flex;
		min-width: 44px;
		min-height: 36px;
		flex-shrink: 0;
		align-items: center;
		justify-content: flex-end;
		padding: 0 12px 0 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-family: inherit;
		font-size: inherit;
		font-variant-numeric: tabular-nums;
		cursor: pointer;
		user-select: none;
		-webkit-user-select: none;
	}

	.ws-m-code-text {
		display: flex;
		align-items: center;
		white-space: pre;
		color: var(--nv-text);
	}

	.ws-m-code-dock {
		flex-shrink: 0;
		padding: 12px 16px max(16px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ws-m-log-box {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 16px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		line-height: 1.55;
		overflow-x: auto;
	}

	.ws-m-log-line {
		white-space: pre;
		color: var(--nv-text-2);
	}

	.ws-m-build-bar {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		flex-direction: column;
		gap: 8px;
		flex-shrink: 0;
		padding: 8px 12px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 94%, transparent);
		backdrop-filter: blur(12px);
		min-width: 0;
	}

	.ws-m-build-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		min-width: 0;
	}

	.ws-m-build-id {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 8px;
	}

	.ws-m-back-btn {
		display: inline-flex;
		min-width: 44px;
		min-height: 44px;
		margin-inline-start: -8px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
	}

	.ws-m-tool-btn {
		display: inline-flex;
		min-width: 44px;
		min-height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-tool-btn:not(:disabled):active {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		transform: scale(0.96);
	}

	.ws-m-pub-num {
		display: inline-flex;
		min-width: 17px;
		height: 17px;
		padding: 0 4px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		background: oklch(0 0 0 / 0.18);
		font-size: 11px;
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	.ws-m-seg-row {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ws-m-seg-row .ws-m-switch {
		flex: 1;
		min-width: 0;
	}

	.ws-m-seg-row:has(.ws-m-presence-btn) .ws-m-switch {
		grid-template-columns: repeat(2, auto);
	}

	.ws-m-console-btn {
		position: relative;
		display: inline-flex;
		width: 44px;
		height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-md);
		border: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		transition:
			background var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-console-btn:not(:disabled):active {
		transform: scale(0.96);
	}

	.ws-m-console-btn[data-open='true'] {
		background: var(--nv-surface);
		box-shadow: inset 0 0 0 1px var(--nv-border-strong);
		color: var(--nv-text);
	}

	.ws-m-console-btn[data-err='true'] {
		box-shadow: inset 0 0 0 1px color-mix(in oklab, var(--nv-danger) 40%, var(--nv-border));
		color: var(--nv-danger);
	}

	.ws-m-console-count {
		position: absolute;
		top: 4px;
		right: 4px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 16px;
		height: 16px;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-danger);
		color: var(--nv-accent-ink);
		font-size: 10px;
		font-weight: var(--nv-weight-medium, 500);
		line-height: 1;
		font-variant-numeric: tabular-nums;
	}

	.ws-m-console-dot {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 6px;
		height: 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
	}

	.ws-m-console-dock {
		flex-shrink: 0;
		padding: 0;
		border-top: 0;
		background: transparent;
	}

	.ws-m-sheet-backdrop {
		position: fixed;
		inset: 0;
		z-index: 90;
		display: flex;
		align-items: flex-end;
		background: var(--nv-scrim);
		opacity: 1;
	}

	.ws-m-sheet {
		display: flex;
		width: 100%;
		max-height: 85dvh;
		flex-direction: column;
		gap: 12px;
		padding: 12px 16px max(20px, env(safe-area-inset-bottom, 0px));
		border-radius: 20px 20px 0 0;
		border-top: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
		touch-action: pan-y;
		transform: translateY(0);
	}

	.ws-m-sheet[data-swiping='true'] {
		transition: none;
	}

	@media (prefers-reduced-motion: no-preference) {
		.ws-m-sheet-backdrop {
			transition: opacity var(--nv-dur-base) var(--nv-ease-out);
		}

		.ws-m-sheet {
			transition: transform 280ms var(--nv-ease-drawer, var(--nv-ease-out));
		}

		@starting-style {
			.ws-m-sheet-backdrop {
				opacity: 0;
			}

			.ws-m-sheet {
				transform: translateY(100%);
			}
		}
	}

	.ws-m-sheet-grab {
		width: 36px;
		height: 4px;
		margin: 0 auto;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-border-strong);
	}

	.ws-m-sheet-head {
		display: flex;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;
	}

	.ws-m-sheet-id {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 0;
	}

	.ws-m-sheet-title {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: var(--nv-weight-medium, 500);
		color: var(--nv-text);
	}

	.ws-m-sheet-sub {
		margin: 0;
		font-size: var(--nv-text-meta);
		font-variant-numeric: tabular-nums;
		color: var(--nv-text-3);
	}

	.ws-m-sheet-x {
		display: inline-flex;
		width: 44px;
		height: 44px;
		margin-inline-end: -8px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-sheet-x:not(:disabled):active {
		transform: scale(0.96);
		background: var(--nv-surface-2);
	}

	.ws-m-sheet-scroll {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 16px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding-bottom: 20px;
		mask-image: linear-gradient(to bottom, oklch(0 0 0) 0, oklch(0 0 0) calc(100% - 20px), transparent 100%);
	}

	.ws-m-sheet-group {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.ws-m-tools-grid {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 8px;
	}

	.ws-m-tool-tile {
		position: relative;
		display: flex;
		min-height: 62px;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 12px 8px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12px;
		font-weight: 500;
		text-align: center;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-m-tool-tile:not(:disabled):active {
		transform: scale(0.96);
	}

	.ws-m-tool-tile[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: var(--nv-weight-medium, 500);
	}

	.ws-m-tile-pill {
		position: absolute;
		top: 6px;
		right: 6px;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 10px;
		font-weight: var(--nv-weight-medium, 500);
		font-variant-numeric: tabular-nums;
	}

	@media (max-width: 360px) {
		.ws-m-build-bar {
			padding: 8px 12px 12px;
		}

		.ws-m-seg-row:has(.ws-m-presence-btn) .ws-m-switch-btn :global(svg) {
			display: none;
		}

		.ws-m-back-btn {
			min-width: 34px;
			margin-inline-start: -8px;
		}

		.ws-m-tool-btn,
		.ws-m-pub,
		.ws-m-pill {
			height: 38px;
			min-height: 38px;
		}

		.ws-m-tool-btn {
			width: 38px;
			min-width: 38px;
		}

		.ws-m-pub {
			padding: 0 8px;
			gap: 4px;
			font-size: 12.5px;
		}

		.ws-m-pub-lbl {
			position: absolute;
			width: 1px;
			height: 1px;
			margin: -1px;
			padding: 0;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
	}

	@media (max-width: 340px) {
		.ws-m-sheet {
			padding: 8px 12px max(12px, env(safe-area-inset-bottom, 0px));
			gap: 8px;
		}

		.ws-m-sheet-scroll {
			gap: 8px;
			padding-bottom: 8px;
			mask-image: none;
		}

		.ws-m-sheet-group {
			gap: 4px;
		}

		.ws-m-kicker {
			margin-top: 4px;
		}

		.ws-m-tools-grid {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 8px;
		}

		.ws-m-tool-tile {
			min-height: 52px;
			padding: 8px;
			gap: 4px;
		}

		.ws-m-tool-tile:last-child:nth-child(odd) {
			grid-column: 1 / -1;
			flex-direction: row;
			gap: 8px;
		}

		.ws-m-tool-tile:last-child:nth-child(odd) .ws-m-tile-pill {
			top: 50%;
			right: 12px;
			transform: translateY(-50%);
		}
	}

	.ws-tablet-pane-switch {
		display: inline-flex;
	}

	@media (max-width: 1023px) {
		.ws-tools-trigger,
		.ws-inline-close {
			display: inline-flex;
		}

		.ws-inline-panel {
			--page-gutter: 20px;
			scrollbar-gutter: auto;
		}

		.ws-inline-head {
			padding-top: 20px;
		}

		.ws-title-btn {
			max-width: 130px;
		}
	}

	@media (max-width: 900px) {
		.ws-topbar-left {
			padding: 0 8px;
			gap: 8px;
		}

		.ws-title-btn,
		.ws-builder-ver,
		.ws-history-btn {
			display: none;
		}
	}

	@media (max-width: 840px) {
		.ws-topbar:not([data-beside]) {
			display: flex;
			align-items: center;
			justify-content: space-between;
			gap: 8px;
			padding: 0 8px;
			background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
			backdrop-filter: blur(12px);
		}

		.ws-topbar:not([data-beside]) .ws-topbar-left {
			flex: 0 1 auto;
			padding: 0;
			border-inline-end: 0;
			background: transparent;
		}

		.ws-topbar:not([data-beside]) .ws-topbar-right {
			flex: 1;
			padding: 0;
			background: transparent;
			backdrop-filter: none;
		}

		.ws-topbar-right :global(.pb-shell[data-surface='flush'] .pb-right) {
			gap: 4px;
		}

		.ws-topbar-right :global(.pb-shell[data-surface='flush'] .pb-presence) {
			margin-inline-end: 0;
		}
	}
</style>
