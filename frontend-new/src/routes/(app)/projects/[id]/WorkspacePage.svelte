<script lang="ts">
	import '$lib/ui/tokens.css';
	import { tick, untrack } from 'svelte';
	import {
		Activity,
		AlertTriangle,
		Check,
		ChevronDown,
		ChevronLeft,
		ChevronRight,
		Code,
		Coins,
		Copy,
		Database,
		Download,
		Ellipsis,
		Eye,
		FileCode,
		FileText,
		Folder,
		Globe,
		History,
		Hourglass,
		KeyRound,
		Link,
		MessageSquare,
		Palette,
		Plus,
		Rocket,
		Search,
		Settings,
		Share2,
		SquareKanban,
		SquareTerminal,
		Trash2,
		Users,
		X,
	} from '@lucide/svelte';
	import { goto, invalidate, replaceState } from '$app/navigation';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getThemeContext, setThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/toasts';
	import { fromChat } from '$lib/projects/fromChat';
	import { terminalLines } from '$lib/projects/terminal';
	import { initials as initialsOf, whereLabel } from '$lib/projects/peers';
	import { requestMeta } from '$lib/projects/asks';
	import { ago } from '$lib/adapters/time';
	import { phoneView } from '$lib/phone.svelte';
	import ChatView from '$lib/chat/ChatView.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Toast, { type ToastEntry } from '$lib/ui/primitives/Toast.svelte';
	import BuildConsole, { type ConsoleLine } from '$lib/ui/blocks/BuildConsole.svelte';
	import MilestoneCard from '$lib/ui/blocks/MilestoneCard.svelte';
	import PresenceStrip, {
		type PresenceMember,
		type PresenceTone,
	} from '$lib/ui/blocks/PresenceStrip.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import SplitPane from './components/SplitPane.svelte';
	import PreviewStage, {
		type PreviewFollowSync,
		type PreviewStageCursor,
	} from './components/PreviewStage.svelte';
	import CodeBrowser, {
		FILE_DRAG_TYPE,
		type CodeBrowserCursor,
		type CodeLine,
	} from './components/CodeBrowser.svelte';
	import TurnQueueTray, {
		type TurnPublishRequest,
		type TurnQueueAsk,
	} from './components/TurnQueueTray.svelte';
	import DatabaseStudio from './DatabaseStudio.svelte';
	import DeploymentsPanel, { type RunningPublishInfo } from './panels/DeploymentsPanel.svelte';
	import MonitorUsagePanel from './panels/MonitorUsagePanel.svelte';
	import IssuesPanel from './panels/IssuesPanel.svelte';
	import DomainSeoPanel from './panels/DomainSeoPanel.svelte';
	import SecretsPanel from './panels/SecretsPanel.svelte';
	import TeamSettingsPanel from './panels/TeamSettingsPanel.svelte';
	import PublishShareExportDialogs from './panels/PublishShareExportDialogs.svelte';
	import { sanitizeUiError } from './panels/plainError';
	import {
		failedPublish,
		phoneTree,
		publishPill,
		settledLive,
		type PhonePill,
		type PhoneSheet,
	} from './phone';
	import { Workspace, type PaneView, type ToolSheet } from './workspace.svelte';
	import type { PageData } from './$types';

	type WorkspaceData = Exclude<PageData, { kind: 'presentation' } | { kind: 'video' }>;
	type MobileScreen = 'code' | 'file' | 'terminal' | 'log' | 'design';

	type Props = {
		data: WorkspaceData;
		themeOverride?: 'dark' | 'light' | 'system';
	};

	let { data, themeOverride }: Props = $props();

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
	const theme = $derived<'dark' | 'light'>(
		rawTheme === 'light' || rawTheme === 'dark' ? rawTheme : systemLight ? 'light' : 'dark',
	);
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

	const ws = new Workspace(() => data);
	const phone = phoneView(untrack(() => Boolean(data.phone)));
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

	let chatWidth = $state(350);
	let tabletPane = $state<'leading' | 'trailing'>('leading');
	let dropping = $state(false);
	let consoleOpen = $state(false);
	let consoleClearedAt = $state(0);
	let versionsOpen = $state(false);
	let renameDraft = $state('');
	let drawerEl = $state<HTMLElement>();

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
			next === 'seo' ||
			next === 'monitor' ||
			next === 'usage' ||
			next === 'database' ||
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
				} else if (asked.open === 'share' && ws.liveUrl) {
					shutMobileSheet();
					ws.sharing = true;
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
				else if (asked.open === 'share' && ws.liveUrl) ws.sharing = true;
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
			void tick().then(() => drawerEl?.focus());
		}
	});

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
	const runningPublish = $derived<RunningPublishInfo | null>(
		(() => {
			const row = ws.deploy?.publishes.find(
				(one) => one.environment === 'production' && one.status === 'running',
			);
			if (!row) return null;
			return {
				id: row.id,
				version: row.version,
				elapsed: ws.button.state === 'publishing' ? ws.button.elapsed : '',
			};
		})(),
	);

	const statusBadgeTone = $derived<'accent' | 'warn' | 'neutral'>(
		ws.status.tone === 'accent' ? 'accent' : ws.status.tone === 'warning' ? 'warn' : 'neutral',
	);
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

	const desktopTools = $derived(
		[
			...(ws.deploy ? [{ id: 'deployments' as ToolSheet, label: m.workspace_deployments(), icon: History }] : []),
			{ id: 'issues' as ToolSheet, label: m.workspace_issues(), icon: SquareKanban },
			...(data.address ? [{ id: 'domain' as ToolSheet, label: m.workspace_domain(), icon: Link }] : []),
			{ id: 'seo' as ToolSheet, label: m.workspace_seo(), icon: Search },
			...(ws.deploy ? [{ id: 'monitor' as ToolSheet, label: m.workspace_monitor(), icon: Activity }] : []),
			{ id: 'usage' as ToolSheet, label: m.workspace_usage(), icon: Coins },
			...(data.database ? [{ id: 'database' as ToolSheet, label: m.workspace_database(), icon: Database }] : []),
			{ id: 'settings' as ToolSheet, label: m.project_settings(), icon: Settings },
		],
	);

	const stageViewOptions = $derived(
		ws.paneViews.map((id) => ({
			value: id,
			label:
				id === 'preview'
					? m.workspace_preview()
					: id === 'design'
						? m.workspace_design()
						: id === 'code'
							? m.workspace_code()
							: m.workspace_terminal(),
		})),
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
			name: m.presence_you({ name: ws.myName }),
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

	const trayAsks = $derived<TurnQueueAsk[]>(
		ws.line.map((ask, index) => ({
			id: ws.asks[index]?.id ?? `ask-${index}`,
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

	const activeSheetMeta = $derived.by<{ title: string; icon: typeof Settings } | null>(() => {
		if (!ws.sheet) return null;
		switch (ws.sheet) {
			case 'deployments':
				return { title: m.workspace_deployments(), icon: History };
			case 'issues':
				return { title: m.workspace_issues(), icon: SquareKanban };
			case 'domain':
				return { title: m.workspace_domain(), icon: Link };
			case 'seo':
				return { title: m.seo_sheet_title(), icon: Search };
			case 'monitor':
				return { title: m.workspace_monitor(), icon: Activity };
			case 'usage':
				return { title: m.workspace_usage(), icon: Coins };
			case 'database':
				return { title: m.workspace_database(), icon: Database };
			case 'people':
				return { title: m.people_title(), icon: Users };
			case 'environment':
				return { title: m.env_title(), icon: KeyRound };
			case 'settings':
				return { title: m.project_settings(), icon: Settings };
		}
	});

	const mobileTab = $derived<'chat' | 'preview'>(ws.workspaceView === 'chat' ? 'chat' : 'preview');
	const mobileKind = $derived(ws.site ? m.pb_kind_site() : m.pb_kind_app());
	const mobileStatusLine = $derived(
		ws.liveUrl && ws.liveNumber ? m.pb_live_deploy({ number: ws.liveNumber }) : ws.status.label,
	);
	const mobileChanges = $derived(ws.button.state === 'ready' ? ws.button.count : 0);
	const ownDomain = $derived(
		ws.ownDomains.find((one) => one.primary) ?? ws.ownDomains[0] ?? null,
	);
	const peopleCount = $derived(
		ws.people?.people.filter((one) => one.project_role || one.is_owner).length ?? 0,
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
		publishPill(ws.button, ws.role, Boolean(ws.mine), {
			onpublish: () => (ws.confirming = true),
			onask: () => void ws.askPublish(),
			onopen: () => (ws.mineOpen = true),
			asking: ws.asking,
		}),
	);
	const mobileHereText = $derived(
		ws.peers.length === 1
			? m.pb_here({
					name: ws.peers[0].name,
					where: whereLabel(ws.peers[0].view, ws.peers[0].path, ws.where),
				})
			: ws.peers.length > 1
				? m.pb_here_many({
						name: ws.peers[0].name,
						count: ws.peers.length - 1,
						where: whereLabel(ws.peers[0].view, ws.peers[0].path, ws.where),
					})
				: '',
	);
	const mobileToastEntries = $derived<ToastEntry[]>(
		toasts.items.map((item) => ({
			id: item.id,
			title: item.title,
			detail: item.detail,
			tone: item.kind === 'error' ? 'danger' : item.kind === 'info' ? 'info' : 'ok',
		})),
	);

	function isToolActive(id: ToolSheet): boolean {
		if (ws.sheet === id) return true;
		return id === 'settings' && (ws.sheet === 'people' || ws.sheet === 'environment');
	}

	function closeDesktopSheet() {
		if (ws.sheet === 'people' || ws.sheet === 'environment') {
			ws.sheet = 'settings';
			return;
		}
		ws.sheet = null;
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
		if (!ws.sandboxOn && !ws.liveUrl) await invalidate('app:workspace-project');
		ws.reloads += 1;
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
		if (
			phone.current ||
			!ws.sheet ||
			ws.dialog ||
			ws.removingDomain ||
			ws.confirming ||
			ws.sharing ||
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

<svelte:window
	onmessage={(event) => ws.reportPreviewMessage(event.data)}
	onkeydown={handleWindowKeyDown}
/>
<svelte:head><title>{ws.project.name} · {m.app_name()}</title></svelte:head>

{#snippet together()}
	{#if liveCard || failure || trayRequests.length > 0 || trayAsks.length > 1}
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
					m.pb_failed_step({ step: failure.step }),
					failure.elapsed,
				]
					.filter(Boolean)
					.join(' · ')}
				<div class="ws-fail-wrap">
					<p class="ws-fail-lead">
						{failure.live
							? m.pb_failed_said_live({ step: failure.step, number: failure.live })
							: m.pb_failed_first({ step: failure.step })}
					</p>
					<div class="ws-fail-card" role="alert">
						<div class="ws-fail-body">
							<div class="ws-fail-head">
								<span class="ws-fail-ic" aria-hidden="true">
									<Icon icon={AlertTriangle} size={15} />
								</span>
								<strong class="ws-fail-title">{m.pb_build_failed()}</strong>
								<Badge tone="danger">{failure.step}</Badge>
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
				role={workspaceRole}
				requests={trayRequests}
				myRequest={null}
				canAskPublish={false}
				answeringId={ws.answering}
				collapsibleMobile={false}
				onFirst={(index) => void ws.letFirst(index)}
				onRemove={ws.viewer ? undefined : (index) => void ws.removeAsk(index)}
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

<div class="ws-root" data-nv-root data-theme={theme} data-mobile={phone.current ? 'true' : undefined}>
	{#if phone.current}
		<Toast items={mobileToastEntries} />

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
					<h1 class="ws-m-title">{m.workspace_terminal()}</h1>
					<p class="ws-m-status"><span>{m.sandbox_terminal_run()}</span></p>
				</div>
			</header>
			<div class="ws-m-scroll" data-nv-scroll>
				<BuildConsole
					open={true}
					lines={consoleLines}
					title={m.sandbox_terminal_run()}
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
						<span>{m.pb_read_only()}</span>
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
			<header class="ws-m-nav">
				<button
					type="button"
					class="ws-m-icon-btn"
					aria-label={m.mobile_back()}
					onclick={() => void goto('/projects')}
				>
					<Icon icon={ChevronLeft} size={20} />
				</button>
				<div class="ws-m-id">
					<h1 class="ws-m-title">{ws.project.name}</h1>
					<p class="ws-m-status">
						<span class="ws-m-dot" data-live={ws.liveUrl ? 'true' : undefined} aria-hidden="true"></span>
						<span>{mobileStatusLine}</span>
					</p>
				</div>
				<div class="ws-m-trail">
					{#if mobilePill.kind === 'ready'}
						<button
							type="button"
							class="ws-m-pub"
							aria-haspopup="dialog"
							onclick={mobilePill.onpublish}
						>
							<Icon icon={Rocket} size={14} />
							<span>{m.pb_publish_count({ count: mobilePill.count })}</span>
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
								<Icon icon={AlertTriangle} size={14} />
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
							class="ws-m-icon-btn"
							aria-label={m.publish_ask()}
							disabled={mobilePill.busy}
							onclick={mobilePill.onask}
						>
							<Icon icon={Rocket} size={18} />
						</button>
					{:else if mobilePill.kind === 'asked'}
						<button
							type="button"
							class="ws-m-icon-btn"
							aria-label={m.publish_asked()}
							aria-haspopup="dialog"
							onclick={mobilePill.onopen}
						>
							<Icon icon={Hourglass} size={18} />
						</button>
					{/if}
					<button
						type="button"
						class="ws-m-icon-btn"
						aria-label={m.project_options()}
						aria-haspopup="dialog"
						onclick={() => openMobileSheet('tools')}
					>
						<Icon icon={Ellipsis} size={20} />
					</button>
				</div>
			</header>

			<div class="ws-m-switch-wrap">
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
						<Icon icon={MessageSquare} size={15} />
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
						<Icon icon={Eye} size={15} />
						<span>{m.ws_preview()}</span>
						{#if mobileChanges > 0}
							<span class="ws-m-count">{mobileChanges}</span>
						{/if}
					</button>
				</div>
			</div>

			{#if ws.peers.length > 0}
				<div class="ws-m-presence-strip">
					<button
						type="button"
						class="ws-m-presence-btn"
						aria-haspopup="dialog"
						onclick={() => openMobileSheet('presence')}
					>
						<span class="ws-m-peer-dot" data-tone={peerTone(ws.peers[0].peer)}>
							{ws.peers[0].initials}
						</span>
						<span class="ws-m-presence-text">{mobileHereText}</span>
						<Icon icon={ChevronRight} size={14} />
					</button>
				</div>
			{/if}

			<div class="ws-m-chat-pane" data-hidden={mobileTab !== 'chat' ? 'true' : undefined}>
				<ChatView
					{data}
					pane
					quote={ws.quote}
					onunquote={() => (ws.quote = null)}
					onactivity={() => void ws.loadQueue()}
					onevent={ws.handleChatEvent}
					after={together}
				/>
			</div>

			{#if mobileTab === 'preview'}
				<div class="ws-m-preview-pane">
					<PreviewStage
						title={ws.project.name}
						frameUrl={ws.frame}
						shownUrl={ws.sandboxOn
							? ws.onDevice
								? m.device_preview_shown()
								: m.workspace_preview_sandbox()
							: ws.shownUrl}
						openUrl={ws.sandboxOn ? null : ws.liveUrl}
						liveLabel={ws.liveUrl ? m.workspace_live() : undefined}
						deployLabel={ws.liveUrl && ws.liveNumber
							? m.projects_deploy({ number: ws.liveNumber })
							: undefined}
						sandboxOn={ws.sandboxOn}
						sandboxPhase={ws.sandboxPhase}
						sandboxLog={ws.runtime?.log ?? ''}
						error={ws.runtime?.error ?? null}
						bind:device={ws.device}
						mobileLayout={true}
						showAddressBar={Boolean(ws.frame)}
						showDeviceSwitch={Boolean(ws.frame)}
						reloadKey={ws.reloads}
						deviceLink={ws.deviceLink}
						followSync={previewFollowSync}
						emptyDetail={ws.project.status === 'building'
							? m.workspace_nothing_building()
							: m.workspace_nothing_body()}
						onReload={() => void reloadPreview()}
						onRetry={() => void ws.runtime?.retry()}
						onAskToFix={() => {
							ws.askToFix();
							void toMobileChat(true);
						}}
						onUseDevice={ws.useDevice}
						onPreviewMessage={(raw) => ws.reportPreviewMessage(raw)}
					/>
					<div class="ws-m-ask-wrap">
						<button type="button" class="ws-m-ask-btn" onclick={() => void toMobileChat(true)}>
							<Mascot agent="koda" size={20} live={false} />
							<span>{m.pb_ask_bar()}</span>
						</button>
					</div>
				</div>
			{/if}
		{/if}

		<Dialog
			open={mobileSheet === 'tools'}
			title={ws.project.name}
			subtitle={ws.liveUrl && ws.liveNumber
				? m.pb_tools_live({ kind: mobileKind, number: ws.liveNumber })
				: m.pb_tools_sub({ kind: mobileKind, status: ws.status.label })}
			onclose={() => closeMobileSheet('tools')}
		>
			<div class="ws-m-sheet-list">
				{#if ws.deploy}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('deployments')}>
						<Icon icon={History} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_deployments()}</span></span>
						{#if ws.rows.length}<span class="ws-m-row-end">{ws.rows.length}</span>{/if}
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
				{#if data.address}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('domain')}>
						<Icon icon={Link} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_domain()}</span></span>
						<span class="ws-m-row-end">{ownDomain?.hostname ?? m.pb_free_address()}</span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
				<button type="button" class="ws-m-row" onclick={() => openMobileSheet('seo')}>
					<Icon icon={Search} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_seo()}</span></span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				{#if ws.deploy}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('monitor')}>
						<Icon icon={Activity} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_monitor()}</span></span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
				<button type="button" class="ws-m-row" onclick={() => openMobileSheet('usage')}>
					<Icon icon={Coins} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_usage()}</span></span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				<button type="button" class="ws-m-row" onclick={() => openMobileSheet('issues')}>
					<Icon icon={SquareKanban} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_issues()}</span></span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				{#if data.database}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('database')}>
						<Icon icon={Database} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_database()}</span></span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
				<button type="button" class="ws-m-row" onclick={() => openMobileSheet('settings')}>
					<Icon icon={Settings} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.project_settings()}</span></span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				{#if ws.site && !data.database}
					<p class="ws-m-note">{m.pb_no_database()}</p>
				{/if}
				<p class="ws-m-kicker">{m.pb_under_hood()}</p>
				<button
					type="button"
					class="ws-m-row"
					onclick={() => {
						mobileScreen = 'code';
						shutMobileSheet();
					}}
				>
					<Icon icon={Code} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_code()}</span></span>
					<span class="ws-m-row-end">{m.pb_read_only()}</span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				<button
					type="button"
					class="ws-m-row"
					onclick={() => {
						mobileScreen = 'design';
						shutMobileSheet();
					}}
				>
					<Icon icon={Palette} size={16} />
					<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_design()}</span></span>
					<span class="ws-m-row-end">{m.pb_read_only()}</span>
					<Icon icon={ChevronRight} size={15} />
				</button>
				{#if ws.sandboxOn}
					<button
						type="button"
						class="ws-m-row"
						onclick={() => {
							mobileScreen = 'terminal';
							shutMobileSheet();
						}}
					>
						<Icon icon={SquareTerminal} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.workspace_terminal()}</span></span>
						<span class="ws-m-row-end">{m.pb_what_koda_ran()}</span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
			</div>
			{#snippet footer()}
				<div class="ws-m-sheet-foot" data-count={ws.liveUrl ? '2' : '1'}>
					{#if ws.liveUrl}
						<Button
							variant="secondary"
							size="md"
							onclick={() => {
								shutMobileSheet();
								ws.sharing = true;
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
			{/snippet}
		</Dialog>

		<Dialog
			open={mobileSheet === 'deployments'}
			title={m.workspace_deployments()}
			subtitle={ws.rows.length === 1
				? m.deploy_count_one({ name: ws.project.name })
				: m.deploy_count({ name: ws.project.name, count: ws.rows.length })}
			onclose={() => closeMobileSheet('deployments')}
		>
			<DeploymentsPanel
				available={Boolean(ws.deploy?.available)}
				liveUrl={ws.liveUrl}
				shownUrl={ws.shownUrl}
				rows={ws.rows}
				nextNumber={ws.nextNumber}
				role={ws.role}
				running={runningPublish}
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
				onRetry={() => void ws.refresh()}
			/>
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
			title={m.workspace_domain()}
			subtitle={ownDomain ? ownDomain.hostname : m.pb_domain_sub()}
			onclose={() => closeMobileSheet('domain')}
		>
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
		</Dialog>

		<Dialog
			open={mobileSheet === 'seo'}
			title={m.seo_sheet_title()}
			subtitle={ws.project.name}
			onclose={() => closeMobileSheet('seo')}
		>
			<DomainSeoPanel
				mode="seo"
				bind:seoTitle={ws.seoTitle}
				bind:seoDescription={ws.seoDescription}
				bind:seoOgTitle={ws.seoOgTitle}
				bind:seoOgDescription={ws.seoOgDescription}
				bind:seoOgImageUrl={ws.seoOgImageUrl}
				bind:seoTwitterCard={ws.seoTwitterCard}
				fallbackTitle={ws.project.name}
				fallbackDescription={ws.project.description ?? ''}
				previewHost={ws.liveUrl
					? ws.liveUrl.replace(/^https?:\/\//, '')
					: (ws.address?.hostname ?? 'your-app.nomi.app')}
				canEditSeo={ws.canEditSeo}
				seoSaving={ws.seoSaving}
				seoUploading={ws.seoUploading}
				onUploadSeoBanner={(file) => void ws.uploadSeoBanner(file)}
				onRemoveSeoBanner={() => void ws.removeSeoBanner()}
				onSaveSeo={(seo) => void ws.saveSeo(seo)}
			/>
		</Dialog>

		<Dialog
			open={mobileSheet === 'monitor'}
			title={m.workspace_monitor()}
			subtitle={m.monitor_today()}
			onclose={() => closeMobileSheet('monitor')}
		>
			<MonitorUsagePanel
				mode="monitor"
				liveUrl={ws.liveUrl}
				site={ws.site}
				range={ws.range}
				monitoring={ws.monitoring}
				monitorLoading={Boolean(ws.liveUrl && !ws.monitoring && !ws.monitorFailed)}
				monitorFailed={ws.monitorFailed}
				timeZone={ws.time.timeZone}
				now={ws.now}
				onRangeChange={(next) => (ws.range = next)}
				onRetryMonitor={() => void ws.loadMonitoring(ws.range)}
				onPublish={() => {
					shutMobileSheet();
					ws.confirming = true;
				}}
			/>
		</Dialog>

		<Dialog
			open={mobileSheet === 'usage'}
			title={m.workspace_usage()}
			subtitle={ws.project.name}
			onclose={() => closeMobileSheet('usage')}
		>
			<MonitorUsagePanel
				mode="usage"
				usage={ws.usage}
				usageLoading={ws.usageLoading}
				usageFailed={ws.usageFailed}
				onUsageMonthChange={(month) => void ws.loadUsage(month)}
				onRetryUsage={() => void ws.loadUsage(ws.usageMonth)}
			/>
		</Dialog>

		<Dialog
			open={mobileSheet === 'issues'}
			title={m.workspace_issues()}
			subtitle={ws.project.name}
			onclose={() => closeMobileSheet('issues')}
		>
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
		</Dialog>

		<Dialog
			open={mobileSheet === 'database'}
			title={m.workspace_database()}
			subtitle={ws.database && !('error' in ws.database)
				? m.pb_tables({ count: ws.database.tables.length })
				: undefined}
			onclose={() => closeMobileSheet('database')}
		>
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
				onQuerySqlChange={(sql) => (ws.querySql = sql)}
				onRunQuery={(sql) => void ws.runQuery(sql)}
				onOpenTableInQuery={ws.openTableInQuery}
				onOpenSecrets={() => openMobileSheet('environment')}
			/>
			{#if ws.canRead && ws.dbSection === 'tables' && ws.database && !('error' in ws.database) && ws.database.tables.length}
				<p class="ws-m-note">{m.pb_db_note()}</p>
			{/if}
		</Dialog>

		<Dialog
			open={mobileSheet === 'settings'}
			title={m.project_settings()}
			subtitle={ws.project.name}
			onclose={() => closeMobileSheet('settings')}
		>
			<div class="ws-m-sheet-list">
				{#if ws.people}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('people')}>
						<Icon icon={Users} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.people_title()}</span></span>
						<span class="ws-m-row-end">{m.pb_people_count({ count: peopleCount })}</span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
				{#if ws.secrets}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('environment')}>
						<Icon icon={KeyRound} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.env_title()}</span></span>
						<span class="ws-m-row-end">{m.pb_variables({ count: ws.secrets.secrets.length })}</span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
				{#if ws.liveUrl && data.showcase}
					<button type="button" class="ws-m-row" onclick={() => openMobileSheet('visibility')}>
						<Icon icon={Eye} size={16} />
						<span class="ws-m-row-copy"><span class="ws-m-row-title">{m.pb_visibility_row()}</span></span>
						<span class="ws-m-row-end">{ws.showcased ? m.pb_public() : m.bshare_unlisted()}</span>
						<Icon icon={ChevronRight} size={15} />
					</button>
				{/if}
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
			title={m.people_title()}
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
										aria-label={m.people_role_of({ name: person.name })}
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
				<div role="radiogroup" aria-label={m.people_invite_as()} class="ws-m-sheet-list">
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
			title={m.env_title()}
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
					<div role="radiogroup" aria-label={m.transfer_to()} class="ws-m-sheet-list">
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
		<header class="ws-topbar">
			<div class="ws-bar-lead">
				<a href="/projects" class="ws-back-link" aria-label={m.workspace_back()}>
					<Icon icon={ChevronLeft} size={16} />
				</a>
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
				{/if}
				<Badge tone={statusBadgeTone} dot={Boolean(ws.liveUrl)}>{ws.status.label}</Badge>
				{#if ws.project.org_name}
					<span class="ws-org">{ws.project.org_name}</span>
				{/if}
			</div>

			<div class="ws-bar-trail">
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

				{#if ws.peers.length > 0}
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
				{/if}

				{#if ws.rows.length > 0}
					<Popover bind:open={versionsOpen} align="end" ariaLabel={m.workspace_deployments()}>
						{#snippet trigger()}
							<button
								type="button"
								class="ws-ver-btn"
								aria-haspopup="dialog"
								aria-expanded={versionsOpen}
								onclick={() => (versionsOpen = !versionsOpen)}
							>
								<span>#{ws.liveNumber ?? ws.rows[0].version}</span>
								<Icon icon={ChevronDown} size={12} />
							</button>
						{/snippet}
						{#snippet content()}
							<div class="ws-ver-list">
								{#each ws.rows.slice(0, 6) as row (row.id)}
									<button
										type="button"
										class="ws-ver-item"
										data-current={row.state === 'live' ? 'true' : undefined}
										onclick={() => {
											versionsOpen = false;
											ws.sheet = 'deployments';
										}}
									>
										<span class="ws-ver-num">{row.number}</span>
										<span class="ws-ver-copy">
											<span class="ws-ver-title">{row.title}</span>
											<span class="ws-ver-meta">{row.meta}</span>
										</span>
										{#if row.state === 'live'}
											<Badge tone="accent" dot>{m.deploy_state_live()}</Badge>
										{:else if row.state === 'failed'}
											<Badge tone="danger">{m.deploy_state_failed()}</Badge>
										{/if}
									</button>
								{/each}
							</div>
						{/snippet}
					</Popover>
				{/if}

				{#if ws.liveUrl}
					<Button variant="secondary" size="sm" ariaLabel={m.workspace_share()} onclick={() => (ws.sharing = true)}>
						<Icon icon={Share2} size={13} />
						<span class="ws-act-lbl">{m.workspace_share()}</span>
					</Button>
				{/if}

				<Button
					variant="secondary"
					size="sm"
					ariaLabel={m.workspace_export()}
					onclick={() => void ws.openExport()}
				>
					<Icon icon={Download} size={13} />
					<span class="ws-act-lbl">{m.workspace_export()}</span>
				</Button>

				{#if ws.role === 'viewer'}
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
						<span>{m.ws_publishing({ elapsed: ws.button.elapsed })}</span>
					</Button>
				{:else if ws.button.state === 'failed'}
					<Button variant="danger" size="sm" onclick={() => (ws.confirming = true)}>
						<Icon icon={AlertTriangle} size={13} />
						<span>{m.ws_publish_failed()}</span>
					</Button>
				{:else if ws.button.state === 'idle'}
					<Badge tone="accent" dot>{m.ws_up_to_date()}</Badge>
				{/if}
			</div>
		</header>

		<div class="ws-desk-body">
			<nav class="ws-tool-rail" aria-label={m.workspace_tools()}>
				{#each desktopTools as tool (tool.id)}
					<button
						type="button"
						class="ws-rail-btn"
						data-active={isToolActive(tool.id) ? 'true' : undefined}
						data-bottom={tool.id === 'settings' ? 'true' : undefined}
						aria-label={tool.label}
						title={tool.label}
						aria-pressed={isToolActive(tool.id)}
						onclick={() => (ws.sheet = ws.sheet === tool.id ? null : tool.id)}
					>
						<Icon icon={tool.icon} size={16} />
					</button>
				{/each}
			</nav>

			<div class="ws-stage-frame">
				<SplitPane
					bind:width={chatWidth}
					min={270}
					max={560}
					defaultWidth={350}
					stageMin={400}
					mobilePane={tabletPane}
					leadingLabel={m.workspace_chat()}
					trailingLabel={m.workspace_preview()}
				>
					{#snippet leading()}
						<div class="ws-chat-head">
							<span class="ws-chat-who">
								<Mascot agent="koda" size={16} live mood={kodaMood} />
								<span class="ws-chat-title">{m.workspace_chat()}</span>
							</span>
							<span class="ws-chat-crew" aria-hidden="true">
								<Mascot agent="nomi" size={16} live={false} />
							</span>
						</div>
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
								quote={ws.quote}
								onunquote={() => (ws.quote = null)}
								onactivity={() => void ws.loadQueue()}
								onevent={ws.handleChatEvent}
								after={together}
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
							<div class="ws-stage-bar">
								<Segmented
									ariaLabel={m.workspace_views()}
									size="sm"
									options={stageViewOptions}
									value={ws.view}
									onchange={(next) => (ws.view = next as PaneView)}
								/>
								<div class="ws-stage-bar-end">
									{#if ws.view !== 'terminal'}
										<button
											type="button"
											class="ws-console-toggle"
											data-open={consoleOpen ? 'true' : undefined}
											data-err={consoleErrorCount > 0 ? 'true' : undefined}
											aria-label="Toggle console"
											aria-pressed={consoleOpen}
											onclick={() => (consoleOpen = !consoleOpen)}
										>
											<Icon icon={SquareTerminal} size={14} />
											{#if consoleErrorCount > 0}
												<span class="ws-err-count">{consoleErrorCount}</span>
											{/if}
										</button>
									{/if}
								</div>
							</div>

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
											title={m.sandbox_terminal_run()}
											emptyLabel={m.sandbox_terminal_empty()}
											onCopy={() => {}}
											onClear={consoleLines.length ? () => (consoleClearedAt = consoleRawLines.length) : undefined}
											onFix={ws.sandboxPhase === 'failed' ? () => ws.askToFix() : undefined}
										/>
									</div>
								{:else}
									<PreviewStage
										title={ws.project.name}
										frameUrl={ws.frame}
										shownUrl={ws.sandboxOn
											? ws.onDevice
												? m.device_preview_shown()
												: m.workspace_preview_sandbox()
											: ws.shownUrl}
										openUrl={ws.sandboxOn ? null : ws.liveUrl}
										liveLabel={ws.liveUrl ? m.workspace_live() : undefined}
										deployLabel={ws.liveUrl && ws.liveNumber
											? m.projects_deploy({ number: ws.liveNumber })
											: undefined}
										sandboxOn={ws.sandboxOn}
										sandboxPhase={ws.sandboxPhase}
										sandboxLog={ws.runtime?.log ?? ''}
										error={ws.runtime?.error ?? null}
										bind:device={ws.device}
										mobileLayout={false}
										showAddressBar={Boolean(ws.frame || ws.sandboxOn)}
										showDeviceSwitch={Boolean(ws.frame)}
										reloadKey={ws.reloads}
										deviceLink={ws.deviceLink}
										cursors={stageCursors}
										followSync={previewFollowSync}
										emptyDetail={ws.project.status === 'building'
											? m.workspace_nothing_building()
											: m.workspace_nothing_body()}
										onReload={() => void reloadPreview()}
										onRetry={() => void ws.runtime?.retry()}
										onAskToFix={ws.askToFix}
										onUseDevice={ws.useDevice}
										onPointerTrack={handlePreviewPointerTrack}
										onPreviewMessage={(raw) => ws.reportPreviewMessage(raw)}
									/>
								{/if}
							</div>

							{#if ws.view !== 'terminal'}
								<div class="ws-console-dock">
									<BuildConsole
										bind:open={consoleOpen}
										lines={consoleLines}
										title={m.sandbox_terminal_run()}
										emptyLabel={m.sandbox_terminal_empty()}
										onCopy={() => {}}
										onClear={consoleLines.length ? () => (consoleClearedAt = consoleRawLines.length) : undefined}
										onFix={ws.sandboxPhase === 'failed' ? () => ws.askToFix() : undefined}
									/>
								</div>
							{/if}
						</div>
					{/snippet}
				</SplitPane>

				{#if ws.sheet && activeSheetMeta}
					<div
						class="ws-drawer-scrim"
						role="presentation"
						onclick={() => closeDesktopSheet()}
					></div>
					<section
						bind:this={drawerEl}
						class="ws-drawer"
						data-wide={ws.sheet === 'issues' || ws.sheet === 'database' ? 'true' : undefined}
						aria-label={activeSheetMeta.title}
						tabindex="-1"
					>
						<div class="ws-drawer-head">
							<span class="ws-drawer-title-wrap">
								<span class="ws-drawer-ic" aria-hidden="true">
									<Icon icon={activeSheetMeta.icon} size={16} />
								</span>
								<h2 class="ws-drawer-title">{activeSheetMeta.title}</h2>
								<span class="ws-drawer-meta">{ws.project.name}</span>
							</span>
							<button
								type="button"
								class="ws-drawer-close"
								aria-label={m.action_close()}
								onclick={closeDesktopSheet}
							>
								<Icon icon={X} size={16} />
							</button>
						</div>

						<div class="ws-drawer-body" data-nv-scroll>
							{#if ws.sheet === 'deployments' && ws.deploy}
								<DeploymentsPanel
									available={ws.deploy.available}
									liveUrl={ws.liveUrl}
									shownUrl={ws.shownUrl}
									rows={ws.rows}
									nextNumber={ws.nextNumber}
									role={ws.role}
									running={runningPublish}
									cancelling={ws.cancellingPublish}
									{failure}
									rollingBackId={ws.rollingBack ?? null}
									onPublish={() => (ws.confirming = true)}
									onStopPublish={(id) => void ws.cancelPublish(id)}
									onRollback={(id) => void ws.rollBack(id)}
									onFixFailure={fixPublishFailure}
									onRetry={() => void ws.refresh()}
								/>
							{:else if ws.sheet === 'issues'}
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
							{:else if ws.sheet === 'domain' && ws.address}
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
							{:else if ws.sheet === 'seo'}
								<DomainSeoPanel
									mode="seo"
									bind:seoTitle={ws.seoTitle}
									bind:seoDescription={ws.seoDescription}
									bind:seoOgTitle={ws.seoOgTitle}
									bind:seoOgDescription={ws.seoOgDescription}
									bind:seoOgImageUrl={ws.seoOgImageUrl}
									bind:seoTwitterCard={ws.seoTwitterCard}
									fallbackTitle={ws.project.name}
									fallbackDescription={ws.project.description ?? ''}
									previewHost={ws.liveUrl
										? ws.liveUrl.replace(/^https?:\/\//, '')
										: (ws.address?.hostname ?? 'your-app.nomi.app')}
									canEditSeo={ws.canEditSeo}
									seoSaving={ws.seoSaving}
									seoUploading={ws.seoUploading}
									onUploadSeoBanner={(file) => void ws.uploadSeoBanner(file)}
									onRemoveSeoBanner={() => void ws.removeSeoBanner()}
									onSaveSeo={(seo) => void ws.saveSeo(seo)}
								/>
							{:else if ws.sheet === 'monitor' && ws.deploy}
								<MonitorUsagePanel
									mode="monitor"
									liveUrl={ws.liveUrl}
									site={ws.site}
									range={ws.range}
									monitoring={ws.monitoring}
									monitorLoading={Boolean(ws.liveUrl && !ws.monitoring && !ws.monitorFailed)}
									monitorFailed={ws.monitorFailed}
									timeZone={ws.time.timeZone}
									now={ws.now}
									onRangeChange={(next) => (ws.range = next)}
									onRetryMonitor={() => void ws.loadMonitoring(ws.range)}
									onPublish={() => (ws.confirming = true)}
								/>
							{:else if ws.sheet === 'usage'}
								<MonitorUsagePanel
									mode="usage"
									usage={ws.usage}
									usageLoading={ws.usageLoading}
									usageFailed={ws.usageFailed}
									onUsageMonthChange={(month) => void ws.loadUsage(month)}
									onRetryUsage={() => void ws.loadUsage(ws.usageMonth)}
								/>
							{:else if ws.sheet === 'database'}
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
									onQuerySqlChange={(sql) => (ws.querySql = sql)}
									onRunQuery={(sql) => void ws.runQuery(sql)}
									onOpenTableInQuery={ws.openTableInQuery}
									onOpenSecrets={() => (ws.sheet = 'environment')}
								/>
							{:else if ws.sheet === 'people' || ws.sheet === 'settings'}
								<TeamSettingsPanel
									mode={ws.sheet === 'people' ? 'people' : 'settings'}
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
							{:else if ws.sheet === 'environment'}
								<SecretsPanel
									secrets={ws.secrets}
									bind:envName={ws.envName}
									bind:envValue={ws.envValue}
									envError={ws.envError ?? null}
									saving={ws.savingEnv}
									onSave={ws.saveSecret}
									onRemove={(name) => void ws.removeSecret(name)}
								/>
							{/if}
						</div>
					</section>
				{/if}
			</div>
		</div>
	{/if}

	<PublishShareExportDialogs
		projectId={ws.project.id}
		projectName={ws.project.name}
		liveUrl={ws.liveUrl}
		shownUrl={ws.shownUrl}
		liveNumber={ws.liveNumber}
		nextNumber={ws.nextNumber}
		unpublishedChanges={ws.button.state === 'ready' ? ws.button.count : (ws.deploy?.unpublished_changes ?? null)}
		publishStateKind={ws.button.state}
		confirmPublishOpen={ws.confirming}
		publishing={ws.sending || ws.button.state === 'publishing'}
		publishProgress={runningPublish
			? {
					step: m.projects_deploy_sheet_time(),
					elapsed: ws.button.state === 'publishing' ? ws.button.elapsed : undefined,
				}
			: null}
		cancellingPublish={ws.cancellingPublish}
		onClosePublish={() => (ws.confirming = false)}
		onConfirmPublish={() => void ws.startPublish()}
		onStopPublish={() => void ws.cancelPublish()}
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
		background: var(--nv-bg);
	}

	.ws-topbar {
		display: flex;
		height: var(--nv-topbar-h);
		min-height: 52px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 0 12px;
		background: var(--nv-rail);
		min-width: 0;
	}

	.ws-bar-lead,
	.ws-bar-trail {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ws-bar-lead {
		flex: 1;
	}

	.ws-bar-trail {
		flex-shrink: 0;
	}

	.ws-back-link {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		text-decoration: none;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-back-link:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-back-link:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.ws-title-btn {
		display: inline-flex;
		min-width: 0;
		max-width: 280px;
		align-items: center;
		padding: 4px 6px;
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
		font-weight: 600;
		letter-spacing: -0.01em;
	}

	.ws-rename-form {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.ws-rename-input {
		height: 30px;
		width: 180px;
		max-width: 100%;
		padding: 0 8px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	.ws-org {
		min-width: 0;
		max-width: 160px;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ws-ver-btn,
	.ws-console-toggle {
		display: inline-flex;
		height: 32px;
		align-items: center;
		justify-content: center;
		gap: 5px;
		padding: 0 9px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: var(--nv-text-meta);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-console-toggle[data-open='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.ws-console-toggle[data-err='true'] {
		border-color: color-mix(in oklab, var(--nv-danger) 40%, var(--nv-border));
		color: var(--nv-danger);
	}

	.ws-ver-btn:active,
	.ws-console-toggle:active {
		transform: scale(0.97);
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-ver-btn:hover,
		.ws-console-toggle:hover {
			background: var(--nv-surface-hover);
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.ws-err-count {
		font-size: var(--nv-text-meta);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.ws-ver-list {
		display: flex;
		min-width: 240px;
		flex-direction: column;
		gap: 2px;
	}

	.ws-ver-item {
		display: flex;
		min-height: 44px;
		width: 100%;
		align-items: center;
		gap: 10px;
		padding: 8px 10px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease;
	}

	.ws-ver-item[data-current='true'] {
		background: var(--nv-accent-soft);
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-ver-item:hover {
			background: var(--nv-surface-hover);
		}
	}

	.ws-ver-num {
		padding: 2px 6px;
		border-radius: var(--nv-r-xs);
		background: var(--nv-surface-2);
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		font-variant-numeric: tabular-nums;
		flex-shrink: 0;
	}

	.ws-ver-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.ws-ver-title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-control);
		font-weight: 500;
	}

	.ws-ver-meta {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ws-pub-badge {
		padding: 0 6px;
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

	.ws-desk-body {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		overflow: hidden;
	}

	.ws-tool-rail {
		display: flex;
		width: 52px;
		flex-shrink: 0;
		flex-direction: column;
		align-items: center;
		gap: 6px;
		padding: 4px 8px 10px;
		background: var(--nv-rail);
	}

	.ws-rail-btn {
		position: relative;
		display: inline-flex;
		width: 36px;
		height: 36px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-sm);
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		transition:
			background var(--nv-dur-fast) ease,
			border-color var(--nv-dur-fast) ease,
			color var(--nv-dur-fast) ease,
			transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.ws-rail-btn[data-bottom='true'] {
		margin-top: auto;
	}

	.ws-rail-btn[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.ws-rail-btn[data-active='true']::before {
		position: absolute;
		inset-inline-start: -8px;
		top: 8px;
		bottom: 8px;
		width: 3px;
		border-radius: 0 var(--nv-r-pill) var(--nv-r-pill) 0;
		background: var(--nv-accent);
		content: '';
	}

	.ws-rail-btn:active {
		transform: scale(0.96);
	}

	@media (hover: hover) and (pointer: fine) {
		.ws-rail-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ws-stage-frame {
		position: relative;
		display: flex;
		min-width: 0;
		min-height: 0;
		flex: 1;
		margin: 0 var(--nv-shell-inset) var(--nv-shell-inset) 0;
		overflow: hidden;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		box-shadow: var(--nv-panel-shadow);
	}

	.ws-chat-head {
		display: flex;
		height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 0 14px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-chat-who {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
	}

	.ws-chat-title {
		font-size: var(--nv-text-control);
		font-weight: 600;
		color: var(--nv-text);
	}

	.ws-chat-crew {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		opacity: 0.85;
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
		font-weight: 600;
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

	.ws-stage-bar {
		display: flex;
		min-height: 44px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 6px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-stage-bar-end {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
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

	.ws-stage-empty,
	.ws-stage-term {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		padding: 20px;
		overflow: auto;
	}

	.ws-stage-empty {
		align-items: center;
		justify-content: center;
	}

	.ws-console-dock {
		flex-shrink: 0;
		padding: 8px 12px 10px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-drawer-scrim {
		position: absolute;
		inset: 0;
		z-index: 25;
		background: oklch(0 0 0 / 0.24);
	}

	.ws-drawer {
		position: absolute;
		inset-block: 0;
		inset-inline-end: 0;
		z-index: 30;
		display: flex;
		width: min(680px, 100%);
		max-width: 100%;
		flex-direction: column;
		border-inline-start: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		box-shadow: var(--nv-shadow-float);
		outline: none;
	}

	.ws-drawer[data-wide='true'] {
		width: 100%;
		border-inline-start: 0;
	}

	.ws-drawer-head {
		display: flex;
		min-height: 52px;
		flex-shrink: 0;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-drawer-title-wrap {
		display: inline-flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 8px;
	}

	.ws-drawer-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.ws-drawer-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
		white-space: nowrap;
	}

	.ws-drawer-meta {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ws-drawer-close {
		display: inline-flex;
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
		.ws-drawer-close:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.ws-drawer-body {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 14px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 16px 20px 24px;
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
		gap: 6px;
		padding: 12px 14px;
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
		font-weight: 600;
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
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	@container (max-width: 440px) {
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
		gap: 6px;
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

	.ws-m-icon-btn:active {
		transform: scale(0.95);
		background: var(--nv-surface-2);
	}

	.ws-m-id {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.ws-m-title {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--nv-text-title);
		font-weight: 600;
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
		gap: 5px;
		min-width: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.ws-m-status > span:last-child {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.ws-m-dot {
		width: 7px;
		height: 7px;
		flex-shrink: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-text-3);
	}

	.ws-m-dot[data-live='true'] {
		background: var(--nv-accent);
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
		gap: 6px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		font-size: var(--nv-text-control);
		font-weight: 600;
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

	.ws-m-pub:active,
	.ws-m-pill:active {
		transform: scale(0.97);
	}

	.ws-m-switch-wrap {
		flex-shrink: 0;
		padding: 8px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-m-switch {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 4px;
		padding: 3px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.ws-m-switch-btn {
		display: inline-flex;
		min-height: 44px;
		align-items: center;
		justify-content: center;
		gap: 6px;
		border: 1px solid transparent;
		border-radius: calc(var(--nv-r-md) - 3px);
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
			color var(--nv-dur-fast) ease;
	}

	.ws-m-switch-btn[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-weight: 600;
		box-shadow: var(--nv-specular);
	}

	.ws-m-count {
		display: inline-flex;
		min-width: 18px;
		height: 18px;
		padding: 0 5px;
		align-items: center;
		justify-content: center;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: var(--nv-text-meta);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.ws-m-presence-strip {
		flex-shrink: 0;
		padding: 6px 12px;
		border-bottom: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-m-presence-btn {
		display: flex;
		width: 100%;
		min-height: 44px;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		cursor: pointer;
		touch-action: manipulation;
	}

	.ws-m-presence-text {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		text-align: start;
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
		font-weight: 600;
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

	.ws-m-ask-wrap {
		flex-shrink: 0;
		padding: 8px 12px max(12px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.ws-m-ask-btn {
		display: flex;
		width: 100%;
		min-height: 46px;
		align-items: center;
		gap: 10px;
		padding: 0 14px;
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

	.ws-m-ask-btn:active {
		transform: scale(0.98);
	}

	.ws-m-scroll {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 12px;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 14px 16px max(24px, env(safe-area-inset-bottom, 0px));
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
		margin: 6px 2px 0;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
		font-size: var(--nv-text-meta);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.04em;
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
		gap: 10px;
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
		gap: 2px;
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
		color: var(--nv-text-3);
	}

	.ws-m-person-row {
		display: flex;
		min-height: 50px;
		align-items: center;
		gap: 10px;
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
		gap: 10px;
		padding: 10px 12px;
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
		width: 100%;
		grid-auto-flow: column;
		grid-auto-columns: minmax(0, 1fr);
		gap: 8px;
	}

	.ws-m-sheet-foot[data-count='1'] {
		grid-template-columns: minmax(0, 1fr);
	}

	.ws-m-sheet-foot :global(.nv-btn) {
		width: 100%;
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
		padding-inline-end: 14px;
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
		padding: 0 10px 0 8px;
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
		padding: 10px 14px max(14px, env(safe-area-inset-bottom, 0px));
		border-top: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.ws-m-log-box {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 12px 14px;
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

	.ws-tablet-pane-switch {
		display: none;
	}

	@media (max-width: 960px) {
		.ws-org,
		.ws-act-lbl {
			display: none;
		}
	}

	@media (max-width: 840px) {
		.ws-tablet-pane-switch {
			display: inline-flex;
		}
	}
</style>
