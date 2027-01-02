<script lang="ts">
	import { onMount, tick, untrack, type Snippet } from 'svelte';
	import { ArrowDown, ArrowUpRight, Check, ChevronDown, CircleAlert, Copy, CornerDownRight, Cpu, Download, FileCode, FilePlus2, FolderCheck, FolderInput, Hourglass, ImageOff, Info, KeyRound, List, LogIn, Maximize2, Minimize2, Paperclip, Pencil, PenLine, Pin, PinOff, RefreshCw, RotateCcw, RotateCw, Share, Sparkles, Square, TextSelect, ThumbsDown, ThumbsUp, Trash2, Undo2, Unplug, WifiOff, X } from '@lucide/svelte';
	import { browser } from '$app/environment';
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import { getThemeContext } from '$lib/themeContext';
	import '$lib/ui/tokens.css';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import type { AgentStatus, MessageItem, MessageVersion, ModelOptions, RenderedMessage, RerunResult, ThinkingLevel } from '$lib/adapters/api';
	import { chatCrewRows, crewIdOf, failureView, mentionOptions, modelMenu, type FailureAction } from '$lib/adapters/chat';
	import { clock as appClock } from '$lib/clock';
	import { callJson } from '$lib/chat/client';
	import { modelSwitchProblem } from '$lib/chat/modelSwitch';
	import { failureKind, failureOf, type Failure } from '$lib/chat/failure';
	import { keepToastsAbove } from '$lib/chat/toastPlace.svelte';
	import { clock, elapsedLabel } from '$lib/chat/dates';
	import { connectChat, type ChatEvent } from '$lib/chat/events';
	import { chatFileName, chatMarkdown } from '$lib/chat/exportChat';
	import { chatHeader, type ChatAction } from '$lib/chat/header.svelte';
	import { formatGroupName, getGroupChat, mentionedAgents, rememberGroupChat, renameGroupChat } from '$lib/chat/dmThreads';
	import { startChat } from '$lib/chat/start';
	import { later } from '$lib/chat/later';
	import { whenOnline } from '$lib/live/settle';
	import { mergeReloaded, prependOlder, upsert } from '$lib/chat/mergeMessages';
	import * as outbox from '$lib/chat/outbox';
	import { afterRerun } from '$lib/chat/rerun';
	import { handEditLine } from '$lib/chat/handEdit';
	import { type Moment, type ThreadEntry, allSteps, threadEntries, turnDuration, withLiveWork } from '$lib/chat/thread';
	import { workLabel, workVerb } from '$lib/chat/workWords';
	import { steadyText } from '$lib/chat/steadyText.svelte';
	import { applyChatEvent, idleTurn, isWorking, mainStream as mainStreamOf, messageLanded, otherStreams, retryInfo, turnCaughtUp, turnResumed, turnSent, turnStopped, turnTrouble, turnWithAgentActivity, type AgentStream, type LiveTurn } from '$lib/chat/turn';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import { initials, peerFor } from '$lib/projects/peers';
	import { wordCount, workingFor } from '$lib/chat/thinking';
	import ReplyText from '$lib/ds/chat/ReplyText.svelte';
	import ChatShareDialog from '$lib/chat/ChatShareDialog.svelte';
	import ChatMoveDialog from '$lib/chat/ChatMoveDialog.svelte';
	import V4Dialog from '$lib/ui/primitives/Dialog.svelte';
	import V4Button from '$lib/ui/primitives/Button.svelte';
	import { Asking } from './asking.svelte';
	import { buildNowText, offersBuild } from './buildNow';
	import { openQuestions } from './openQuestions';
	import QuestionPanel from '$lib/ui/blocks/QuestionPanel.svelte';
	import V4Prose from '$lib/ui/primitives/Prose.svelte';
	import ChatTurn from '$lib/ui/blocks/ChatTurn.svelte';
	import FileChip from '$lib/ui/blocks/FileChip.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import HighlightedReply from '$lib/chat/HighlightedReply.svelte';
	import { hasCodeBlocks, hasGenUiCodeView, hasSupportGenUiMeta, isSupportReply } from '$lib/chat/codeHighlight';
	import ChatReplyBar, { type V4Dislike as Dislike, type V4RegenerateStyle as RegenerateStyle } from '$lib/chat/ChatReplyBar.svelte';
	import FileDropOverlay from '$lib/chat/FileDropOverlay.svelte';
	import AuraChatComposer, { type ComposerCrewOption } from '$lib/chat/AuraChatComposer.svelte';
	import MobileChatHeader, { type MobileCrewMember } from '$lib/chat/MobileChatHeader.svelte';
	import MobileChatActionBar from '$lib/chat/MobileChatActionBar.svelte';
	import MobileChatSheets, { type MobileSheetState } from '$lib/chat/MobileChatSheets.svelte';
	import ChatMessageEditor from '$lib/chat/ChatMessageEditor.svelte';
	import ChatProse from '$lib/chat/ChatProse.svelte';
	import ChatVisionMenu, { type VisionGroup } from '$lib/chat/ChatVisionMenu.svelte';
	import ChatFileViewer from '$lib/chat/ChatFileViewer.svelte';
	import ChatPhotoViewer from '$lib/chat/ChatPhotoViewer.svelte';
	import ChatMadeFiles, { type MadeFileCard } from '$lib/chat/ChatMadeFiles.svelte';
	import MobileMessageEditor from '$lib/chat/MobileMessageEditor.svelte';
	import { longPress } from '$lib/longPress';
	import { latestProject, opensByItself, projectHref } from './projectCard';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import { answersText, imagesLine, imagesOf, replyBlocks, type MadeImage } from '$lib/adapters/blocks';
	import ReplyBlocks from '$lib/chat/ReplyBlocks.svelte';
	import { buildTook, listsWork, openList } from '$lib/chat/build/foldBuild';
	import { needsPeople } from '$lib/chat/build/tries';
	import { helpDraft } from '$lib/settings/helpDraft.svelte';
	import WorkLine from '$lib/chat/build/WorkLine.svelte';
	import type { SendWhen, Taken } from '$lib/adapters/build';
	import type { BuildContext } from '$lib/chat/build/context';
	import LineNote from '$lib/chat/build/LineNote.svelte';
	import { versionBefore, wentBackLine } from '$lib/chat/build/undo';
	import UndoLine from '$lib/chat/build/UndoLine.svelte';
	import WaitingNote from '$lib/chat/build/WaitingNote.svelte';
	import RunStateCard from '$lib/ui/blocks/RunStateCard.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import ThinkingTimeline, { type ThinkingLabels, type ThinkingStep } from '$lib/ui/blocks/ThinkingTimeline.svelte';
	import type { MediaSource } from '$lib/ui/blocks/MediaBlock.svelte';
	import { BUILDERS } from '$lib/chat/builders';
	import { CREW, type CrewId } from '$lib/ds/agents/crew';
	import { crewOf, formatTokens } from '$lib/adapters/shell';
	import { countdown, phoneFailureView, resetsOn, type PhoneFailureAction } from '$lib/adapters/phoneChat';
	import MobileChatFlows from './MobileChatFlows.svelte';
	import MobileFileSheets from './MobileFileSheets.svelte';
	import { PhoneFlows } from './phoneFlows.svelte';
	import { elapsedBucket, track } from '$lib/analytics/track';
	import type { AboutPart } from '$lib/canvas/canvas.svelte';
	import type { ChatPageData } from '$lib/server/chatPage';
	import type { DeletePreview } from '$lib/server/chat';
	import { blockedReason, composeMessage, extensionOf, formatBytes, hiddenLine, kindLabel, progressParts, readyCount, seesImages, splitAttachments, visionSplit, type SentFile } from '$lib/chat/attachments';
	import { ComposerUploads, type Chip } from '$lib/chat/uploads.svelte';
	import { clearDraft, loadDraft, saveDraft } from '$lib/chat/draft';
	import { opening as projectOpening } from '$lib/projects/opening.svelte';
	import { forwardScrollTo } from '$lib/chat/scroll';
	import type { Shell } from '$lib/server/shell';

	type SentFileItem = { name: string; meta?: string; image?: string; onopen?: () => void };

	// A chat, as its page and a project's workspace show it.
	// Flow / Chat — Ask → think → answer (ENb07), Message controls (Cf6GO), Like & dislike (HKYo1),
	// Manage chat & long threads (J3ks0) and Errors & recovery (TpuRc): a chat, live. The thread
	// scrolls in a 720 column padded [40,48,0,48]; the composer stays at the bottom, padded
	// [0,48,24,48]. Everything comes from the backend: the messages (rendered on the server), the
	// chat's live feed (/chat/:id/ws, reloaded on every (re)connect since nothing missed is
	// replayed), and what each call answers. Rich reply blocks, attachments and voice come later
	// and slot in where a reply's prose goes and in the composer's attach and voice.
	type Props = {
		data: Omit<ChatPageData, 'modelsReady'> & { modelsReady?: Promise<ModelOptions> } & Pick<Shell, 'crew' | 'usage'>;
		/** In a project's workspace: the 520 chat pane, 20 in, with the project's own placeholder. */
		pane?: boolean;
		/** When this chat is a 1:1 agent DM, summoning another @agent opens a dedicated group chat session. */
		dmAgent?: { id: CrewId; name: string; custom?: boolean } | null;
		groupTitle?: string;
		groupMembers?: MobileCrewMember[];
		addableCrew?: MobileCrewMember[];
		onManageCrew?: () => void;
		/** Lines picked in the code view, quoted above the composer and sent ahead of the message. */
		quote?: { file: string; range: string; snippet: string; text: string } | null;
		onunquote?: () => void;
		about?: AboutPart[];
		onaboutremove?: (id: string) => void;
		onaboutsent?: () => void;
		version?: number | null;
		me?: string;
		onrestore?: (before: number) => void;
		/**
		 * The chat moved on: a message came in or was sent, a turn started, ended or was moved up. The
		 * workspace reads its line of asks again (Invite & build together TnwQT, step 9).
		 */
		onactivity?: () => void;
		onresumed?: () => void;
		/** Optional raw chat-event observer so parent workspaces can react without opening a duplicate socket. */
		onevent?: (event: ChatEvent) => void;
		/** Optional files and draft text queued by a parent workspace (for example, annotated preview sketches). */
		pendingAttachments?: { id: string; files: File[]; text?: string } | null;
		onAttachmentsHandled?: () => void;
		/** What sits at the end of the thread, after the replies: the workspace's asks in line and requests to publish. */
		after?: Snippet;
		/** Publishes that ended, each drawn by `moment` where it happened so it scrolls away with the rest. */
		moments?: Moment[];
		moment?: Snippet<[Moment]>;
		above?: Snippet;
		/** The composer's words where the pen draws its own (a studio's chat on a phone: "Message Sora"). */
		placeholder?: string;
		buildable?: boolean;
		build?: BuildContext | null;
	};
	let { data: rawData, pane = false, dmAgent = null, groupTitle = '', groupMembers = [], addableCrew = [], onManageCrew, quote = null, onunquote, about = [], onaboutremove, onaboutsent, version = null, me = '', onrestore, onactivity, onresumed, onevent, pendingAttachments = null, onAttachmentsHandled, after, moments = [], moment, above, placeholder, buildable = false, build = null }: Props = $props();

	let streamedModels = $state.raw<ModelOptions | null>(null);
	$effect(() => {
		const ready = rawData.modelsReady;
		streamedModels = null;
		if (!ready) return;
		let active = true;
		void ready.then((loaded) => {
			if (!active) return;
			streamedModels = loaded;
			if (!modelKey && loaded.current?.key) modelKey = loaded.current.key;
		});
		return () => {
			active = false;
		};
	});
	const data = $derived(
		streamedModels && rawData.models.groups.length === 0 && !rawData.models.current
			? { ...rawData, models: streamedModels }
			: rawData,
	);

	const themeCtx = getThemeContext();
	let paneRootEl = $state<HTMLDivElement>();
	let observedAncestorTheme = $state<'dark' | 'light' | null>(null);
	const rawDataTheme = $derived((data as { theme?: string }).theme);
	const paneTheme = $derived<'dark' | 'light'>(
		observedAncestorTheme === 'light' || observedAncestorTheme === 'dark'
			? observedAncestorTheme
			: themeCtx?.theme === 'light' || themeCtx?.theme === 'dark'
				? themeCtx.theme
				: rawDataTheme === 'light' || rawDataTheme === 'dark'
					? rawDataTheme
					: browser && (document.documentElement.dataset.theme === 'light' || document.documentElement.dataset.theme === 'dark')
						? (document.documentElement.dataset.theme as 'dark' | 'light')
						: browser && window.matchMedia('(prefers-color-scheme: light)').matches
							? 'light'
							: 'dark',
	);

	$effect(() => {
		if (!pane || !paneRootEl) return;
		const ancestor = paneRootEl.parentElement?.closest<HTMLElement>('[data-nv-root][data-theme]');
		if (!ancestor) return;
		const observer = new MutationObserver(() => {
			const next = ancestor.dataset.theme;
			if (next === 'light' || next === 'dark') observedAncestorTheme = next;
		});
		observer.observe(ancestor, { attributes: true, attributeFilter: ['data-theme'] });
		return () => observer.disconnect();
	});

	// On a phone (Flow / Mobile Chat — Start & answer, steps 2–7) the chat is the pen's phone screen:
	// the nav bar (back to Chats, the title, who answers, the chat's sheet), the thread padded
	// [16,16,20,16] with messages 24 apart, your messages in the 18-round bubble, each reply under the
	// Mobile byline with its prose at 16 and the round action bar (More: regenerate), and the phone's
	// composer, whose model chip and "@ Crew" open sheets. In a project's workspace on a phone (Mobile
	// Build) the chat is the Chat tab: the same, under the workspace's own nav, so without this one's.
	const phoneGuess = () => Boolean(page.data.phone);
	const phoneWidth = phoneView(phoneGuess());
	const phone = $derived(phoneWidth.current);
	type Sheet = MobileSheetState;
	let sheet = $state<Sheet | null>(null);
	// The phone's chat flows (UX contract phone-chat-flows): questions, the plan's bar, the crew at
	// work, kept per chat.
	const flows = new PhoneFlows();
	/** A provider's retry wait seen in this turn (seconds), for the note once it went through. */
	let retryWait: number | null = null;
	let retried = $state<{ after: string; seconds: number } | null>(null);
	// What the phone's action bar shows at once, before the reload brings the saved feedback (the
	// desktop's reply bar keeps its own): put back if saving fails.
	let feedbackShown = $state<Record<string, 'liked' | 'disliked' | null>>({});
	async function copyText(text: string) {
		const ok = await navigator.clipboard
			?.writeText(text)
			.then(() => true)
			.catch(() => false);
		toasts.show(ok ? { kind: 'success', title: m.copy_done() } : { kind: 'error', title: m.action_failed() });
	}
	async function ratePhone(message: RenderedMessage, next: 'liked' | 'disliked' | null) {
		const before = feedbackShown[message.id];
		feedbackShown = { ...feedbackShown, [message.id]: next };
		if (!(await rate(message, next === 'liked' ? 'up' : next === 'disliked' ? 'down' : null))) feedbackShown = { ...feedbackShown, [message.id]: before };
	}
	let newName = $state('');

	const header = chatHeader();

	const time = appClock();
	const language = getLocale();
	const NIL = '00000000-0000-0000-0000-000000000000';

	type Pending = { key: number; text: string; status: 'sending' | 'queued' | 'failed'; reason?: string };

	function mascotForName(name: string | null | undefined): CrewId {
		if (!name) return 'nomi';
		const lower = name.trim().toLowerCase();
		const match = data.crew.rows.find((row) => row.name.toLowerCase() === lower);
		if (match?.agent) return match.agent;
		if (match?.look) return match.look;
		return crewIdOf(name);
	}

	function lookForName(name: string | null | undefined) {
		if (!name) return { agent: 'nomi' as CrewId };
		const lower = name.trim().toLowerCase();
		const match = data.crew.rows.find((row) => row.name.toLowerCase() === lower);
		if (match) {
			return {
				agent: (match.agent ?? match.look ?? 'koda') as CrewId,
				shape: match.shape,
				tone: match.tone,
			};
		}
		return { agent: crewIdOf(name) };
	}

	function crewNameOf(agentType: string): string {
		const crewId = crewOf(agentType);
		const custom = data.crew.rows.find((row) => row.agentType === agentType);
		if (custom) return custom.name;
		return CREW.find((member) => member.id === crewId)?.name ?? (agentType ? agentType.charAt(0).toUpperCase() + agentType.slice(1) : 'Nomi');
	}

	function initialTurn(status: AgentStatus | null | undefined): LiveTurn {
		if (!status) return idleTurn();
		return turnWithAgentActivity(
			idleTurn(),
			{
				agent_session_id: status.agent_session_id,
				agent_name: crewNameOf(status.agent_type),
				phase: status.current_phase,
				detail: status.current_phase_detail,
			},
			Date.now(),
		);
	}

	const chatId = $derived(data.chat.id);
	const api = $derived(`/chat/${data.chat.id}/api`);
	const outboxKey = $derived(`/chat/${data.chat.id}`);

	let messages = $state<RenderedMessage[]>(untrack(() => data.messages));
	const LOAD_RETRIES_MS = [500, 2000];
	let unloaded = $state<string[]>([]);
	// A project the crew starts here (Flow / Chat — Open the project you asked for): its card opens
	// it by itself three seconds after it arrives, unless the person stays; only a card that arrived
	// on this visit, once, and while the page is in view. The chat keeps a shortcut to it.
	const loadedAtStart = new Set(untrack(() => data.messages.map((one) => one.id)));
	const handledProjects = new Set<string>();
	let opening = $state<{ messageId: string; projectId: string; seconds: number } | null>(null);
	let openTimer: ReturnType<typeof setInterval> | null = null;
	function stayHere() {
		if (openTimer) clearInterval(openTimer);
		openTimer = null;
		opening = null;
	}
	$effect(() => {
		const last = messages.at(-1);
		if (!last || opening) return;
		const projectId = opensByItself(last, loadedAtStart, handledProjects);
		if (!projectId || document.visibilityState !== 'visible') return;
		handledProjects.add(last.id);
		opening = { messageId: last.id, projectId, seconds: 3 };
		openTimer = setInterval(() => {
			if (!opening) return;
			if (opening.seconds > 1) return void (opening = { ...opening, seconds: opening.seconds - 1 });
			const id = opening.projectId;
			stayHere();
			void goto(`${projectHref(id)}?from=${encodeURIComponent(chatId)}`);
		}, 1000);
	});
	$effect(() => () => stayHere());
	const madeProject = $derived(latestProject(messages));
	$effect(() => {
		header.project = madeProject ? { name: madeProject.name, type: madeProject.type, href: madeProject.href } : null;
	});

	let hasOlder = $state(untrack(() => data.hasOlder));
	let turn = $state<LiveTurn>(untrack(() => initialTurn(data.agentStatus)));
	let tickNow = $state(Date.now());
	let pending = $state<Pending[]>([]);
	let nextKey = 1;
	let draft = $state(
		untrack(() => {
			const carried = projectOpening.draft;
			if (carried) projectOpening.draft = '';
			return carried;
		}),
	);
	let field: HTMLTextAreaElement | undefined = $state();
	let editing = $state<string | null>(null);
	let versions = $state<Record<string, MessageVersion[]>>({});
	let viewing = $state<Record<string, number>>({});
	/** Notes kept on messages for this visit: sent after signing in again. */
	let lateNotes = $state<Record<string, string>>({});
	/** Replies whose thinking was timed live, in seconds. */
	let thoughtFor = $state<Record<string, number>>({});
	let replyTokens = $state<Record<string, { input: number; output: number }>>({});
	let madeFiles = $state<MadeFileCard[]>([]);
	const showReplyTokens = $derived(Boolean((page.data as { showReplyTokens?: boolean }).showReplyTokens));
	/** A failure retried here, folded above the reply that came after it. */
	let recovered = $state<{ after: string; reason: string; credits?: boolean } | null>(null);
	/** The reply continued after the stream was cut off, and when it was. */
	let continued = $state<{ after: string; elapsed: string } | null>(null);
	/** The stop exchange sent from here: the stopped reply says it, so its messages wait for a reload. */
	const hidden = new Set<string>();
	let online = $state(true);
	let droppedAt = $state<number | null>(null);
	let backOnline = $state(false);
	let modelKey = $state<string | null>(untrack(() => data.model?.key ?? data.models.current?.key ?? null));
	let thinking = $state<ThinkingLevel | null>(untrack(() => data.thinking));
	let moveOpen = $state(false);
	let connectedNote = $state<string | null>(null);
	let deleteOpen = $state(false);

	// Long threads: where the person is, what came in while they read further up, earlier pages.
	let scroller: HTMLElement | undefined = $state();
	let atLatest = $state(true);
	let unseen = $state(0);
	let newFromId = $state<string | null>(null);
	let loadingOlder = $state(false);
	let olderFailed = $state(false);

	const working = $derived(isWorking(turn));
	const mainStream = $derived(mainStreamOf(turn));
	const sideStreams = $derived(otherStreams(turn));
	const liveAgent = $derived(mainStream?.agent ?? turn.agent);
	const writtenText = $derived(mainStream?.reply.text ?? '');
	const steady = steadyText(() => writtenText, () => !mainStream || mainStream.reply.ended || Boolean(turn.end));
	const mainThinking = $derived(mainStream?.thinking ?? '');
	const showsLive = $derived(working || Boolean(turn.end) || writtenText !== '' || turn.settling.length > 0);
	const nameOf = (message: { agent_display_name: string | null }) => message.agent_display_name ?? 'Nomi';
	const liveNames = $derived(
		showsLive ? [...(turn.end?.status === 'interrupted' ? [] : [liveAgent ?? 'Nomi']), ...turn.streams.filter((stream) => stream.thinking).map((stream) => stream.agent ?? 'Nomi')] : [],
	);
	// A publish from before the loaded messages waits for the page it belongs to.
	const firstLoaded = $derived(hasOlder && messages[0] ? Date.parse(messages[0].created_at) : -Infinity);
	const placed = $derived(moment ? moments.map((one) => ({ ...one, alone: one.alone && Date.parse(one.at) >= firstLoaded })) : []);
	const thread = $derived(withLiveWork(threadEntries(messages, { locale: language, now: time.now, timeZone: time.timeZone, newFromId, build: build !== null, moments: placed }), liveNames));
	const entries = $derived(thread.shown);
	const crew = $derived(mentionOptions(build ? data.crew.rows.filter((row) => row.isOwn || (row.agent && BUILDERS.includes(row.agent))) : data.crew.rows));
	const v4Crew = $derived<ComposerCrewOption[]>(
		crew.map((option) => {
			if (option.kind !== 'crew') return option;
			const match = data.crew.rows.find((row) => row.name.toLowerCase() === option.name.toLowerCase());
			return {
				...option,
				shape: match?.shape,
				tone: match?.tone,
			};
		}),
	);
	const questions = $derived(pending.length > 0 || working ? null : openQuestions(entries, language));
	const askingKey = $derived(questions?.key);
	const asking = $derived.by(() => (askingKey ? untrack(() => new Asking(questions?.questions ?? [])) : null));
	const answering = $derived(asking && !asking.parked ? asking : null);
	const answersSoFar = $derived(asking && questions ? answersText(questions.asked.map((question) => ({ question })), asking.answers) : '');
	const newestWith = (kind: string) => messages.findLast((message) => message.content_blocks?.some((block) => block.kind === kind))?.id;
	const newestPlanId = $derived(newestWith('plan'));
	const newestReadyId = $derived(newestWith('build_ready'));
	const lastWentBack = $derived(entries.findLast((entry) => entry.type === 'went_back')?.went ?? null);
	const canShowLooks = $derived(data.crew.rows.some((row) => row.name === 'Sora'));
	const canBuildNow = $derived(offersBuild({ buildable, working: working || pending.length > 0, crew: data.crew.rows.map((row) => row.name), messages }));
	const models = $derived(modelMenu(data.models, modelKey));
	const modelLabel = $derived(models.flatMap((group) => group.models).find((option) => option.chosen)?.label ?? data.model?.label ?? data.models.current?.label);
	const canUseCredits = $derived(data.models.groups.some((group) => group.source === 'nomi' && group.models.some((option) => option.enabled)));
	const LEVELS: Record<ThinkingLevel, () => string> = { low: m.thinking_low, medium: m.thinking_medium, high: m.thinking_high, max: m.thinking_max };
	const thinkingChoice = $derived(
		thinking ? { label: LEVELS[thinking](), value: thinking, levels: (Object.keys(LEVELS) as ThinkingLevel[]).map((value) => ({ value, label: LEVELS[value]() })) } : undefined,
	);
	const quota = $derived(data.usage && data.usage.card.used >= 0.8 ? Math.round(data.usage.card.used * 100) : null);
	/** The failure notice the cut-off turn posted: the cut-off text is drawn in its place. */
	const cutOff = $derived.by(() => {
		if (turn.end?.status !== 'interrupted' || turn.startedAt === null) return null;
		const since = new Date(turn.startedAt - 1000).toISOString();
		return entries.findLast((entry) => entry.type === 'reply' && entry.failure && entry.message.created_at >= since)?.type === 'reply'
			? (entries.findLast((entry) => entry.type === 'reply' && entry.failure)?.type === 'reply' ? (entries.findLast((entry) => entry.type === 'reply' && entry.failure) as { message: RenderedMessage }).message.id : null)
			: null;
	});

	const liveName = $derived(liveAgent ?? 'Nomi');
	const liveHost = $derived.by(() => {
		const last = entries.at(-1);
		return showsLive && !cutOff && last?.type === 'reply' && last.bare && nameOf(last.message) === liveName ? last : null;
	});
	const openListId = $derived(working ? openList(entries) : null);

	// The shell's top bar and crew panel follow this chat. Attaching reads what the header holds,
	// which detaching changes: untracked, or each would set off the other.
	function mentionInComposer(name: string) {
		const tag = `@${name} `;
		if (!draft.toLowerCase().includes(`@${name.toLowerCase()}`)) {
			draft = draft.trim().length > 0 ? `${tag}${draft}` : tag;
		}
		requestAnimationFrame(() => {
			if (!field) return;
			field.focus();
			field.setSelectionRange(draft.length, draft.length);
		});
	}

	$effect(() => {
		const id = chatId;
		untrack(() => header.attach(id, { pick: onMenu, rename, share, mention: mentionInComposer }));
		return () => header.detach(id);
	});
	$effect(() => {
		const replied = [...new Set(messages.filter((message) => message.sender === 'assistant' && message.agent_display_name).map((message) => message.agent_display_name!))];
		header.crew = { replied, working: working ? (turn.agent ?? 'Nomi') : null };
	});
	$effect(() => {
		if (pane) return;
		header.modelLabel = modelLabel ?? null;
		header.models = models;
		header.thinking = thinkingChoice ?? null;
		header.onModel = (key: string) => void useModel(key);
		header.onThinking = (level: string) => void useThinking(level);
	});

	const V4_ROLE_SHORT: Partial<Record<CrewId, string>> = {
		nomi: 'Team lead',
		koda: 'Builder',
		dana: 'Finance',
		sora: 'Design',
		kala: 'Schedule',
		rena: 'Research',
		tara: 'Workspace',
		maya: 'Files',
		raga: 'Health',
		iris: 'Data',
	};

	function v4RoleFor(agent: CrewId): string {
		return V4_ROLE_SHORT[agent] ?? 'Crew';
	}

	function v4ThinkingSteps(chunks: string[]): ThinkingStep[] {
		const cleaned = chunks.map((c) => c.trim()).filter(Boolean);
		if (cleaned.length === 0) return [];
		return cleaned.map((text, idx) => ({
			tool: cleaned.length === 1 ? m.work_thought() : m.work_thought_step({ step: String(idx + 1) }),
			detail: text,
			kind: 'think',
		}));
	}

	function v4ThinkingElapsed(messageId?: string, ms?: number | null): string {
		if (messageId && thoughtFor[messageId]) return `${thoughtFor[messageId]}s`;
		if (ms && ms > 0) return workingFor(Math.max(1000, ms));
		return '1s';
	}

	// Another chat starts clean; the same chat reloaded keeps what came in live meanwhile.
	let shownId = untrack(() => data.chat.id);
	$effect.pre(() => {
		const incoming = data.messages;
		const id = data.chat.id;
		const older = data.hasOlder;
		untrack(() => {
			if (id !== shownId) {
				shownId = id;
				messages = incoming;
				hasOlder = older;
				turn = initialTurn(data.agentStatus);
				stoppedHere = false;
				unloaded = [];
				void readCrewAtWork();
				pending = [];
				editing = null;
				versions = {};
				viewing = {};
				recovered = null;
				continued = null;
				newFromId = null;
				unseen = 0;
				atLatest = true;
				modelKey = data.model?.key ?? data.models.current?.key ?? null;
				thinking = data.thinking;
				hidden.clear();
				uploads.clear();
				removedLine = null;
				viewer = null;
				photo = null;
				restoreDraft(id);
				flows.reset();
				retried = null;
				retryWait = null;
				return;
			}
			messages = mergeReloaded(incoming, messages, hasOlder);
			for (const message of incoming) turn = messageLanded(turn, message);
			unloaded = unloaded.filter((each) => !incoming.some((message) => message.id === each));
		});
	});

	// The live rail's clock, while the crew is at it.
	$effect(() => {
		if (!working) return;
		tickNow = Date.now();
		const timer = setInterval(() => (tickNow = Date.now()), 1000);
		return () => clearInterval(timer);
	});
	const elapsed = $derived(turn.startedAt === null ? '' : elapsedLabel(tickNow - turn.startedAt));
	/** "deepseek-flash · Working for 20s": Nomi works on the chat's model; another agent's comes from
	 * its session, and none is shown rather than a wrong one. */
	function workingMeta(stream: AgentStream | null) {
		const agent = stream?.agent ?? turn.agent;
		const model = stream?.model ?? (!agent || agent === 'Nomi' ? modelLabel : undefined);
		const since = stream?.startedAt ?? turn.startedAt ?? tickNow;
		return [model, m.chat_working_for({ time: workingFor(tickNow - since) })].filter(Boolean).join(' · ');
	}

	async function fetchMessage(id: string) {
		if (hidden.has(id)) return;
		const from = api;
		for (const wait of [...LOAD_RETRIES_MS, null]) {
			const result = await callJson<RenderedMessage>(`${from}/messages/${id}`);
			if (from !== api || hidden.has(id)) return;
			if (result.ok) {
				messages = upsert(messages, result.data);
				turn = messageLanded(turn, result.data);
				unloaded = unloaded.filter((each) => each !== id);
				return;
			}
			if (result.signedOut || result.status === 404) return;
			if (wait === null) break;
			await new Promise((resolve) => setTimeout(resolve, wait));
		}
		if (!unloaded.includes(id)) unloaded = [...unloaded, id];
	}

	function loadAgain() {
		for (const id of unloaded) void fetchMessage(id);
	}

	const ACTIVITY = new Set<ChatEvent['kind']>(['QueueChanged', 'MessageCreated', 'TurnCompleted', 'TurnFailed', 'ChatSettled']);

	function onEvent(event: ChatEvent) {
		const before = turn;
		turn = applyChatEvent(turn, event, Date.now());
		onevent?.(event);
		if (ACTIVITY.has(event.kind)) onactivity?.();
		switch (event.kind) {
			case 'AgentSessionStarted':
				flows.sessionStarted(event.agent_session_id, event.agent_display_name);
				break;
			case 'AgentSessionEnded':
				flows.sessionEnded(event.agent_session_id);
				break;
			case 'AgentPhaseChanged':
				if (event.phase === 'waiting') flows.sessionEnded(event.agent_session_id);
				else flows.sessionStarted(event.agent_session_id, event.agent_display_name ?? turn.agent ?? 'Nomi');
				if (event.phase === 'retrying') retryWait ??= retryInfo(event.detail, Date.now()).seconds;
				imageSince = event.detail === 'generate_image' ? (imageSince ?? Date.now()) : null;
				break;
			case 'TurnFailed':
				retryWait = null;
				imageSince = null;
				sayItFailed(event.error);
				break;
			case 'TurnCompleted':
				imageSince = null;
				if (retryWait !== null) retried = { after: new Date(before.startedAt ?? Date.now()).toISOString(), seconds: retryWait };
				retryWait = null;
				if (event.message_id !== NIL) {
					const timed = before.streams.findLast((stream) => stream.turnId === event.turn_job_id && stream.thoughtFor)?.thoughtFor;
					if (timed) thoughtFor = { ...thoughtFor, [event.message_id]: Math.max(1, Math.round(timed / 1000)) };
					if (before.tokens && (before.tokens.input > 0 || before.tokens.output > 0)) {
						replyTokens = { ...replyTokens, [event.message_id]: before.tokens };
					}
					void fetchMessage(event.message_id);
				}
				break;
			case 'file_generating': {
				const next: MadeFileCard = { id: event.file_id, status: 'generating', name: event.name, step: event.step, startedAt: event.started_at };
				madeFiles = madeFiles.some((f) => f.id === event.file_id)
					? madeFiles.map((f) => (f.id === event.file_id ? next : f))
					: [...madeFiles, next];
				break;
			}
			case 'file_ready': {
				const next: MadeFileCard = {
					id: event.file_id,
					status: 'ready',
					name: event.name,
					mime: event.mime,
					size: event.size,
					rows: event.rows,
					summary: event.summary,
				};
				madeFiles = madeFiles.some((f) => f.id === event.file_id)
					? madeFiles.map((f) => (f.id === event.file_id ? next : f))
					: [...madeFiles, next];
				break;
			}
			case 'file_failed': {
				const existing = madeFiles.find((f) => f.id === event.file_id);
				const next: MadeFileCard = {
					id: event.file_id,
					status: 'failed',
					name: existing?.name ?? 'File',
					code: event.code,
				};
				madeFiles = existing ? madeFiles.map((f) => (f.id === event.file_id ? next : f)) : [...madeFiles, next];
				break;
			}
			case 'MessageCreated':
			case 'MessageUpdated':
				void fetchMessage(event.message_id);
				break;
			case 'MessagesDeleted': {
			const gone = new Set(event.message_ids);
			// A reply deleted here keeps its placeholder in the thread (Share & delete, step 5).
			messages = messages.filter((message) => !gone.has(message.id) || message.id in deletedReplies);
				break;
			}
			case 'SessionRenamed':
				header.title = event.title;
				whenOnline(() => void invalidate('app:shell'));
				break;
			case 'SessionDeleted':
				if (!later.pending(chatId)) void goto('/chats', { replaceState: true });
				break;
		}
	}

	$effect(() => {
		const id = chatId;
		return connectChat({
			sessionId: id,
			handlers: {
				opened(resumed) {
					// Nothing missed is replayed: what happened meanwhile comes with a reload.
					droppedAt = null;
					whenOnline(async () => {
						await Promise.all([readCrewAtWork(resumed), invalidate('chat:page')]);
						if (resumed && id === chatId) turn = turnCaughtUp(turn);
					});
					onactivity?.();
					if (resumed) onresumed?.();
				},
				event: onEvent,
				dropped: () => (droppedAt = Date.now()),
				lost(code) {
					if (code === 4401) header.signedOutDraft = '';
					else whenOnline(() => void invalidate('chat:page'));
				},
			},
		});
	});

	// Sending. Offline, it waits in the outbox; signed out, it waits for the sign-in; refused, it
	// stays where it was written with Retry and Edit.
	async function send(text: string, options: { late?: boolean; note?: string; when?: SendWhen } = {}) {
		if (!pane && !options.late) {
			const crewLookup = crew
				.filter((c): c is Extract<(typeof crew)[number], { kind: 'crew' }> => c.kind === 'crew')
				.map((c) => ({ agent: c.agent, name: c.name }));
			const mentioned = mentionedAgents(text, crewLookup);
			if (dmAgent) {
				const others = mentioned.filter(
					(c) => c.name.toLowerCase() !== dmAgent.name.toLowerCase(),
				);
				if (others.length > 0) {
					const all = [{ agent: dmAgent.id, name: dmAgent.name }, ...others];
					const groupName = formatGroupName(all.map((a) => a.name));
					const started = await startChat(text, { model: modelKey, thinking });
					if (started.kind === 'opened') {
						const newSessionId = started.href.startsWith('/chat/') ? started.href.slice('/chat/'.length) : '';
						if (newSessionId) {
							rememberGroupChat(
								newSessionId,
								all.map((a) => a.agent),
								groupName,
								all.map((a) => a.name),
								true,
							);
						}
						toasts.show({ kind: 'info', title: `Opened group chat with ${groupName}` });
						await invalidate('app:shell');
						void goto(started.href);
						return;
					}
				}
			} else if (mentioned.length > 0) {
				const existingGroup = getGroupChat(chatId);
				if (existingGroup) {
					const baseNames =
						existingGroup.memberNames && existingGroup.memberNames.length >= 2
							? [...existingGroup.memberNames]
							: existingGroup.agents.map(
									(cid) => CREW.find((c) => c.id === cid)?.name ?? cid,
								);
					const baseLower = new Set(baseNames.map((n) => n.toLowerCase()));
					const added = mentioned.filter((c) => !baseLower.has(c.name.toLowerCase()));
					if (added.length > 0) {
						const nextAgents = [...existingGroup.agents, ...added.map((a) => a.agent)];
						const nextNames = [...baseNames, ...added.map((a) => a.name)];
						rememberGroupChat(chatId, nextAgents, formatGroupName(nextNames), nextNames, false);
						toasts.show({
							kind: 'info',
							title: `${added.map((a) => a.name).join(' & ')} joined this group`,
						});
					}
				}
			}
		}
		const local: Pending = { key: nextKey++, text, status: 'sending' };
		pending = [...pending, local];
		flows.notice = null;
		retried = null;
		newFromId = null;
		recovered = null;
		jumpToLatest();
		if (!navigator.onLine) {
			outbox.keep(outboxKey, text);
			setPending(local.key, { status: 'queued' });
			online = false;
			track('chat.send', { thread_kind: data.chat.inProjectId ? 'project' : 'dm', offline_queued: true }, { sessionId: chatId });
			return;
		}
		track(
			'chat.send',
			{
				thread_kind: data.chat.inProjectId ? 'project' : 'dm',
				has_files: text.includes('<attachment '),
				offline_queued: false,
			},
			{ sessionId: chatId },
		);
		const joining = Boolean(options.when) && working;
		if (!joining) turn = turnSent(turn, Date.now());
		stoppedHere = false;
		const result = await callJson<{ message: MessageItem; reply: MessageItem | null; stopped: boolean; taken?: Taken }>(`${api}/messages`, { method: 'POST', body: { text, when: options.when, mode: build?.mode } });
		if (result.ok) {
			if (joining && result.data.taken === 'now') turn = turnSent(turn, Date.now());
			pending = pending.filter((item) => item.key !== local.key);
			messages = upsert(messages, { ...result.data.message, content_html: '' });
			onactivity?.();
			if (options.late) lateNotes = { ...lateNotes, [result.data.message.id]: m.sent_after_signin({ time: clock(new Date(), time.timeZone) }) };
			if (options.note) sentNotes = { ...sentNotes, [result.data.message.id]: options.note };
			if (result.data.stopped) {
				// The supervisor answered on the spot: no turn is coming.
				hidden.add(result.data.message.id);
				if (result.data.reply) hidden.add(result.data.reply.id);
				messages = messages.filter((message) => !hidden.has(message.id));
				turn = turnStopped(turn, Date.now());
				stoppedHere = true;
			}
			return;
		}
		if (!joining) turn = idleTurn();
		if (result.offline) {
			outbox.keep(outboxKey, text);
			setPending(local.key, { status: 'queued' });
			online = false;
		} else if (result.signedOut) {
			pending = pending.filter((item) => item.key !== local.key);
			outbox.keep(`${outboxKey}#signin`, text);
			header.signedOutDraft = text;
		} else {
			const reason = result.status === 413 ? m.send_failed_long() : result.status === 429 ? m.send_failed_busy() : "Couldn't send that right now. Try again.";
			setPending(local.key, { status: 'failed', reason });
		}
	}

	function setPending(key: number, change: Partial<Pending>) {
		pending = pending.map((item) => (item.key === key ? { ...item, ...change } : item));
	}

	function retryPending(item: Pending) {
		pending = pending.filter((one) => one.key !== item.key);
		void send(item.text);
	}

	function editPending(item: Pending) {
		pending = pending.filter((one) => one.key !== item.key);
		restoreMessage(item.text);
	}

	function restoreMessage(text: string) {
		// Its files come back as chips (the backend reads each tag against its own records).
		const parts = splitAttachments(text);
		draft = parts.text;
		uploads.restore(parts.files.map((file) => ({ id: file.id, name: file.name, kind: file.kind, mime: file.mime ?? '', size: file.size ?? 0, status: 'ready', reference: `<attachment id="${file.id}" name="${file.name}" kind="${file.kind}" mime="${file.mime ?? ''}" size="${file.size ?? 0}"/>` })));
		field?.focus();
	}

	function cancelQueued(item: Pending) {
		outbox.take(outboxKey);
		pending = pending.filter((one) => one.key !== item.key);
	}

	/** Sends what waits on this device: from the outbox once online, or after signing in again. */
	async function flushOutbox(): Promise<boolean> {
		if (!navigator.onLine) return false;
		const late = outbox.take(`${outboxKey}#signin`);
		if (late !== null) await send(late, { late: true });
		const queued = outbox.take(outboxKey);
		if (queued === null) return late !== null;
		pending = pending.filter((item) => item.status !== 'queued');
		await send(queued);
		return true;
	}

	/** Stop: the same "stop" a person could type, answered by the supervisor (there's no endpoint). */
	let stoppedHere = $state(false);
	async function stop() {
		if (!working) return;
		const elapsed = turn.startedAt ? Date.now() - turn.startedAt : 0;
		track('chat.stream_stop', { elapsed_bucket: elapsedBucket(elapsed) }, { sessionId: chatId });
		const result = await callJson<{ message: MessageItem; reply: MessageItem | null; stopped: boolean }>(`${api}/messages`, { method: 'POST', body: { text: 'stop' } });
		if (!result.ok) {
			toasts.show({ kind: 'error', title: result.message || m.rerun_failed() });
			return;
		}
		hidden.add(result.data.message.id);
		if (result.data.reply) hidden.add(result.data.reply.id);
		messages = messages.filter((message) => !hidden.has(message.id));
		turn = turnStopped(turn, Date.now());
		stoppedHere = true;
	}

	/** Stop all (the crew-working banner): the same "stop", even while no reply of this turn streams. */
	async function stopAll() {
		if (working) return stop();
		const result = await callJson<{ message: MessageItem; reply: MessageItem | null; stopped: boolean }>(`${api}/messages`, { method: 'POST', body: { text: 'stop' } });
		if (!result.ok) toasts.show({ kind: 'error', title: result.message || m.rerun_failed() });
	}

	/** Who of the crew is at work in the chat already (the feed only says who starts from now). */
	async function readCrewAtWork(resumed = false) {
		const from = api;
		const result = await callJson<AgentStatus | null>(`${from}/agent-status`);
		if (from !== api) return;
		if (resumed) turn = turnResumed(turn);
		if (!result.ok) return;
		if (result.data) {
			const agentName = crewNameOf(result.data.agent_type);
			const atWork = result.data.current_phase !== 'waiting';
			if (atWork) flows.sessionStarted(result.data.agent_session_id, agentName);
			else flows.sessionEnded(result.data.agent_session_id);
			if (!turn.stopRequested) {
				turn = turnWithAgentActivity(
					turn,
					{
						agent_session_id: result.data.agent_session_id,
						agent_name: agentName,
						phase: result.data.current_phase,
						detail: result.data.current_phase_detail,
					},
					Date.now(),
				);
			}
			header.crew = { replied: header.crew.replied, working: atWork ? agentName : null };
			onactivity?.();
		} else if (!turn.pending && turn.openTurns.length > 0 && !turn.streams.some((stream) => stream.reply.text.trim())) {
			turn = idleTurn();
			header.crew = { replied: header.crew.replied, working: null };
		}
	}

	let continuing = $state(false);
	async function continueReply() {
		if (continuing) return;
		continuing = true;
		try {
			if (turn.end?.status === 'interrupted') continued = { after: new Date().toISOString(), elapsed: `${Math.round(turn.end.elapsedMs / 1000)}s` };
			await send(m.reply_continue_message());
		} finally {
			continuing = false;
		}
	}

	// The latest turn running again: the person's message edited, or the reply asked for again.
	function rerunStarted(done: RerunResult, update: Partial<RenderedMessage>) {
		messages = afterRerun(messages, done.message_id, { versions: done.total - 1, ...update });
		const { [done.message_id]: _dropped, ...rest } = versions;
		versions = rest;
		viewing = { ...viewing, [done.message_id]: 0 };
		turn = turnSent(turn, Date.now());
		jumpToLatest();
	}

	async function regenerate(replyId: string, style: RegenerateStyle) {
		track('chat.reply_action', { action: 'regenerate', style }, { sessionId: chatId });
		const result = await callJson<RerunResult>(`${api}/messages/${replyId}/regenerate`, { method: 'POST', body: { style } });
		if (!result.ok) return void toasts.show({ kind: 'error', title: m.rerun_failed(), detail: result.message || undefined });
		rerunStarted(result.data, {});
	}

	async function saveEdit(message: RenderedMessage, text: string) {
		const result = await callJson<RerunResult>(`${api}/messages/${message.id}`, { method: 'PATCH', body: { text } });
		if (!result.ok) return void toasts.show({ kind: 'error', title: m.rerun_failed(), detail: result.message || undefined });
		editing = null;
		rerunStarted(result.data, { content: text, edited_at: result.data.edited_at });
	}

	/** Steps between the takes of a person's message; the earlier ones load once. */
	async function step(message: RenderedMessage, to: number) {
		const total = (message.versions ?? 0) + 1;
		if (to < 1 || to > total) return;
		if (to < total && !versions[message.id]) {
			const result = await callJson<MessageVersion[]>(`${api}/messages/${message.id}/versions`);
			if (!result.ok) return void toasts.show({ kind: 'error', title: m.versions_failed() });
			versions = { ...versions, [message.id]: result.data };
		}
		viewing = { ...viewing, [message.id]: to === total ? 0 : to };
	}

	async function rate(message: RenderedMessage, rating: 'up' | 'down' | null): Promise<boolean> {
		if (rating) track('chat.reply_action', { action: rating === 'up' ? 'like' : 'dislike' }, { sessionId: chatId });
		const result = rating
			? await callJson(`${api}/messages/${message.id}/feedback`, { method: 'PUT', body: { rating } })
			: await callJson(`${api}/messages/${message.id}/feedback`, { method: 'DELETE' });
		if (!result.ok) toasts.show({ kind: 'error', title: m.feedback_failed() });
		return result.ok;
	}

	async function dislike(message: RenderedMessage, feedback: Dislike): Promise<boolean> {
		const result = await callJson(`${api}/messages/${message.id}/feedback`, { method: 'PUT', body: { rating: 'down', ...feedback } });
		if (!result.ok) toasts.show({ kind: 'error', title: m.feedback_failed() });
		return result.ok;
	}

	let retryingId = $state<string | null>(null);
	const hasOtherModel = $derived(data.models.groups.some((group) => group.models.some((option) => option.enabled && option.key !== modelKey)));

	async function retryRun(message: RenderedMessage, reason: string, credits = false) {
		if (retryingId !== null) return;
		retryingId = message.id;
		try {
			const result = await callJson(`${api}/messages/${message.id}/retry`, { method: 'POST' });
			if (!result.ok) return void toasts.show({ kind: 'error', title: m.retry_failed(), detail: result.message || undefined });
			messages = messages.filter((one) => one.id !== message.id);
			recovered = { after: new Date().toISOString(), reason, credits };
			turn = turnSent(turn, Date.now());
		} finally {
			if (retryingId === message.id) retryingId = null;
		}
	}

	async function useModel(key: string): Promise<boolean> {
		const result = await callJson(`${api}/model`, { method: 'PUT', body: { key } });
		if (!result.ok) {
			const refused = result.status === 402 || result.status === 404;
			toasts.show({
				kind: 'error',
				title: m.model_failed(),
				detail: modelSwitchProblem(result),
				action: refused ? { label: m.action_choose_model(), onclick: chooseModel } : { label: m.action_retry(), onclick: () => void useModel(key) },
			});
			return false;
		}
		modelKey = key;
		return true;
	}

	async function useThinking(level: string) {
		const before = thinking;
		thinking = level as ThinkingLevel;
		const result = await callJson(`${api}/thinking`, { method: 'PUT', body: { level } });
		if (!result.ok) {
			thinking = before;
			toasts.show({ kind: 'error', title: m.thinking_failed() });
		}
	}

	/** The model picker in the composer, opened from a failure's "Choose a model". */
	function openModelPicker() {
		const chip = [...document.querySelectorAll<HTMLButtonElement>('[data-composer] button[aria-haspopup="menu"]')].find(
			(button) => button.classList.contains('mp-trigger') || (modelLabel && button.textContent?.includes(modelLabel)),
		);
		chip?.click();
	}

	function failureActions(message: RenderedMessage, failure: { kind: Parameters<typeof failureView>[0]; text: string; retry: boolean }) {
		const view = failureView(failure.kind, { retry: failure.retry, canUseCredits });
		const ACTIONS: Record<FailureAction, { label: string; icon?: typeof RotateCcw; onclick?: () => void; href?: string }> = {
			retry: { label: m.action_retry(), icon: RotateCcw, onclick: () => retryRun(message, failure.text) },
			credits: {
				label: m.action_switch_credits(),
				icon: Sparkles,
				onclick: async () => {
					const credits = data.models.groups.find((group) => group.source === 'nomi')?.models.find((option) => option.enabled);
					if (credits && (await useModel(credits.key)) && failure.retry) await retryRun(message, failure.text);
				},
			},
			models: { label: m.action_choose_model(), icon: Cpu, onclick: openModelPicker },
			own_key: { label: m.action_own_key(), icon: KeyRound, href: '/settings/models' },
			upgrade: { label: m.action_upgrade(), icon: ArrowUpRight, href: '/settings/plan' },
			new_chat: { label: m.action_new_chat(), icon: FilePlus2, href: '/chat/new' },
		};
		return { title: view.title, actions: view.actions.map((action) => ACTIONS[action]) };
	}

	const chooseModel = () => (phone ? void (sheet = { kind: 'model' }) : openModelPicker());

	function wayOut(message: RenderedMessage, failure: Failure) {
		if (phone) return phoneFailure(message, failure).primary;
		const { actions } = failureActions(message, failure);
		return failure.kind === 'no_credits' ? actions.at(-1) : actions[0];
	}

	function sayItFailed(error: string) {
		const failure: Failure = { kind: failureKind(error), text: error, retry: true };
		const label = wayOut({ id: '' } as RenderedMessage, failure)?.label;
		toasts.show({
			kind: 'error',
			title: failureView(failure.kind, { retry: true, canUseCredits }).title,
			detail: failure.kind === 'other' ? error || undefined : undefined,
			action: label ? { label, onclick: takeTheWayOut } : undefined,
		});
	}

	function takeTheWayOut() {
		const message = messages.findLast((one) => failureOf(one));
		const failure = message && failureOf(message);
		const way = message && failure && wayOut(message, failure);
		if (!way) return void jumpToLatest(true);
		if (way.href) return void goto(way.href);
		way.onclick?.();
	}

	const peopleHelp = $derived(
		build && needsPeople(messages)
			? { label: m.note_help(), href: '/settings/help', onclick: () => helpDraft.fill({ text: m.note_help_stopped({ project: build.project.name }), project: build.project }) }
			: null,
	);
	const failureBody = (failure: { kind: string; text: string }) => (build && failure.kind === 'quota' ? `${failure.text} ${m.note_quota_kept()}` : failure.text);

	/** A failure on a phone (Errors & recovery AyrHG): the phone's title and labels, the desktop's moves. */
	function phoneFailure(message: RenderedMessage, failure: { kind: Parameters<typeof failureView>[0]; text: string; retry: boolean }) {
		const choices = data.models.groups.flatMap((group) => group.models.filter((option) => option.enabled).map((option) => ({ key: option.key, label: option.label, context: option.context })));
		const view = phoneFailureView(failure.kind, { retry: failure.retry, canUseCredits, models: choices, current: modelKey });
		const credits = data.models.groups.find((group) => group.source === 'nomi')?.models.find((option) => option.enabled);
		const toAction = (action: PhoneFailureAction) => {
			switch (action.action) {
				case 'retry':
					return { label: action.label, icon: RotateCcw, onclick: () => void retryRun(message, failure.text) };
				case 'credits':
					// No icon: the pen's sparkles are banned by Nomi's UI rules (AGENTS.md §9).
					return { label: action.label, onclick: async () => void (credits && (await useModel(credits.key)) && failure.retry && (await retryRun(message, failure.text, true))) };
				case 'switch':
					return { label: action.label, onclick: async () => void (action.model && (await useModel(action.model)) && failure.retry && (await retryRun(message, failure.text))) };
				case 'models':
					return { label: action.label, onclick: () => (sheet = { kind: 'model', ...(failure.retry && { retry: { message, reason: failure.text } }) }) };
				case 'own_key':
					return { label: action.label, icon: KeyRound, href: '/settings/models' };
				case 'upgrade':
					return { label: action.label, icon: ArrowUpRight, href: '/settings/plan' };
				case 'new_chat':
					return { label: action.label, icon: FilePlus2, href: '/chat/new' };
			}
		};
		const [primary, secondary] = view.actions.map(toAction);
		const usage = failure.kind === 'quota' ? data.usage : null;
		return {
			title: view.title,
			primary,
			secondary,
			tag: usage ? usage.card.plan : undefined,
			meta: usage ? m.phone_credits_out_meta({ used: usage.tokens.used, allowance: usage.tokens.total, date: resetsOn(time.now, language, time.timeZone) }) : modelLabel,
		};
	}

	// The chat itself: its menu, rename, pin, move, export, share, delete.
	function onMenu(action: ChatAction) {
		if (action === 'rename') header.renaming = true;
		else if (action === 'pin') void pin();
		else if (action === 'move') moveOpen = true;
		else if (action === 'export') exportChat();
		else if (action === 'share') void share();
		else if (action === 'delete') deleteOpen = true;
	}

	const shownTitle = $derived(header.shown(chatId, 'title', data.chat.title));
	const mobileHeaderWho = $derived.by(() => {
		const rawName = dmAgent?.name ?? (working ? (turn.agent ?? 'Nomi') : (messages.findLast((message) => message.sender === 'assistant' && message.agent_display_name)?.agent_display_name ?? 'Nomi'));
		return { ...lookForName(rawName), name: rawName };
	});
	const mobileHeaderTitle = $derived(groupMembers.length > 1 ? (groupTitle || shownTitle || m.nav_new_chat()) : mobileHeaderWho.name);
	const mobileHeaderSubtitle = $derived.by(() => {
		if (working) return 'Thinking…';
		if (latestApproval) return m.phone_approval_nav({ agent: latestApproval });
		if (projectName) return projectName;
		if (groupMembers.length > 1) return `${groupMembers.length} crew`;
		return 'Main chat';
	});
	const hasMobileTopBanners = $derived(
		Boolean(phone && !pane && (madeProject || !online || backOnline || quota !== null || flows.working.length > 0)),
	);
	/** The project the chat is filed under: what the page loaded, or where it was just moved. */
	const projectName = $derived(header.shown(chatId, 'meta', data.projects.find((one) => one.id === data.chat.inProjectId)?.name ?? null));
	/** Who of the crew waits on an approval in the latest reply. */
	const latestApproval = $derived.by(() => {
		const reply = messages.findLast((message) => message.sender === 'assistant');
		const waiting = (reply?.content_blocks ?? []).some((block) => block.kind === 'approval_request' && (block as { status?: string }).status === 'pending');
		return waiting ? nameOf(reply!) : null;
	});
	const pinned = $derived(header.shown(chatId, 'pinned', data.chat.pinned));
	// The chat's sheet says how many messages it holds and who answers (W3a8j G8cFz: "14 messages ·
	// Dana"); the count only once every message is loaded, so it's never short.
	const chatSubtitle = $derived.by(() => {
		const name = working ? (turn.agent ?? 'Nomi') : (messages.findLast((message) => message.sender === 'assistant' && message.agent_display_name)?.agent_display_name ?? 'Nomi');
		return hasOlder ? name : m.chat_sheet_subtitle({ count: messages.length, name });
	});
	// A reply asked for again on another model (Message controls lVDqs, "With another model"): the
	// chat moves to that model (the composer's chip says so), then the turn runs again on it.
	const otherModels = $derived(models.flatMap((group) => group.models).filter((option) => !option.chosen));
	async function regenerateWith(replyId: string, key: string) {
		if (await useModel(key)) {
			track('chat.reply_action', { action: 'regenerate_model', style: 'model' }, { sessionId: chatId });
			await regenerate(replyId, 'again');
		}
	}
	/**
	 * Select text (Message controls sKD62): your message's text, selected in place for the phone's own
	 * handles, once its sheet is gone (and the focus it gives back, which would take the selection).
	 */
	function selectText(id: string) {
		void tick().then(() =>
			requestAnimationFrame(() => {
				const text = document.querySelector(`[data-message-id="${id}"] p`);
				if (!text) return;
				if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
				getSelection()?.selectAllChildren(text);
			}),
		);
	}

	async function patch(body: Record<string, unknown>): Promise<boolean> {
		const result = await callJson(`${api}/session`, { method: 'PATCH', body });
		if (!result.ok) toasts.show({ kind: 'error', title: m.chat_change_failed(), detail: result.message || undefined });
		else void invalidate('app:shell');
		return result.ok;
	}

	async function rename(name: string) {
		header.renaming = false;
		const before = shownTitle;
		const next = name.trim();
		if (!next || next === before) return;
		header.title = next;
		const existingGroup = getGroupChat(chatId);
		if (existingGroup) renameGroupChat(chatId, next);
		if (!(await patch({ title: next }))) {
			header.title = before;
			if (existingGroup) renameGroupChat(chatId, existingGroup.name);
		}
	}

	async function pin() {
		const next = !pinned;
		if (!(await patch({ pinned: next }))) return;
		header.pinned = next;
		toasts.show({ kind: 'success', title: next ? m.chat_pinned_toast() : m.chat_unpinned_toast() });
	}

	async function move(projectId: string) {
		const before = data.chat.inProjectId;
		const project = data.projects.find((one) => one.id === projectId);
		if (!(await patch({ in_project_id: projectId }))) return;
		header.meta = project?.name ?? null;
		toasts.show({
			kind: 'success',
			icon: FolderCheck,
			title: m.chat_moved({ project: project?.name ?? '' }),
			// The pen's NCfNM says a shared workspace's members can see it now; the backend keeps a filed
			// chat private (moveTargets), so the detail says that instead (AGENTS.md §9).
			detail: m.chat_moved_detail(),
			duration: 10_000,
			action: {
				label: m.action_undo(),
				onclick: async () => {
					if (await patch({ in_project_id: before })) header.meta = data.projects.find((one) => one.id === before)?.name ?? data.meta;
				},
			},
		});
	}

	function exportChat() {
		const url = URL.createObjectURL(new Blob([chatMarkdown(shownTitle, messages, m.export_you())], { type: 'text/markdown;charset=utf-8' }));
		const anchor = document.createElement('a');
		anchor.href = url;
		anchor.download = chatFileName(shownTitle);
		anchor.click();
		URL.revokeObjectURL(url);
	}

	// Share & delete (TnscX): a link to the whole chat (the top bar's Share) or one reply (the reply's
	// Share), masked and open to anyone for 7 days at first; the dialog changes what it shares, who
	// may open it and for how long, on the same link.
	type ShareLink = { id: string; token: string; scope: 'chat' | 'reply'; message_id: string | null; mask: boolean; anyone: boolean; files_open?: boolean; expires_at: string | null; preview: string; preview_by: string | null; chat_messages: number };
	const EXPIRY = [7, 30, null, 1] as const;
	let shareOpen = $state(false);
	let shareLink = $state<ShareLink | null>(null);
	let shareDays = $state<(typeof EXPIRY)[number]>(7);
	let shareReply = $state<string | null>(null);
	const shareUrl = $derived(shareLink ? `${page.url.origin}/shared/${shareLink.token}` : '');
	const chatHasFiles = $derived(
		madeFiles.some((f) => f.status === 'ready') || messages.some((msg) => splitAttachments(msg.content).files.length > 0),
	);

	async function saveShare(settings: { scope: 'chat' | 'reply'; mask: boolean; anyone: boolean; files_open?: boolean }, days: (typeof EXPIRY)[number]) {
		const effectiveScope: 'chat' | 'reply' = settings.scope === 'reply' && shareReply ? 'reply' : 'chat';
		const filesOpen = settings.mask ? false : Boolean(settings.files_open);
		const body = { ...settings, files_open: filesOpen, scope: effectiveScope, message_id: effectiveScope === 'reply' ? shareReply : null, expires_in_days: days };
		const result = shareLink ? await callJson<ShareLink>(`${api}/share/${shareLink.id}`, { method: 'PUT', body }) : await callJson<ShareLink>(`${api}/share`, { method: 'POST', body });
		if (!result.ok) return void toasts.show({ kind: 'error', title: m.link_failed() });
		shareLink = result.data;
		shareDays = days;
		track('chat.share_action', { action: 'create', scope: settings.scope, mask: settings.mask }, { sessionId: chatId });
	}

	async function share(replyId?: string) {
		shareLink = null;
		shareReply = replyId ?? null;
		await saveShare({ scope: replyId ? 'reply' : 'chat', mask: true, anyone: true, files_open: false }, 7);
		if (shareLink) shareOpen = true;
	}

	async function copyShare() {
		await navigator.clipboard?.writeText(shareUrl).catch(() => undefined);
		track('chat.share_action', { action: 'copy', scope: shareReply ? 'reply' : 'chat' }, { sessionId: chatId });
		toasts.show({ kind: 'success', title: m.link_copied(), detail: shareUrl.replace(/^https?:\/\//, '') });
	}

	// Delete reply (Share & delete yoVD6, steps 4–5): asked first in an action sheet that says what
	// goes with it (the backend's preview: what the reply's cards made); then a placeholder stands
	// in the thread and offers Undo (on a computer a toast does too) for ten seconds before the reply goes for good, as a
	// deleted chat does (the backend can't bring a reply back). Leaving the page deletes it at once.
	let replyDelete = $state<{ message: RenderedMessage; body: string } | null>(null);
	let deletedReplies = $state<Record<string, 'waiting' | 'gone'>>({});
	async function askDeleteReply(message: RenderedMessage) {
		const result = await callJson<DeletePreview>(`${api}/messages/${message.id}/delete`);
		if (!result.ok) return void toasts.show({ kind: 'error', title: m.reply_delete_failed(), detail: result.message || undefined });
		const made = [...result.data.reminders, ...result.data.plans, ...result.data.tasks, ...result.data.transactions, ...result.data.files].map((item) => item.label);
		replyDelete = { message, body: made.length ? m.delete_reply_body_phone_items({ items: made.join(', ') }) : m.delete_reply_body_phone() };
	}
	function deleteReplyLater(message: RenderedMessage) {
		const id = message.id;
		const path = `${api}/messages/${id}`;
		replyDelete = null;
		deletedReplies = { ...deletedReplies, [id]: 'waiting' };
		later.schedule(
			`reply:${id}`,
			() => {
				void fetch(path, { method: 'DELETE', keepalive: true })
					.then((response) => {
						if (!response.ok) throw new Error(String(response.status));
						deletedReplies = { ...deletedReplies, [id]: 'gone' };
					})
					.catch(() => {
						const { [id]: _back, ...rest } = deletedReplies;
						deletedReplies = rest;
						toasts.show({ kind: 'error', title: m.reply_delete_failed() });
					});
			},
			10_000,
		);
		if (!phone) toasts.show({ kind: 'info', icon: Trash2, title: m.reply_deleted(), detail: m.reply_deleted_detail(), duration: 10_000, action: { label: m.action_undo(), onclick: () => undoDeleteReply(id) } });
	}
	function undoDeleteReply(id: string) {
		if (!later.undo(`reply:${id}`)) return;
		const { [id]: _back, ...rest } = deletedReplies;
		deletedReplies = rest;
	}

	/** Deleted after ten seconds to undo, from Home; leaving the page deletes it at once. */
	async function deleteChat() {
		deleteOpen = false;
		const id = chatId;
		const count = messages.length;
		header.leaving = [...header.leaving, id];
		later.schedule(
			id,
			() => {
				void fetch(`/chat/${id}/api/session`, { method: 'DELETE', keepalive: true })
					.then((response) => {
						if (!response.ok) throw new Error(String(response.status));
						return invalidate('app:shell');
					})
					.catch(() => {
						header.leaving = header.leaving.filter((one) => one !== id);
						toasts.show({ kind: 'error', title: m.chat_delete_failed() });
					})
					.finally(() => (header.leaving = header.leaving.filter((one) => one !== id)));
			},
			10_000,
		);
		await goto('/');
		toasts.show({
			kind: 'info',
			icon: Trash2,
			title: m.chat_deleted(),
			detail: m.chat_deleted_detail({ count }),
			duration: 10_000,
			action: {
				label: m.action_undo(),
				onclick: () => {
					if (later.undo(id)) {
						void goto(`/chat/${id}`).finally(() => {
							header.leaving = header.leaving.filter((one) => one !== id);
						});
					}
				},
			},
		});
	}

	// Scrolling: new things follow while the person is at the latest; scrolled up, they're counted
	// on the pill and the NEW divider marks where they start. The person's own message brings them back.
	let lastTop = 0;
	let lastRoom = 0;
	let lastLength = 0;
	function onscroll() {
		if (!scroller) return;
		const { scrollTop, scrollHeight, clientHeight } = scroller;
		if (scrollTop < 240) void loadOlder();
		const left = scrollHeight - scrollTop - clientHeight;
		const reflowed = scrollHeight < lastLength || clientHeight !== lastRoom;
		const wentUp = scrollTop < lastTop && left > 4;
		lastTop = scrollTop;
		lastRoom = clientHeight;
		lastLength = scrollHeight;
		if (wentUp && reflowed && atLatest) return jumpToLatest();
		if (wentUp) atLatest = false;
		else if (left < 80) atLatest = true;
		if (atLatest) unseen = 0;
	}

	function jumpToLatest(smooth = false) {
		atLatest = true;
		unseen = 0;
		void tick().then(() => scroller?.scrollTo({ top: scroller.scrollHeight, behavior: smooth ? 'smooth' : 'instant' }));
	}

	let seenCount = -1;
	let prepending = false;
	$effect(() => {
		const count = messages.length;
		const added = seenCount < 0 ? 0 : count - seenCount;
		seenCount = count;
		void steady.shown;
		void turn.settling.length;
		void pending.length;
		void placed.length;
		if (prepending) return;
		untrack(() => {
			if (atLatest) jumpToLatest();
			else if (added > 0) {
				if (newFromId === null) newFromId = messages[count - added]?.id ?? null;
				unseen += added;
			}
		});
	});

	$effect(() => {
		if (!scroller) return;
		const resized = new ResizeObserver(() => atLatest && scroller?.scrollTo({ top: scroller.scrollHeight }));
		resized.observe(scroller);
		return () => resized.disconnect();
	});

	async function loadOlder() {
		const first = messages[0];
		if (loadingOlder || !hasOlder || !first) return;
		loadingOlder = true;
		olderFailed = false;
		const result = await callJson<{ messages: RenderedMessage[]; hasOlder: boolean }>(`${api}/messages?before=${encodeURIComponent(first.id)}`);
		if (result.ok && scroller) {
			const fromBottom = scroller.scrollHeight - scroller.scrollTop;
			prepending = true;
			messages = prependOlder(result.data.messages, messages);
			hasOlder = result.data.hasOlder;
			await tick();
			scroller.scrollTop = scroller.scrollHeight - fromBottom;
			prepending = false;
		} else olderFailed = true;
		loadingOlder = false;
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.defaultPrevented || document.querySelector('dialog[open], [role="dialog"], [role="menu"], [role="listbox"]')) return;
		if (event.key === 'Escape' && working) {
			event.preventDefault();
			void stop();
		} else if (event.key === 'F2') {
			event.preventDefault();
			header.renaming = true;
		}
	}

	onMount(() => {
		// Back from connecting an app the crew asked for: say so once, then drop the mark from the address.
		const url = new URL(location.href);
		if (url.searchParams.get('connected') === 'google') {
			connectedNote = m.chat_connected_google();
			url.searchParams.delete('connected');
			history.replaceState(history.state, '', url);
		}
		online = navigator.onLine;
		let hide: ReturnType<typeof setTimeout> | undefined;
		const offline = () => {
			online = false;
			backOnline = false;
		};
		const back = async () => {
			online = true;
			backOnline = await flushOutbox();
			clearTimeout(hide);
			hide = setTimeout(() => (backOnline = false), 4000);
		};
		window.addEventListener('offline', offline);
		window.addEventListener('online', back);
		// Signed back in (or reloaded) with a message waiting: it goes now.
		void flushOutbox();
		restoreDraft(chatId);
		void readCrewAtWork();
		const onVisible = () => {
			if (document.visibilityState === 'visible') void readCrewAtWork();
		};
		document.addEventListener('visibilitychange', onVisible);
		if (!matchMedia('(pointer: coarse)').matches) field?.focus();
		jumpToLatest();
		return () => {
			clearTimeout(hide);
			window.removeEventListener('offline', offline);
			window.removeEventListener('online', back);
			document.removeEventListener('visibilitychange', onVisible);
		};
	});

	const replyMeta = (message: RenderedMessage, turnStart: string | null, extra?: string) =>
		[clock(message.created_at, time.timeZone), turnDuration(turnStart, message.created_at), extra].filter(Boolean).join(' · ');
	const reasoningLabel = (id: string) => (thoughtFor[id] ? m.reasoning_thought_for_time({ time: workingFor(thoughtFor[id] * 1000) }) : m.reasoning_thinking());
	/** What the crew is doing, in words, while nothing is written yet. */
	const phaseLabel = $derived.by(() => {
		const phase = turn.phase;
		if (!phase) return m.phase_working();
		if (phase.phase === 'retrying') return m.phase_retrying_in({ time: elapsedLabel(retryInfo(phase.detail, tickNow).seconds * 1000) });
		if (phase.phase === 'calling_tool') return m.phase_calling_tool({ tool: [phase.detail, phase.subject].filter(Boolean).join(' · ') });
		if (phase.phase === 'writing_reply') return m.phase_writing();
		if (phase.phase === 'thinking') return m.reasoning_thinking();
		return m.phase_working();
	});
	const stepsOf = (stream: AgentStream | null): ThinkingStep[] =>
		allSteps(
			thread.saved[(stream ? stream.agent : liveAgent) ?? 'Nomi']?.activities ?? [],
			turn.activities.filter((step) => !stream || step.by === stream.key).map((step) => ({ tool: workVerb(step.tool), target: step.target, kind: step.kind })),
		);
	const liveMeta = $derived.by(() => {
		if (working && !turn.end) return mainThinking || !writtenText ? '' : workingMeta(mainStream);
		return [clock(new Date(turn.startedAt ?? Date.now()), time.timeZone), turn.end?.status === 'stopped' ? m.meta_stopped() : undefined].filter(Boolean).join(' · ');
	});
	const linesOf = (stream: AgentStream | null) => (stream?.reply.file?.lines ? m.work_lines({ count: String(stream.reply.file.lines) }) : undefined);
	function workingLabel(stream: AgentStream | null): string {
		if (stream?.reply.file && stream.reply.tool) return workLabel(stream.reply.tool.name, stream.reply.file.path);
		if (stream && stream !== mainStream) return m.reasoning_thinking();
		if (turn.phase?.phase === 'calling_tool' && turn.phase.detail) return workLabel(turn.phase.detail, turn.phase.subject);
		if (turn.phase?.phase === 'running_command') return workLabel('run_command');
		return phaseLabel;
	}
	const thinkingLabels = (stream: AgentStream | null = null): ThinkingLabels => ({
		working: workingLabel(stream),
		done: (time) => m.work_took({ time }),
		steps: (count) => (count === 1 ? m.work_steps_one() : m.work_steps({ count: String(count) })),
		finished: m.work_finished(),
	});
	const SHORT_DROP_MS = 3000;
	const trouble = $derived(turnTrouble(turn, online && (droppedAt === null || tickNow - droppedAt < SHORT_DROP_MS), tickNow));
	const troubleText = $derived.by(() => {
		if (trouble === 'offline') return m.chat_connection_lost();
		if (trouble === 'slow') return m.chat_slow();
		if (trouble !== 'retrying') return null;
		return retrying?.seconds ? m.phone_retrying_in({ time: countdown(retrying.seconds) }) : m.phone_retrying_now();
	});
	const retrying = $derived(turn.phase?.phase === 'retrying' ? retryInfo(turn.phase.detail, tickNow) : null);

	// Files (UX contract audit-chat-files: G3, G4, G6, G12, built on what the backend has). Each file
	// uploads the moment it's picked; a message carries the ready ones as reference tags after its
	// text. A picture with a model that can't see it waits on the fix line (Switch model, Send text
	// only); a file that failed or was refused keeps Send off until it's retried or removed. What's in
	// the composer is kept for a trip to Settings and back (draft.ts).
	let picker: HTMLInputElement | undefined = $state();
	let dragDepth = $state(0);
	const draggingFiles = $derived(dragDepth > 0);
	let liveText = $state('');
	let alertText = $state('');
	/** "bca-oct-2026.pdf removed · 1 file ready", after a file that didn't make it is taken out. */
	let removedLine = $state<string | null>(null);
	/** Notes on messages sent from here ("Sent without …"): nothing in the backend keeps them. */
	let sentNotes = $state<Record<string, string>>({});
	let visionOpen = $state(false);
	let switchButton: HTMLButtonElement | undefined = $state();
	$effect(() => {
		if (!pane && warning && switchButton) switchButton.focus();
	});
	/** The failed file whose sheet is open, on a phone. */
	let fileSheet = $state<Chip | null>(null);
	const fixId = $props.id();

	const uploads = new ComposerUploads({
		announce: ({ kind, name }) => {
			if (kind === 'failed') alertText = m.files_live_failed({ name });
			else liveText = kind === 'uploaded' ? m.files_live_uploaded({ name }) : m.files_live_rejected({ name });
		},
		discard: (id) => void fetch(`/attachments/${id}`, { method: 'DELETE', keepalive: true }).catch(() => undefined),
	});

	const currentModel = $derived(data.models.groups.flatMap((group) => group.models).find((option) => option.key === modelKey));
	const canSee = $derived(seesImages(currentModel));
	/** The chips as they show: a ready picture the model can't see is a warning. */
	const chips = $derived(uploads.chips.map((chip): Chip => (chip.status === 'ready' && chip.uploaded?.kind === 'image' && !canSee ? { ...chip, status: 'warning' } : chip)));
	const blocked = $derived(blockedReason(chips));
	const warning = $derived(blocked?.kind === 'warning');
	const blockedText = $derived<string | true | undefined>(
		!blocked ? undefined : blocked.kind === 'rejected' ? m.files_hint_rejected({ name: blocked.name }) : blocked.kind === 'failed' ? (blocked.count === 1 ? m.files_hint_failed_one() : m.files_hint_failed_many({ count: String(blocked.count) })) : true,
	);
	const REASONS = { connection_lost: m.files_reason_connection_lost, server_error: m.files_reason_server_error, storage_full: m.files_reason_storage_full, too_large: m.files_reason_too_large, rejected: m.files_reason_server_error };

	type FileReadOutcome = { result: 'ok' | 'locked' | 'no_text' | 'damaged' | 'partial'; read?: number; total?: number };
	type FileEstimate = {
		tokens: number;
		payer: 'credits' | 'byok';
		provider_label: string;
		cost_idr?: number;
		plan?: { used_pct: number; after_pct: number };
		threshold_tokens: number;
	};
	let fileReads = $state<Record<string, FileReadOutcome>>({});
	let fileEstimate = $state<FileEstimate | null>(null);

	$effect(() => {
		if (!browser || pane) return;
		const readyNonImages = uploads.uploaded.filter((file) => file.kind !== 'image' && !(file.id in fileReads));
		if (readyNonImages.length === 0) return;
		let cancelled = false;
		const timers: ReturnType<typeof setTimeout>[] = [];
		for (const file of readyNonImages) {
			const poll = async (attempt: number) => {
				if (cancelled) return;
				const response = await fetch(`/attachments/${encodeURIComponent(file.id)}`).catch(() => null);
				if (cancelled || !response?.ok) return;
				const info = (await response.json().catch(() => null)) as { read?: FileReadOutcome | null } | null;
				if (cancelled) return;
				if (info?.read?.result) {
					fileReads = { ...fileReads, [file.id]: info.read };
					return;
				}
				if (attempt < 4) {
					timers.push(setTimeout(() => void poll(attempt + 1), 1500));
				}
			};
			void poll(0);
		}
		return () => {
			cancelled = true;
			for (const timer of timers) clearTimeout(timer);
		};
	});

	$effect(() => {
		if (!browser || pane) return;
		const ids = uploads.uploaded.map((file) => file.id);
		const key = modelKey;
		if (ids.length === 0 || !key) {
			fileEstimate = null;
			return;
		}
		const controller = new AbortController();
		void fetch('/attachments/estimate', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ attachment_ids: ids, model_key: key }),
			signal: controller.signal,
		})
			.then((res) => (res.ok ? res.json() : null))
			.then((body: FileEstimate | null) => {
				if (!controller.signal.aborted && body && typeof body.tokens === 'number') {
					fileEstimate = body;
				}
			})
			.catch(() => {
				if (!controller.signal.aborted) fileEstimate = null;
			});
		return () => controller.abort();
	});

	function formatEstimateLine(est: FileEstimate): string {
		const parts = [`~${formatTokens(est.tokens)} tokens`];
		if (est.payer === 'credits' && est.plan) {
			const delta = Math.max(0, Math.round(est.plan.after_pct - est.plan.used_pct));
			parts.push(delta > 0 ? `+${delta}% of monthly allowance` : `${Math.round(est.plan.after_pct)}% of allowance`);
		} else if (est.cost_idr && est.cost_idr > 0) {
			parts.push(`~Rp ${Math.round(est.cost_idr).toLocaleString('id-ID')}`);
		} else if (est.provider_label) {
			parts.push(est.provider_label);
		}
		return parts.join(' · ');
	}

	function chipDetail(chip: Chip): string {
		if (chip.status === 'uploading') {
			const progress = m.files_progress(progressParts(chip.progress ?? 0, chip.size));
			return chip.again ? m.files_again({ progress }) : progress;
		}
		if (chip.status === 'failed') return m.files_upload_failed({ reason: REASONS[chip.failure ?? 'server_error']() });
		if (chip.status === 'rejected') return extensionOf(chip.name) ? m.files_rejected({ ext: extensionOf(chip.name) }) : m.files_rejected_plain();
		if (chip.status === 'warning') return m.files_model_warning({ model: modelLabel ?? '' });
		const read = chip.uploaded ? fileReads[chip.uploaded.id] : undefined;
		if (read?.result === 'locked') return 'Password-protected — remove password to read';
		if (read?.result === 'no_text') return 'No readable text found';
		if (read?.result === 'damaged') return "Couldn't open this file";
		if (read?.result === 'partial' && read.read && read.total) return `Read ${read.read} of ${read.total} · ${formatBytes(chip.size)}`;
		return `${kindLabel({ name: chip.name, kind: chip.uploaded?.kind ?? '' })} · ${formatBytes(chip.size)}`;
	}

	// The warning is said once as it appears; focus moves to Switch model (ModelFix).
	let warned = false;
	$effect(() => {
		if (warning && !warned) liveText = m.files_live_warning({ model: modelLabel ?? '' });
		warned = warning;
	});

	function pickFiles(event: Event & { currentTarget: HTMLInputElement }) {
		const files = event.currentTarget.files;
		if (files?.length) {
			removedLine = null;
			uploads.add([...files]);
		}
		event.currentTarget.value = '';
	}

	function hasFilesDrag(event: DragEvent): boolean {
		return Boolean(event.dataTransfer?.types && Array.from(event.dataTransfer.types).includes('Files'));
	}

	function onStageDragEnter(event: DragEvent) {
		if (!hasFilesDrag(event)) return;
		event.preventDefault();
		dragDepth += 1;
	}

	function onStageDragOver(event: DragEvent) {
		if (!hasFilesDrag(event)) return;
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = 'copy';
	}

	function onStageDragLeave(event: DragEvent) {
		if (!hasFilesDrag(event)) return;
		event.preventDefault();
		dragDepth = Math.max(0, dragDepth - 1);
	}

	function onStageDrop(event: DragEvent) {
		dragDepth = 0;
		const files = event.dataTransfer?.files;
		if (!files?.length) return;
		event.preventDefault();
		removedLine = null;
		uploads.add([...files]);
	}

	/**
	 * Takes a file out; focus goes to the next chip, or the field (the contract's rule). When that
	 * clears the way for the fix line (a picture the model can't see, behind a failed upload), focus
	 * goes to Switch model instead, as when the warning first appears (gate 3, answer 2).
	 */
	async function removeChip(chip: Chip) {
		const at = chips.findIndex((one) => one.key === chip.key);
		const warnedBefore = warning;
		const unfinished = chip.status === 'failed' || chip.status === 'rejected';
		uploads.remove(chip.key);
		if (unfinished) {
			const ready = readyCount(uploads.chips);
			removedLine = ready === 0 ? m.files_removed_none({ name: chip.name }) : ready === 1 ? m.files_removed_one({ name: chip.name }) : m.files_removed_many({ name: chip.name, count: String(ready) });
			liveText = removedLine;
		}
		await tick();
		if (warning && !warnedBefore) return void switchButton?.focus();
		const next = document.querySelectorAll<HTMLElement>('[data-file-chip]')[at];
		(next ?? field)?.focus();
	}

	/** The message as it goes: the text (after any quoted lines), then each ready file's tag. */
	function submit(text: string, note?: string, when?: SendWhen) {
		const quoted = quote;
		const lead = [...(quoted ? [quoted.text] : []), ...about.map((part) => part.text)].join('\n');
		if (quoted) onunquote?.();
		if (about.length > 0) onaboutsent?.();
		const body = composeMessage(lead ? `${lead}\n\n${text}` : text, uploads.uploaded.map((file) => file.reference));
		if (!body) return;
		uploads.clear();
		removedLine = null;
		clearDraft(chatId);
		void send(body, { note, when });
	}

	async function takeBack(message: RenderedMessage) {
		if (!(await build?.takeBack(message.id))) return;
		messages = messages.filter((one) => one.id !== message.id);
		if (draft.trim() || uploads.uploaded.length > 0) return;
		restoreMessage(message.content);
	}

	function onlyAsks(entry: Extract<ThreadEntry, { type: 'reply' }>): boolean {
		return [entry.message, ...entry.cards].some((message) => message.id === questions?.from.id) && (entry.quiet || !entry.message.content.trim());
	}

	const answerHint = $derived(answering ? (answering.current.options.length > 0 ? m.clarify_instead() : m.clarify_your_answer_hint()) : undefined);

	$effect(() => {
		if (draft.trim() && asking) untrack(() => (asking.parked = true));
	});

	function writeBox(text: string) {
		if (answering) answering.typed = text;
		else draft = text;
	}

	function pickAnswer(title: string) {
		if (!answering) return;
		if (answering.pick(title)) submit(answersSoFar);
		else if (!phone && answering.current.options.length === 0) field?.focus();
	}

	function answer(text: string) {
		if (!answering) return;
		const called = mentionedAgents(text, data.crew.rows.map((row) => ({ agent: lookForName(row.name).agent, name: row.name })));
		if (called.length > 0) submit(text);
		else if (answering.next()) submit(answersSoFar);
	}

	function setQuestionsAside() {
		if (asking) asking.parked = true;
		if (!phone) field?.focus();
	}

	/** Sends without the pictures the model can't see; they're deleted, never sent. */
	function sendTextOnly() {
		visionOpen = false;
		track('chat.attachment_issue', { diagnostic: 'vision_blocked', resolution: 'text_only' }, { sessionId: chatId });
		const left = chips.filter((chip) => chip.status === 'warning');
		for (const chip of left) uploads.remove(chip.key);
		const text = draft;
		draft = '';
		submit(text, m.files_sent_without({ name: left.map((chip) => chip.name).join(', '), model: modelLabel ?? '' }));
	}

	const vision = $derived.by(() => {
		const split = visionSplit(data.models.groups, modelKey);
		const groups: VisionGroup[] = [];
		for (const source of ['connection', 'nomi'] as const) {
			const models = split.groups
				.filter((group) => group.source === source)
				.flatMap((group) => group.models.map((model) => ({ key: model.key, label: model.label, meta: m.files_reads_images({ source: source === 'nomi' ? m.models_nomi_credits() : group.label }) })));
			if (models.length) groups.push({ group: source === 'nomi' ? m.models_nomi_credits() : m.models_your_keys(), models });
		}
		const line = split.hidden.length ? hiddenLine(split.hidden, modelLabel ?? '') : null;
		return { groups, hidden: line ? (line.others ? m.files_hidden_many({ model: line.name, count: String(line.others) }) : m.files_hidden_one({ model: line.name })) : undefined };
	});

	async function pickVisionModel(key: string) {
		visionOpen = false;
		if (await useModel(key)) field?.focus();
	}

	function closeVision() {
		visionOpen = false;
		switchButton?.focus();
	}

	function restoreDraft(id: string) {
		const kept = loadDraft(id);
		if (!kept) return;
		if (!draft.trim()) draft = kept.text;
		uploads.restore(kept.files);
	}

	// What's in the composer is kept as it changes (an empty one keeps nothing).
	$effect(() => saveDraft(chatId, { text: draft, files: uploads.uploaded }));

	let lastAttachmentBatchId: string | null = null;
	$effect(() => {
		const batch = pendingAttachments;
		if (!batch || batch.id === lastAttachmentBatchId) return;
		lastAttachmentBatchId = batch.id;
		untrack(() => {
			if (batch.files.length > 0) {
				removedLine = null;
				uploads.add(batch.files);
			}
			if (batch.text) {
				draft = draft.trim() ? `${batch.text}\n\n${draft}` : batch.text;
			}
			onAttachmentsHandled?.();
			void tick().then(() => field?.focus());
		});
	});

	// The viewer (G12): a sent file opened beside the chat (a PDF at page 1, the browser's own
	// reader drawing it), a photo in the lightbox; anything else downloads.
	type Viewer = { file: SentFile; trigger: HTMLElement | null; status: 'loading' | 'ready' | 'error'; pages: number | null; page: number; started: number; code: string | null; attempt: number };
	let viewer = $state<Viewer | null>(null);
	let photo = $state<{ file: SentFile; src?: string; trigger: HTMLElement | null; index: number; count: number; at: string } | null>(null);
	let viewerNow = $state(Date.now());
	const PREVIEW_TIMEOUT_MS = 30_000;

	function canPreviewChip(chip: Chip): boolean {
		return Boolean(chip.thumb) || Boolean(chip.uploaded && (chip.uploaded.kind === 'image' || chip.uploaded.kind === 'pdf'));
	}

	function previewChip(chip: Chip) {
		const trigger = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		if (chip.thumb || chip.uploaded?.kind === 'image') {
			const imageChips = chips.filter((one) => Boolean(one.thumb) || one.uploaded?.kind === 'image');
			const file: SentFile = chip.uploaded
				? { id: chip.uploaded.id, name: chip.uploaded.name, kind: 'image', size: chip.uploaded.size }
				: { id: '', name: chip.name, kind: 'image', size: chip.size };
			const src = chip.thumb ?? `/attachments/${file.id}/content`;
			photo = { file, src, trigger, index: imageChips.indexOf(chip) + 1, count: imageChips.length, at: '' };
		} else if (chip.uploaded?.kind === 'pdf') {
			const file: SentFile = { id: chip.uploaded.id, name: chip.uploaded.name, kind: 'pdf', size: chip.uploaded.size };
			viewer = { file, trigger, status: 'loading', pages: null, page: 1, started: Date.now(), code: null, attempt: 0 };
			void loadViewer();
		}
	}

	function openFile(file: SentFile, all: SentFile[], at: string, initialPage = 1) {
		const trigger = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		if (file.kind === 'image') {
			const photos = all.filter((one) => one.kind === 'image');
			photo = { file, trigger, index: photos.indexOf(file) + 1, count: photos.length, at };
		} else if (file.kind === 'pdf') {
			viewer = { file, trigger, status: 'loading', pages: null, page: Math.max(1, initialPage), started: Date.now(), code: null, attempt: 0 };
			void loadViewer();
		} else window.location.assign(`/attachments/${file.id}/content?download`);
	}

	function openSourceFile(source: MediaSource) {
		if (!source.fileId) return;
		const file: SentFile = { id: source.fileId, name: source.title, kind: 'pdf' };
		openFile(file, [file], '', source.pages?.[0] ?? 1);
	}

	async function loadViewer() {
		const opened = viewer;
		if (!opened) return;
		const attempt = opened.attempt + 1;
		viewer = { ...opened, status: 'loading', code: null, started: Date.now(), attempt };
		const response = await fetch(`/attachments/${opened.file.id}`).catch(() => null);
		if (viewer?.attempt !== attempt) return;
		if (!response?.ok) {
			viewer = { ...viewer, status: 'error', code: null };
			liveText = m.files_viewer_error_title();
			return;
		}
		const details = ((await response.json().catch(() => null)) as { details?: { pages?: number } } | null)?.details;
		viewer = { ...viewer, pages: details?.pages || null };
		setTimeout(() => {
			if (viewer?.attempt === attempt && viewer.status === 'loading') {
				viewer = { ...viewer, status: 'error', code: null };
				liveText = m.files_viewer_error_title();
			}
		}, PREVIEW_TIMEOUT_MS);
	}

	function viewerLoaded() {
		if (!viewer || viewer.status !== 'loading') return;
		viewer = { ...viewer, status: 'ready' };
		liveText = viewer.pages ? m.files_live_page({ page: '1', pages: String(viewer.pages) }) : '';
	}

	// While Sora is making an image (her phase is generate_image), the latest set shows it coming.
	let imageSince = $state<number | null>(null);
	const makingImage = (count: number) => (imageSince === null ? undefined : { label: m.chat_image_making({ index: String(count + 1) }), elapsed: elapsedLabel(tickNow - imageSince) });

	// Images Sora made, open large: which reply's, which one, and what opened it.
	let made = $state<{ images: MadeImage[]; index: number; trigger: HTMLElement | null; by: string } | null>(null);
	const madeTiles = (images: MadeImage[]) =>
		images.map((image, index) => ({ src: image.url, alt: m.chat_image_alt({ index: String(index + 1), count: String(images.length) }), downloadHref: `${image.url}?download` }));

	async function closeViewer() {
		const trigger = viewer?.trigger ?? photo?.trigger ?? made?.trigger;
		viewer = null;
		photo = null;
		made = null;
		await tick();
		trigger?.focus();
	}

	$effect(() => {
		if (viewer?.status !== 'loading') return;
		viewerNow = Date.now();
		const timer = setInterval(() => (viewerNow = Date.now()), 1000);
		return () => clearInterval(timer);
	});

	/** "0:02", as the viewer's step says it. */
	const shortElapsed = (ms: number) => {
		const seconds = Math.max(0, Math.floor(ms / 1000));
		return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
	};
	const pagesText = (pages: number | null) => (pages === null ? null : pages === 1 ? m.files_pages_one() : m.files_pages_many({ count: String(pages) }));
	const fileMeta = (file: SentFile) => [kindLabel(file), file.size !== undefined ? formatBytes(file.size) : null].filter(Boolean).join(' · ');

	/** A sent message's files, as the chips over its bubble. */
	function sentItems(files: SentFile[], at: string): SentFileItem[] {
		return files.map((file) => ({
			name: file.name,
			meta: fileMeta(file),
			image: file.kind === 'image' ? `/attachments/${file.id}/content` : undefined,
			onopen: () => openFile(file, files, at),
		}));
	}
</script>

{#snippet cardBlocks(card: RenderedMessage, latest: boolean)}
	<ReplyBlocks
		blocks={replyBlocks(card, { language })}
		{api}
		messageId={card.id}
		agentName={nameOf(card)}
		{language}
		timeZone={time.timeZone}
		now={time.now}
		{working}
		{latest}
		onsend={(text) => send(text)}
		{phone}
		{flows}
		onreload={() => fetchMessage(card.id)}
		{chatId}
		onanswer={() => field?.focus()}
		{build}
		newestPlan={card.id === newestPlanId}
		newestReady={card.id === newestReadyId}
		looks={canShowLooks}
		onOpenSourceFile={openSourceFile}
	/>
{/snippet}

{#snippet liveInner()}
	{@const liveActivities = stepsOf(mainStream)}
	{@const thoughts = mainThinking ? [mainThinking] : (thread.saved[liveName]?.reasoning ?? [])}
	{#if thoughts.length > 0 || liveActivities.length > 0}
		<div class={!writtenText && working ? 'cv-v4-live-step' : undefined}>
			<ThinkingTimeline
				working={!writtenText && working}
				labels={thinkingLabels(mainStream)}
				meta={linesOf(mainStream)}
				elapsed={v4ThinkingElapsed(undefined, mainStream?.thoughtFor)}
				steps={[
					...liveActivities,
					...v4ThinkingSteps(thoughts),
				]}
			/>
		</div>
	{:else if !writtenText && working}
		<div class="cv-v4-live-step">
			<ThinkingTimeline
				working
				labels={thinkingLabels(mainStream)}
				meta={linesOf(mainStream)}
				elapsed={elapsed || '1s'}
				steps={[]}
			/>
		</div>
	{/if}
	{#each turn.settling as item (item.key)}
		<p class="cv-v4-stream-text" data-phone={phone ? 'true' : undefined}>{item.text}</p>
	{/each}
	{#if writtenText}
		{#if !turn.end && data.genUiEnabled && isSupportReply({ agent_display_name: liveAgent }, { fromSupport: data.fromSupport })}
			<HighlightedReply text={steady.shown} {phone} fallbackAsCode={!hasCodeBlocks(steady.shown)} />
		{:else}
			<p class="cv-v4-stream-text" data-phone={phone ? 'true' : undefined}>{steady.shown}</p>
			{#if turn.end && turn.end.status === 'interrupted'}
				<RunStateCard
					kind="pending"
					title={turn.end.reason || m.meta_stopped()}
					primaryLabel={m.reply_continue()}
					onPrimary={continueReply}
				/>
			{/if}
		{/if}
	{/if}
{/snippet}

<svelte:window {onkeydown} />


{#snippet v4SentFiles(items: SentFileItem[], align: 'start' | 'end' = 'end')}
	<ul class="cv-v4-sent" aria-label={m.files_sent_files()} data-align={align}>
		{#each items as item, idx (`${item.name}-${idx}`)}
			<li>
				{#if item.onopen}
					<button type="button" class="cv-v4-sent-chip" aria-label={m.files_open_name({ name: item.name })} onclick={item.onopen}>
						{#if item.image}
							<img src={item.image} alt={item.name} class="cv-v4-sent-thumb" />
						{:else}
							<span class="cv-v4-sent-ic" aria-hidden="true"><Icon icon={Paperclip} size={14} /></span>
						{/if}
						<span class="cv-v4-sent-copy">
							<span class="cv-v4-sent-name">{item.name}</span>
							{#if item.meta}<span class="cv-v4-sent-meta">{item.meta}</span>{/if}
						</span>
					</button>
				{:else}
					<span class="cv-v4-sent-chip">
						{#if item.image}
							<img src={item.image} alt={item.name} class="cv-v4-sent-thumb" />
						{:else}
							<span class="cv-v4-sent-ic" aria-hidden="true"><Icon icon={Paperclip} size={14} /></span>
						{/if}
						<span class="cv-v4-sent-copy">
							<span class="cv-v4-sent-name">{item.name}</span>
							{#if item.meta}<span class="cv-v4-sent-meta">{item.meta}</span>{/if}
						</span>
					</span>
				{/if}
			</li>
		{/each}
	</ul>
{/snippet}

{#snippet v4Note(text: string, glyph: typeof Info | undefined, align: 'start' | 'end' = 'start', boxed = false, tone: 'neutral' | 'danger' = 'neutral')}
	<p class="cv-v4-note" data-align={align} data-boxed={boxed ? 'true' : undefined} data-tone={tone}>
		{#if glyph}<span class="cv-v4-note-ic" aria-hidden="true"><Icon icon={glyph} size={13} /></span>{/if}
		<span>{text}</span>
	</p>
{/snippet}

{#snippet askPanel()}
	{#if asking && questions}
		{@const by = lookForName(questions.from.name)}
		{#if answering}
			<QuestionPanel
				question={answering.current}
				step={answering.step}
				total={answering.questions.length}
				picked={answering.picked}
				who={by}
				onpick={pickAnswer}
				onback={() => asking.back()}
				onclose={setQuestionsAside}
			/>
		{:else}
			{@const left = asking.questions.length - asking.step}
			<div class="cv-parked">
				<Mascot agent={by.agent} shape={by.shape} tone={by.tone} size={20} live />
				<span>{left === 1 ? m.phone_clarify_waiting_one() : m.phone_clarify_waiting({ count: String(left) })}</span>
				<V4Button size="sm" onclick={() => (asking.parked = false)}>{m.phone_clarify_answer()}</V4Button>
			</div>
		{/if}
	{/if}
{/snippet}

{#snippet boxAction()}
	{#if canBuildNow}
		<V4Button size="sm" variant={asking ? 'ghost' : 'primary'} onclick={() => submit(buildNowText(answersSoFar))}>{m.chat_build_now()}</V4Button>
	{:else}
		<V4Button size="sm" variant="ghost" onclick={() => submit(m.clarify_skip_message())}>{m.clarify_skip_all()}</V4Button>
	{/if}
{/snippet}

{#snippet aboutParts()}
	{#if about.length > 0}
		<ul class="cv-about">
			{#each about as part (part.id)}
				<li>
					<span>{part.label}</span>
					<button type="button" aria-label={m.canvas_unpick({ name: part.label })} onclick={() => onaboutremove?.(part.id)}><Icon icon={X} size={13} /></button>
				</li>
			{/each}
		</ul>
	{/if}
{/snippet}

{#snippet v4CodeQuote()}
	{@const quoteRef = quote && (quote.range ? m.code_quote_ref({ file: quote.file, range: quote.range }) : quote.file)}
	{#if quote}
		<div class="cv-v4-quote" role="region" aria-label={quoteRef}>
			<span class="cv-v4-quote-ic" aria-hidden="true"><Icon icon={FileCode} size={14} /></span>
			<span class="cv-v4-quote-ref">{quoteRef}</span>
			{#if quote.snippet}
				<span class="cv-v4-quote-snip">{quote.snippet}</span>
			{/if}
			<button
				type="button"
				class="cv-v4-quote-close"
				aria-label={m.code_quote_remove()}
				onclick={() => onunquote?.()}
			>
				<Icon icon={X} size={13} />
			</button>
		</div>
	{/if}
{/snippet}

{#snippet waitingNote(message: RenderedMessage, build: BuildContext)}
	{@const state = build.waiting[message.id]}
	<WaitingNote {state} name="Koda" onback={state === 'next' && build.mine(message.id) ? () => void takeBack(message) : undefined} />
{/snippet}

{#snippet userMessage(message: RenderedMessage, latest: boolean)}
	{@const total = (message.versions ?? 0) + 1}
	{@const shown = viewing[message.id] ? versions[message.id]?.[viewing[message.id] - 1] : undefined}
	{@const parts = splitAttachments(shown?.text ?? message.content)}
	{#if editing === message.id && phone}
		<MobileMessageEditor value={message.content} version={m.edit_saves_as({ version: total + 1 })} onsave={(text) => saveEdit(message, text)} oncancel={() => (editing = null)} />
	{:else if editing === message.id}
		<ChatMessageEditor value={message.content} version="{total} / {total + 1}" onsave={(text) => saveEdit(message, text)} oncancel={() => (editing = null)} />
	{:else if phone}
		{#if parts.files.length}{@render v4SentFiles(sentItems(parts.files, clock(message.created_at, time.timeZone)), 'end')}{/if}
		{#if parts.text}
			<div class={['cv-v4-user', sheet?.kind === 'mine' && sheet.message.id === message.id && 'invisible']} use:longPress={() => (sheet = { kind: 'mine', message, latest: latest && !working && !shown && !parts.files.length })}>
				<div class="cv-v4-bubble cv-v4-bubble-phone">
					<p class="cv-v4-text">{parts.text}</p>
				</div>
			</div>
		{/if}
		{#if sentNotes[message.id]}{@render v4Note(sentNotes[message.id], ImageOff, 'end')}{/if}
		{#if lateNotes[message.id]}{@render v4Note(lateNotes[message.id], LogIn, 'end')}{/if}
		{#if build?.waiting[message.id]}{@render waitingNote(message, build)}{/if}
	{:else}
		{#if parts.files.length}{@render v4SentFiles(sentItems(parts.files, clock(message.created_at, time.timeZone)), 'end')}{/if}
		{#if parts.text}
			{@const timeText = sentNotes[message.id] ? undefined : clock(message.edited_at ?? message.created_at, time.timeZone)}
			{@const canEdit = latest && !working && !shown && !parts.files.length && !sentNotes[message.id]}
			{@const curVer = viewing[message.id] || total}
			<div class="cv-v4-user">
				<div class="cv-v4-bubble">
					<p class="cv-v4-text">{parts.text}</p>
				</div>
				<div class="cv-v4-user-meta">
					{#if total > 1 && message.edited_at}
						<span class="cv-v4-ver">
							<button type="button" class="cv-v4-mini" aria-label="Previous version" disabled={curVer <= 1} onclick={() => step(message, curVer - 1)}>‹</button>
							<span>{curVer} / {total}</span>
							<button type="button" class="cv-v4-mini" aria-label="Next version" disabled={curVer >= total} onclick={() => step(message, curVer + 1)}>›</button>
						</span>
					{/if}
					{#if canEdit}
						<button type="button" class="cv-v4-edit" aria-label={m.action_edit()} onclick={() => (editing = message.id)}>
							<Pencil size={12} />
							<span>{m.action_edit()}</span>
						</button>
					{/if}
					{#if message.edited_at && !shown}
						<span class="cv-v4-time">Edited</span>
					{/if}
					{#if timeText}
						<span class="cv-v4-time">{timeText}</span>
					{/if}
				</div>
			</div>
		{/if}
		{#if sentNotes[message.id]}{@render v4Note(sentNotes[message.id], ImageOff, 'end')}{/if}
		{#if lateNotes[message.id]}{@render v4Note(lateNotes[message.id], LogIn, 'end')}{/if}
		{#if build?.waiting[message.id]}{@render waitingNote(message, build)}{/if}
	{/if}
{/snippet}

{#snippet composerFiles()}
	<div class="cv-v4-files-col">
		{#if chips.length}
			<div class="cv-v4-files-row">
				{#each chips as chip (chip.key)}
					<FileChip
						name={chip.name}
						status={chip.status}
						detail={chipDetail(chip)}
						progress={chip.progress}
						thumb={chip.thumb}
						removeLabel={m.files_remove()}
						retryLabel={m.files_retry()}
						moreLabel={m.files_more({ name: chip.name })}
						onretry={() => uploads.retry(chip.key)}
						onremove={() => void removeChip(chip)}
						onmore={phone ? () => (fileSheet = chip) : undefined}
						onpreview={canPreviewChip(chip) ? () => previewChip(chip) : undefined}
					/>
				{/each}
			</div>
		{/if}
		{#if fileEstimate && fileEstimate.tokens > 0}
			<p class="cv-v4-estimate" data-high={fileEstimate.tokens >= fileEstimate.threshold_tokens ? 'true' : undefined}>
				<span>{formatEstimateLine(fileEstimate)}</span>
				{#if fileEstimate.tokens >= fileEstimate.threshold_tokens}
					<span class="cv-v4-estimate-warn">Large file context</span>
				{/if}
			</p>
		{/if}
		{#if removedLine}{@render v4Note(removedLine, phone ? Check : undefined, 'start')}{/if}
	</div>
{/snippet}

{#snippet modelFix()}
	<div class="cv-v4-fix-wrap">
		<div class="cv-v4-fix" role="alert">
			<span id="{fixId}-fix" class="cv-v4-fix-text">
				<Icon icon={ImageOff} size={14} />
				<span>{phone ? m.files_fix_phone() : m.files_fix()}</span>
			</span>
			<div class="cv-v4-fix-acts">
				<button
					bind:this={switchButton}
					type="button"
					class="cv-v4-fix-primary"
					onclick={() => (visionOpen = !visionOpen)}
				>
					{m.files_switch_model()}
				</button>
				<button type="button" class="cv-v4-fix-ghost" onclick={sendTextOnly}>
					{m.files_send_text_only()}
				</button>
			</div>
		</div>
		{#if visionOpen && !phone}
			<div class="absolute right-0 bottom-full z-20 mb-2">
				<ChatVisionMenu groups={vision.groups} hidden={vision.hidden} settingsHref="/settings/models" onpick={(key) => void pickVisionModel(key)} ontextonly={sendTextOnly} onclose={closeVision} />
			</div>
		{/if}
	</div>
{/snippet}

{#snippet fileViewer(open: Viewer)}
	{@const pages = pagesText(open.pages)}
	<ChatFileViewer
		name={open.file.name}
		meta={[kindLabel(open.file), pages ?? (open.file.size !== undefined ? formatBytes(open.file.size) : null), phone ? m.files_yours_phone() : m.files_yours()].filter(Boolean).join(' · ')}
		status={open.status}
		step={open.pages ? m.files_opening({ page: String(open.page), pages: String(open.pages) }) : m.files_opening_page({ page: String(open.page) })}
		elapsed={shortElapsed(viewerNow - open.started)}
		note={phone ? m.files_viewer_note_phone() : m.files_viewer_note()}
		error={open.status === 'error' ? { body: m.files_viewer_error_body({ page: String(open.page) }) } : undefined}
		{phone}
		downloadHref="/attachments/{open.file.id}/content?download"
		onretry={() => void loadViewer()}
		onclose={() => void closeViewer()}
	>
		{#key open.attempt}
			<iframe title={open.file.name} src="/attachments/{open.file.id}/content#page={open.page}" class="cv-v4-pdf-frame" onload={viewerLoaded}></iframe>
		{/key}
	</ChatFileViewer>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	bind:this={paneRootEl}
	class="cv-root relative flex h-full w-full min-h-0 flex-1"
	data-nv-root={pane ? '' : undefined}
	data-theme={pane ? paneTheme : undefined}
	data-pane={pane ? 'true' : undefined}
	ondragenter={onStageDragEnter}
	ondragover={onStageDragOver}
	ondragleave={onStageDragLeave}
	ondrop={onStageDrop}
>
<FileDropOverlay active={draggingFiles} />
<div class="relative flex h-full min-h-0 min-w-0 flex-1 flex-col">
	{#if phone && !pane}
		<MobileChatHeader
			title={mobileHeaderTitle}
			subtitle={mobileHeaderSubtitle}
			who={mobileHeaderWho}
			{groupMembers}
			{working}
			onback={() => void goto('/chats')}
			onshare={() => void share()}
			onmenu={() => (sheet = { kind: 'chat' })}
			onGroupClick={groupMembers.length > 1 ? () => (sheet = { kind: 'group' }) : undefined}
			{onManageCrew}
		/>
	{/if}
	{#if phone && !pane && madeProject}
		<div class="cv-v4-m-proj-wrap">
			<a href={madeProject.href} class="cv-v4-m-proj-pill">
				<span>{madeProject.name}</span>
				<ArrowUpRight size={13} />
			</a>
		</div>
	{/if}
	{#if phone && (!online || backOnline || quota !== null || flows.working.length > 0)}
		<div data-phone-banners class="cv-v4-m-banners" data-below-proj={!pane && madeProject ? 'true' : undefined} data-pane={pane ? 'true' : undefined}>
			{#if !online}
				<div role="status" class="cv-v4-m-banner" data-tone="warn">
					<span class="cv-v4-m-banner-text">{m.phone_net_offline()}</span>
					<button type="button" class="cv-v4-m-banner-act" onclick={() => void flushOutbox()}>{m.banner_retry_now()}</button>
				</div>
			{:else if backOnline}
				<div role="status" class="cv-v4-m-banner" data-tone="accent">
					<span class="cv-v4-m-banner-text">{pending.length === 0 ? m.banner_online_sent() : m.banner_online()}</span>
				</div>
			{:else if quota !== null}
				<div role="status" class="cv-v4-m-banner" data-tone="warn">
					<span class="cv-v4-m-banner-text">{m.phone_credits_low({ percent: String(quota), date: resetsOn(time.now, language, time.timeZone) })}</span>
					<a href="/settings/plan" class="cv-v4-m-banner-act">{m.phone_credits_usage()}</a>
				</div>
			{/if}
			{#if flows.working.length > 0 && !build}
				<div role="status" class="cv-v4-m-working">
					<span class="cv-v4-m-work-stack" aria-hidden="true">
						{#each flows.working as name, index (`${name}-${index}`)}
							{@const look = lookForName(name)}
							<span class="cv-v4-m-work-item"><Mascot agent={look.agent} shape={look.shape} tone={look.tone} size={20} live mood="thinking" /></span>
						{/each}
					</span>
					<span class="cv-v4-m-work-label">{m.phone_crew_working({ count: String(flows.working.length) })}</span>
					<V4Button variant="ghost" size="sm" onclick={() => void stopAll()}>
						<Square size={12} fill="currentColor" strokeWidth={1.75} />
						<span>{m.crew_stop_all()}</span>
					</V4Button>
				</div>
			{/if}
		</div>
	{/if}
	<!-- The thread scrolls up and down only: nothing in it may slide it sideways on a phone. -->
	<div
		bind:this={scroller}
		{onscroll}
		class={[
			'min-h-0 flex-1 overflow-x-hidden overflow-y-auto overscroll-y-contain',
			phone && !pane ? 'cv-v4-m-scroller' : phone ? 'cv-v4-m-pane-scroller px-4 pt-4' : pane ? 'px-5 pt-5' : 'px-4 pt-6 lg:px-12 lg:pt-10',
		]}
		data-has-banners={hasMobileTopBanners ? 'true' : undefined}
	>
		<!-- On a phone a short thread sits at the bottom, over the composer, as the pen draws it. -->
		<div class={['mx-auto flex w-full max-w-180 flex-col wrap-anywhere', phone ? (pane ? 'min-h-full justify-end gap-6 pb-6' : 'min-h-full justify-end gap-6 pb-5') : 'gap-8 pb-8']}>
			{#if !phone}
				{#if !online}
					<div role="status" class="cv-v4-m-banner" data-tone="warn">
						<span class="cv-v4-m-banner-text">{m.banner_offline()}</span>
						<button type="button" class="cv-v4-m-banner-act" onclick={() => void flushOutbox()}>{m.banner_retry_now()}</button>
					</div>
				{:else if backOnline}
					<div role="status" class="cv-v4-m-banner" data-tone="accent">
						<span class="cv-v4-m-banner-text">{pending.length === 0 ? m.banner_online_sent() : m.banner_online()}</span>
					</div>
				{:else if quota !== null}
					<div role="status" class="cv-v4-m-banner" data-tone="warn">
						<span class="cv-v4-m-banner-text">{m.banner_quota({ percent: quota })}</span>
						<a href="/settings/plan" class="cv-v4-m-banner-act">{m.banner_see_usage()}</a>
					</div>
				{/if}
			{/if}

			{#if hasOlder}
				{#if loadingOlder}
					<div class="cv-v4-older-loading" role="status" aria-live="polite">
						<span class="cv-v4-pulse-dot" aria-hidden="true"></span>
						<span>Loading earlier messages…</span>
					</div>
				{:else}
					<button type="button" class="cv-v4-older-btn" onclick={loadOlder}>
						{olderFailed ? m.chat_older_failed() : m.chat_load_older()}
					</button>
				{/if}
			{/if}

			{#each entries as entry, index (entry.type === 'day' ? `day-${entry.key}` : entry.type === 'new' ? 'new' : entry.type === 'reply' ? entry.key : entry.type === 'moment' ? `moment-${entry.moment.id}` : entry.message.id)}
				{#if entry.type === 'day'}
					{#if !phone || entries.filter((one) => one.type === 'day').length > 1}
						<div class="cv-v4-divider" role="separator" aria-label={entry.label}>
							<span class="cv-v4-divider-line" aria-hidden="true"></span>
							<span class="cv-v4-divider-label">{entry.label}</span>
							<span class="cv-v4-divider-line" aria-hidden="true"></span>
						</div>
					{/if}
				{:else if entry.type === 'new'}
					{@const newLabel = entry.count === 1 ? m.new_divider_one() : m.new_divider({ count: String(entry.count) })}
					<div class="cv-v4-divider" data-tone="accent" role="separator" aria-label={newLabel}>
						<span class="cv-v4-divider-line" aria-hidden="true"></span>
						<span class="cv-v4-divider-label">{newLabel}</span>
						<span class="cv-v4-divider-line" aria-hidden="true"></span>
					</div>
				{:else if entry.type === 'edit'}
					<div class="cv-v4-by-hand">
						<Icon icon={PenLine} size={14} />
						<div>
							<p>{handEditLine(entry.edit, me)}</p>
							{#if onrestore && entry.edit.version === version}
								<V4Button size="sm" variant="ghost" onclick={() => onrestore(entry.edit.before)}>{m.canvas_restore()}</V4Button>
							{/if}
						</div>
					</div>
				{:else if entry.type === 'went_back'}
					<div class="cv-v4-by-hand">
						<Icon icon={Undo2} size={14} />
						<div>
							<p>{wentBackLine(entry.went, me)}</p>
							{#if onrestore && entry.went.version === version}
								<V4Button size="sm" variant="ghost" onclick={() => onrestore(entry.went.before)}>{m.undo_use_again({ version: String(entry.went.before) })}</V4Button>
							{/if}
						</div>
					</div>
				{:else if entry.type === 'moment'}
					<article class="cv-v4-reply" aria-label="Nomi" data-message-id={entry.message?.id}>
						<div class="cv-v4-rhead">
							<Mascot agent="nomi" size={20} live />
							<span class="cv-v4-speaker">Nomi</span>
							<span class="cv-v4-role">{v4RoleFor('nomi')}</span>
							<span class="cv-v4-rmeta">{clock(entry.moment.at, time.timeZone)}</span>
						</div>
						<div class="cv-v4-rbody">{@render moment?.(entry.moment)}</div>
					</article>
				{:else if entry.type === 'user' && entry.message.author_name}
					<!-- A teammate's message in a shared project chat (Invite & build together TnwQT, step 6): hers, in her colour, with whom she asked. -->
					{@const author = entry.message.author_name}
					{@const next = entries.slice(index + 1).find((one) => one.type !== 'day' && one.type !== 'new')}
					{@const parts = splitAttachments(entry.message.content)}
					{@const peerTone = peerFor(author) === 1 ? ('teal' as const) : ('orange' as const)}
					{@const timeStr = clock(entry.message.created_at, time.timeZone)}
					{@const to = next && next.type !== 'user' ? (next.message?.agent_display_name ?? undefined) : undefined}
					<div data-message-id={entry.message.id}>
						{#if parts.files.length}
							<ChatTurn
								sender="user"
								author={{ name: author, initials: initials(author), tone: peerTone }}
								time={timeStr}
								{to}
							>
								{#snippet body()}
									{@render v4SentFiles(sentItems(parts.files, timeStr), 'start')}
									{#if parts.text}
										<p class="cv-v4-text">{parts.text}</p>
									{/if}
								{/snippet}
							</ChatTurn>
						{:else}
							<ChatTurn
								sender="user"
								author={{ name: author, initials: initials(author), tone: peerTone }}
								time={timeStr}
								{to}
								text={parts.text || undefined}
							/>
						{/if}
					</div>
				{:else if entry.type === 'user'}
					<div class="cv-user-turn flex flex-col gap-1.5" data-fresh={!loadedAtStart.has(entry.message.id) ? 'true' : undefined} data-message-id={entry.message.id}>{@render userMessage(entry.message, entry.latest)}</div>
				{:else}
					{@const message = entry.message}
					{@const start = entries.slice(0, index).findLast((one) => one.type === 'user')}
					{@const asked = start?.type === 'user' ? start.message : undefined}
					{@const takes = asked ? (asked.versions ?? 0) + 1 : 1}
					{@const earlier = asked && viewing[asked.id] ? versions[asked.id]?.[viewing[asked.id] - 1] : undefined}
					{@const firstOfTurn = entries[index - 1]?.type !== 'reply'}
					{#if earlier}
						{#if firstOfTurn}
							{#each earlier.replies as reply, at (at)}
								{@const eLook = lookForName(reply.agent_display_name)}
								<article class="cv-v4-reply" aria-label={reply.agent_display_name ?? 'Nomi'}>
									<div class="cv-v4-rhead">
										<Mascot agent={eLook.agent} shape={eLook.shape} tone={eLook.tone} size={20} live />
										<span class="cv-v4-speaker">{reply.agent_display_name ?? 'Nomi'}</span>
										<span class="cv-v4-role">{v4RoleFor(eLook.agent)}</span>
										{#if !asked!.edited_at && at === 0}
											<span class="cv-v4-ver">
												<button type="button" class="cv-v4-mini" aria-label="Previous version" disabled={viewing[asked!.id] <= 1} onclick={() => step(asked!, viewing[asked!.id] - 1)}>‹</button>
												<span>{viewing[asked!.id]} / {takes}</span>
												<button type="button" class="cv-v4-mini" aria-label="Next version" disabled={viewing[asked!.id] >= takes} onclick={() => step(asked!, viewing[asked!.id] + 1)}>›</button>
											</span>
										{/if}
										<span class="cv-v4-rmeta">{m.version_earlier({ current: viewing[asked!.id], total: takes })}</span>
									</div>
									<div class="cv-v4-rbody">
										{#if pane}
											{#if reply.content_html?.trim()}
												<V4Prose html={reply.content_html} />
											{:else if (reply as { content?: string }).content?.trim()}
												<p class="cv-v4-stream-text">{(reply as { content?: string }).content}</p>
											{/if}
										{:else}
											<ChatProse {phone} html={reply.content_html} />
										{/if}
									</div>
								</article>
							{/each}
						{/if}
					{:else if message.id in deletedReplies}
					<div data-message-id={message.id} class="flex flex-col">
						<p class="cv-v4-deleted">
							<span class="cv-v4-deleted-ic" aria-hidden="true"><Trash2 size={14} /></span>
							<span class="cv-v4-deleted-text">{m.deleted_reply({ name: nameOf(message) })}</span>
							{#if deletedReplies[message.id] === 'waiting'}
								<button type="button" class="cv-v4-deleted-undo" onclick={() => undoDeleteReply(message.id)}>{m.action_undo()}</button>
							{/if}
						</p>
					</div>
					{:else}
					{@const speakerLook = lookForName(message.agent_display_name)}
					{@const agentId = speakerLook.agent}
					{@const speakerName = nameOf(message)}
					{@const prevEntry = entries[index - 1]}
					{@const prevSpeaker = prevEntry?.type === 'reply' ? nameOf(prevEntry.message) : null}
					{@const handoffFrom = !pane && prevSpeaker && prevSpeaker !== speakerName ? prevSpeaker : null}
					{@const v4TimeLabel = clock(message.created_at, time.timeZone)}
					{@const v4Version = asked && takes > 1 && !asked.edited_at && firstOfTurn ? { current: takes, total: takes, onprev: () => step(asked, takes - 1) } : undefined}
					{#snippet replyInner()}
						{#if recovered && firstOfTurn && message.created_at > recovered.after}
							{@render v4Note(phone && recovered.credits ? m.phone_recovered_credits({ reason: recovered.reason }) : m.recovered_note({ reason: recovered.reason }), RotateCcw, 'start', true)}
						{:else if phone && retried && firstOfTurn && message.created_at > retried.after}
							{@render v4Note(m.phone_retried_note({ seconds: String(retried.seconds) }), Hourglass, 'start', true)}
						{/if}
						{#snippet stepsTaken()}
							{#if entry.reasoning.length > 0 || entry.activities.length > 0}
								<ThinkingTimeline
									labels={thinkingLabels()}
									elapsed={v4ThinkingElapsed(message.id, entry.turnStart ? Date.parse(message.created_at) - Date.parse(entry.turnStart) : null)}
									steps={[...v4ThinkingSteps(entry.reasoning), ...entry.activities]}
								/>
							{/if}
						{/snippet}
						{#if !entry.lead.some(listsWork)}
							{@render stepsTaken()}
						{/if}
						{#each entry.lead as card (card.id)}
							{@const work = listsWork(card) ? replyBlocks(card, { language }).find((block) => block.kind === 'todo') : undefined}
							<div data-message-id={card.id} class="contents">
								{#if work}
									<WorkLine agent={work.agent} items={work.items} working={card.id === openListId} tookMs={buildTook(entries, index)} onopen={build?.openPage} steps={stepsTaken} />
								{:else}
									{@render cardBlocks(card, entry.latest)}
								{/if}
							</div>
						{/each}
						{#if entry === liveHost}
							{@render liveInner()}
						{/if}
						{#if !entry.thinkingOnly && !entry.bare}
						{#if cutOff === message.id && turn.end && phone}
							<p class="cv-v4-cut-text">{writtenText}</p>
							<RunStateCard
								kind="pending"
								title={m.phone_net_cut({ seconds: String(Math.round(turn.end.elapsedMs / 1000)) })}
								busy={continuing || retryingId === message.id}
								primaryLabel={m.reply_continue()}
								onPrimary={continueReply}
								secondaryLabel={entry.failure?.retry ? m.reply_start_over() : undefined}
								onSecondary={entry.failure?.retry ? () => entry.failure && retryRun(message, entry.failure.text) : undefined}
							/>
						{:else if cutOff === message.id && turn.end && pane}
							<p class="cv-v4-stream-text">{writtenText}</p>
							<RunStateCard
								kind="pending"
								title={turn.end.reason || m.meta_stopped()}
								busy={continuing || retryingId === message.id}
								primaryLabel={m.reply_continue()}
								onPrimary={continueReply}
								secondaryLabel={entry.failure?.retry ? m.reply_start_over() : undefined}
								onSecondary={entry.failure?.retry ? () => entry.failure && retryRun(message, entry.failure.text) : undefined}
							/>
						{:else if cutOff === message.id && turn.end}
							<ReplyText text={writtenText} status="interrupted" reason={turn.end.reason} oncontinue={continueReply} onrestart={() => entry.failure?.retry && retryRun(message, entry.failure.text)} />
						{:else if entry.failure && phone}
							{@const view = phoneFailure(message, entry.failure)}
							{@const switchModel = entry.latest && entry.failure.kind === 'other' && hasOtherModel ? { label: m.action_choose_model(), onclick: chooseModel } : null}
							{@const second = (entry.latest && peopleHelp) || view.secondary || switchModel}
							<RunStateCard
								kind={entry.failure.kind === 'quota' ? 'quota' : 'failed'}
								title={view.title}
								body={failureBody(entry.failure)}
								busy={retryingId === message.id}
								primaryLabel={entry.latest ? view.primary?.label : undefined}
								primaryHref={entry.latest ? view.primary?.href : undefined}
								secondaryLabel={entry.latest ? second?.label : undefined}
								secondaryHref={entry.latest ? second?.href : undefined}
								onPrimary={entry.latest ? view.primary?.onclick : undefined}
								onSecondary={entry.latest ? second?.onclick : undefined}
							/>
						{:else if entry.failure}
							{@const view = failureActions(message, entry.failure)}
							{@const switchModel = entry.latest && entry.failure.kind === 'other' && hasOtherModel ? { label: m.action_choose_model(), onclick: chooseModel } : null}
							{@const second = (entry.latest && peopleHelp) || view.actions[1] || switchModel}
							<RunStateCard
								kind={entry.failure.kind === 'quota' ? 'quota' : 'failed'}
								title={view.title}
								body={failureBody(entry.failure)}
								busy={retryingId === message.id}
								primaryLabel={entry.latest ? view.actions[0]?.label : undefined}
								primaryHref={entry.latest ? view.actions[0]?.href : undefined}
								secondaryLabel={entry.latest ? second?.label : undefined}
								secondaryHref={entry.latest ? second?.href : undefined}
								onPrimary={entry.latest ? view.actions[0]?.onclick : undefined}
								onSecondary={entry.latest ? second?.onclick : undefined}
							/>
						{:else}
							{@const images = imagesOf([...entry.cards, message])}
							{@const supportGenUi = isSupportReply(message, { fromSupport: data.fromSupport }) && (data.genUiEnabled || hasSupportGenUiMeta(message))}
							{#if !entry.quiet}
								{#if supportGenUi && (hasCodeBlocks(message.content) || !hasGenUiCodeView(message))}
									<HighlightedReply text={message.content} {phone} fallbackAsCode={!hasCodeBlocks(message.content)} />
								{:else if pane}
									{#if message.content_html?.trim()}
										<V4Prose html={message.content_html} />
									{:else if message.content?.trim()}
										<p class="cv-v4-stream-text" data-phone={phone ? 'true' : undefined}>{message.content}</p>
									{/if}
								{:else if message.content_html?.trim()}
									<ChatProse {phone} html={message.content_html} />
								{:else if message.content?.trim()}
									<p class="cv-v4-stream-text" data-phone={phone ? 'true' : undefined}>{message.content}</p>
								{/if}
							{/if}
							{#if images.length}
								{@const tiles = madeTiles(images)}
								{@const making = entry.latest && working ? makingImage(images.length) : undefined}
								<figure class="cv-v4-images">
									<div
										class="cv-v4-img-grid"
										data-phone={phone ? 'true' : undefined}
										data-single={!phone && tiles.length === 1 && !making ? 'true' : undefined}
									>
										{#each tiles as tile, idx (tile.src)}
											{#if phone}
												<button
													type="button"
													data-image-tile
													data-hero={idx === 0 ? 'true' : undefined}
													aria-label={m.chat_image_open({ index: String(idx + 1) })}
													class="cv-v4-img-tile cv-v4-img-btn"
													onclick={(event) => (made = { images, index: idx, trigger: event.currentTarget, by: speakerName })}
												>
													<img src={tile.src} alt={tile.alt} />
												</button>
											{:else}
												<div data-image-tile class="cv-v4-img-tile">
													<img src={tile.src} alt={tile.alt} />
													<div class="cv-v4-img-actions">
														<button
															type="button"
															class="cv-v4-img-act"
															aria-label={m.chat_image_open({ index: String(idx + 1) })}
															onclick={(event) => (made = { images, index: idx, trigger: event.currentTarget, by: speakerName })}
														>
															<Icon icon={Maximize2} size={14} />
														</button>
														<a
															href={tile.downloadHref}
															download
															class="cv-v4-img-act"
															aria-label={m.chat_image_download({ index: String(idx + 1) })}
														>
															<Icon icon={Download} size={14} />
														</a>
													</div>
												</div>
											{/if}
										{/each}
										{#if making}
											<div data-image-tile class="cv-v4-img-making" role="status">
												<span>{making.label}</span>
												<span class="cv-v4-step-time">{making.elapsed}</span>
											</div>
										{/if}
									</div>
									{#if imagesLine(images)}
										<figcaption class="cv-v4-img-meta">{imagesLine(images)}</figcaption>
									{/if}
								</figure>
							{/if}
							{#each entry.cards as card (card.id)}
								<div data-message-id={card.id} class="contents">
									{@render cardBlocks(card, entry.latest)}
								</div>
							{/each}
							<ReplyBlocks
								blocks={replyBlocks(message, { language })}
								{api}
								messageId={message.id}
								agentName={speakerName}
								{language}
								timeZone={time.timeZone}
								now={time.now}
								{working}
								latest={entry.latest}
								onsend={(text) => send(text)}
								{phone}
								{flows}
								onreload={() => fetchMessage(message.id)}
								chatId={chatId}
								onanswer={() => field?.focus()}
								sentAt={message.created_at}
								fresh={!loadedAtStart.has(message.id)}
								{build}
								newestPlan={message.id === newestPlanId}
								newestReady={message.id === newestReadyId}
								looks={canShowLooks}
								opening={opening?.messageId === message.id ? { seconds: opening.seconds, onstay: stayHere } : undefined}
								onOpenSourceFile={openSourceFile}
							/>
							{@const undoTo = build?.restore ? versionBefore(message.project_version, version, lastWentBack) : null}
							{#if build?.restore && undoTo !== null}
								{#key undoTo}
									<UndoLine to={undoTo} busy={working} onrestore={build.restore} onhistory={build.history} />
								{/key}
							{/if}
							{#if continued && message.created_at > continued.after}
								{@render v4Note(phone ? m.phone_net_continued() : m.continued_note({ elapsed: continued.elapsed }), Unplug, 'start')}
							{/if}
							{#if !onlyAsks(entry)}
							{#if phone}
								{@const feedback = message.id in feedbackShown ? feedbackShown[message.id] : message.my_feedback === 'up' ? 'liked' : message.my_feedback === 'down' ? 'disliked' : null}
								<MobileChatActionBar
									text={message.content}
									{feedback}
									onlike={() => void ratePhone(message, feedback === 'liked' ? null : 'liked')}
									ondislike={() => (feedback === 'disliked' ? void ratePhone(message, null) : (sheet = { kind: 'dislike', message }))}
									onshare={() => void share(message.id)}
									onmore={() => (sheet = { kind: 'reply', message, latest: entry.latest, asked })}
								/>
							{:else}
								<ChatReplyBar
									text={message.content}
									feedback={message.my_feedback === 'up' ? 'liked' : message.my_feedback === 'down' ? 'disliked' : null}
									{otherModels}
									onfeedback={(rating) => rate(message, rating)}
									ondislike={(feedback) => dislike(message, feedback)}
									onregenerate={entry.latest && !working ? (style) => regenerate(message.id, style) : undefined}
									onregenerateWith={entry.latest && !working ? (key) => void regenerateWith(message.id, key) : undefined}
									onshare={() => share(message.id)}
								/>
							{/if}
							{/if}
							{#if entry.followUps.length > 0 && !working}
								<div class="cv-v4-followups">
									{#each entry.followUps as item (item)}
										<button type="button" class="cv-v4-followup-btn" onclick={() => send(item)}>
											<CornerDownRight size={13} />
											<span>{item}</span>
										</button>
									{/each}
								</div>
							{/if}
						{/if}
						{/if}
					{/snippet}
					<div data-message-id={message.id} class="flex flex-col" use:longPress={() => phone && (sheet = { kind: 'reply', message, latest: entry.latest, asked })}>
						{#if handoffFrom}
							<div class="cv-v4-handoff">
								<span>{handoffFrom} brought in {speakerName}</span>
							</div>
						{/if}
						<article class="cv-v4-reply" data-dimmed={editing !== null && asked?.id === editing ? 'true' : undefined} aria-label={speakerName}>
							<div class="cv-v4-rhead">
								<Mascot agent={agentId} shape={speakerLook.shape} tone={speakerLook.tone} size={20} live mood={entry === liveHost && working && !turn.end ? 'thinking' : 'idle'} />
								<span class="cv-v4-speaker">{speakerName}</span>
								<span class="cv-v4-role">{v4RoleFor(agentId)}</span>
								{#if v4Version}
									<span class="cv-v4-ver">
										<button type="button" class="cv-v4-mini" aria-label="Previous version" onclick={v4Version.onprev}>‹</button>
										<span>{v4Version.current} / {v4Version.total}</span>
										<button type="button" class="cv-v4-mini" aria-label="Next version" disabled>›</button>
									</span>
								{/if}
								<span class="cv-v4-rmeta">
									{entry === liveHost
										? liveMeta
										: showReplyTokens && replyTokens[message.id]
										? `${v4TimeLabel} · ${formatTokens(replyTokens[message.id].input + replyTokens[message.id].output)} tok`
										: v4TimeLabel}
								</span>
							</div>
							<div class="cv-v4-rbody">
								{@render replyInner()}
							</div>
						</article>
					</div>
					{/if}
				{/if}
			{/each}

			{#each pending as item (item.key)}
				{@const parts = splitAttachments(item.text)}
				{#if parts.files.length}
					{@render v4SentFiles(parts.files.map((file) => ({ name: file.name, meta: fileMeta(file) })), 'end')}
				{/if}
				{#if phone && item.status === 'queued'}
					<div class="cv-v4-user">
						<div class="cv-v4-bubble cv-v4-bubble-phone">
							<p class="cv-v4-text">{parts.text}</p>
						</div>
						<p class="cv-v4-pending-meta">
							<span class="cv-v4-pending-note"><Hourglass size={12} /><span>{m.phone_net_queued()}</span></span>
							<button type="button" class="cv-v4-pending-act" onclick={() => cancelQueued(item)}>{m.action_cancel()}</button>
						</p>
					</div>
				{:else if phone && item.status === 'failed'}
					<div class="cv-v4-user" use:longPress={() => editPending(item)}>
						<div class="cv-v4-bubble cv-v4-bubble-phone" data-failed="true">
							<p class="cv-v4-text">{parts.text}</p>
						</div>
						<p class="cv-v4-pending-meta">
							<span class="cv-v4-pending-note" data-tone="danger"><CircleAlert size={12} /><span>{m.phone_send_failed({ reason: item.reason ?? '' })}</span></span>
							<button type="button" class="cv-v4-pending-act" onclick={() => retryPending(item)}>{m.action_retry()}</button>
						</p>
					</div>
				{:else if phone}
					<div class="cv-v4-user">
						<div class="cv-v4-bubble cv-v4-bubble-phone">
							<p class="cv-v4-text">{parts.text}</p>
						</div>
					</div>
				{:else}
					<div class="cv-v4-user">
						<div class="cv-v4-bubble" data-failed={item.status === 'failed' ? 'true' : undefined}>
							<p class="cv-v4-text">{parts.text}</p>
						</div>
						{#if item.status === 'queued'}
							<p class="cv-v4-pending-meta">
								<span class="cv-v4-pending-note"><Hourglass size={12} /><span>{m.phone_net_queued()}</span></span>
								<button type="button" class="cv-v4-pending-act" onclick={() => cancelQueued(item)}>{m.action_cancel()}</button>
							</p>
						{:else if item.status === 'failed'}
							<p class="cv-v4-pending-meta">
								<span class="cv-v4-pending-note" data-tone="danger"><CircleAlert size={12} /><span>{item.reason ?? m.phone_send_failed({ reason: '' })}</span></span>
								<button type="button" class="cv-v4-pending-act" onclick={() => retryPending(item)}>{m.action_retry()}</button>
								<button type="button" class="cv-v4-pending-act" onclick={() => editPending(item)}>{m.action_edit()}</button>
							</p>
						{/if}
					</div>
				{/if}
			{/each}

			{#if connectedNote}
				{@render v4Note(connectedNote, Check, 'start', true)}
			{/if}
			{#if phone && flows.working.length > 0 && !working}
				{@render v4Note(m.phone_crew_leave({ agent: flows.working.at(-1) ?? 'Nomi' }), Info, 'start', true)}
			{/if}

			{#each sideStreams as stream (stream.key)}
				{@const sideId = mascotForName(stream.agent)}
				<article class="cv-v4-reply" aria-label={stream.agent ?? 'Nomi'}>
					<div class="cv-v4-rhead">
						<Mascot agent={sideId} size={20} live mood="thinking" />
						<span class="cv-v4-speaker">{stream.agent ?? 'Nomi'}</span>
						<span class="cv-v4-role">{v4RoleFor(sideId)}</span>
						{#if stream.model}
							<span class="cv-v4-rmeta">{stream.model}</span>
						{/if}
					</div>
					<div class="cv-v4-rbody">
						{#if stream.thinking}
							<ThinkingTimeline working={!stream.reply.text} labels={thinkingLabels(stream)} meta={linesOf(stream)} elapsed={v4ThinkingElapsed(undefined, stream.thoughtFor)} steps={[...stepsOf(stream), ...v4ThinkingSteps([stream.thinking])]} />
						{/if}
						{#if stream.reply.text}
							<p class="cv-v4-stream-text" data-phone={phone ? 'true' : undefined}>{stream.reply.text}</p>
						{/if}
					</div>
				</article>
			{/each}
			{#if showsLive && !cutOff && !liveHost}
				{@const liveId = mascotForName(liveAgent)}
				<article class="cv-v4-reply" aria-label={liveName}>
					<div class="cv-v4-rhead">
						<Mascot agent={liveId} size={20} live mood={working && !turn.end ? 'thinking' : 'idle'} />
						<span class="cv-v4-speaker">{liveName}</span>
						<span class="cv-v4-role">{v4RoleFor(liveId)}</span>
						{#if liveMeta}
							<span class="cv-v4-rmeta">{liveMeta}</span>
						{/if}
					</div>
					<div class="cv-v4-rbody">
						{@render liveInner()}
					</div>
				</article>
			{/if}

			{#if unloaded.length > 0}
				<StateBanner kind="offline" title={m.chat_reply_not_loaded()} detail={m.chat_reply_not_loaded_detail()} actionLabel={m.workspace_reload()} onAction={loadAgain} />
			{/if}

			{#if !pane && madeFiles.length > 0}
				<ChatMadeFiles
					files={madeFiles}
					{api}
					onRemoved={(fileId, canRemake) => {
						madeFiles = madeFiles.map((f) => (f.id === fileId ? { id: f.id, status: 'deleted', name: f.name, canRemake } : f));
					}}
					onRemade={() => {
						turn = turnSent(turn, Date.now());
					}}
				/>
			{/if}

			{#if build?.place}
				<LineNote text={m.note_place({ n: String(build.place) })} />
			{:else if build?.fixing}
				<LineNote text={m.note_fixing()} detail={build.fixing.free ? m.note_fixing_free() : undefined} />
			{:else if build && stoppedHere && !working}
				<LineNote text={m.note_stopped()} actionLabel={build.canChange ? m.reply_continue() : undefined} onaction={() => void send(m.stopped_resume_message())} />
			{/if}

			{@render after?.()}
		</div>
	</div>

	<div use:forwardScrollTo={() => scroller} {@attach keepToastsAbove} data-chat-dock class={['relative shrink-0 overscroll-none', !phone && 'px-4 pb-4', !phone && !pane && 'lg:px-12 lg:pb-6']}>
		<div class="cv-jump" data-phone={phone ? 'true' : undefined} data-shown={!atLatest && entries.length > 0 ? 'true' : 'false'}>
			{#if phone}
				<button
					type="button"
					class="cv-v4-m-jump-btn"
					aria-label={unseen === 0 ? m.jump_latest() : unseen === 1 ? m.jump_new_one() : m.jump_new({ count: String(unseen) })}
					onclick={() => jumpToLatest(true)}
				>
					<ChevronDown size={18} />
					{#if unseen > 0}
						<span class="cv-v4-m-jump-badge">{unseen > 99 ? '99+' : unseen}</span>
					{/if}
				</button>
			{:else}
				<button
					type="button"
					class="cv-v4-jump-btn"
					aria-label={unseen === 0 ? m.jump_latest() : unseen === 1 ? m.jump_new_one() : m.jump_new({ count: String(unseen) })}
					onclick={() => jumpToLatest(true)}
				>
					<ArrowDown size={14} />
					{#if unseen > 0}
						<span class="cv-v4-jump-count">{unseen}</span>
					{/if}
				</button>
			{/if}
		</div>
		<div class="cv-trouble" data-phone={phone ? 'true' : undefined} role="status">
			{#if troubleText}{@render v4Note(troubleText, trouble === 'offline' ? WifiOff : Hourglass)}{/if}
		</div>
		{#if phone}
			{#if !questions}{@render above?.()}{/if}
			{#if quote || about.length > 0}<div class="flex flex-col gap-2 px-4 pb-2">{@render v4CodeQuote()}{@render aboutParts()}</div>{/if}
			{#if !questions}
				<MobileChatFlows {flows} {entries} {language} {working} onsend={(text) => void send(text)} onfocus={() => requestAnimationFrame(() => field?.focus())} />
			{/if}
			<AuraChatComposer
				phone
				layout={pane || questions ? 'stacked' : 'pill'}
				bind:value={() => (answering ? answering.typed : draft), writeBox}
				top={questions ? askPanel : undefined}
				action={canBuildNow || questions ? boxAction : undefined}
				answering={answering ? { ready: answering.ready, label: answering.last ? m.clarify_send() : m.clarify_next() } : undefined}
				bind:field
				targetAgentName={dmAgent?.custom ? dmAgent.name : undefined}
				placeholder={answerHint ?? placeholder ?? (pane ? m.workspace_chat_placeholder() : m.mobile_message())}
				busy={working}
				pickerAbove
				noticeText={flows.notice ?? undefined}
				crew={v4Crew}
				model={modelLabel}
				{models}
				thinking={thinkingChoice}
				attached={uploads.uploaded.length > 0}
				blocked={blockedText}
				describedBy={warning ? `${fixId}-fix` : undefined}
				files={chips.length || removedLine ? composerFiles : undefined}
				notice={warning ? modelFix : undefined}
				onattach={() => picker?.click()}
				whileBusy={build ? 'choose' : 'block'}
				mode={build ? { value: build.mode, onchange: build.setMode } : undefined}
				onsend={(text, when) => (answering ? answer(text) : submit(text, undefined, when))}
				onstop={stop}
				onOpenToolsSheet={() => (sheet = { kind: 'tools' })}
				onOpenModelSheet={models.length ? () => (sheet = { kind: 'model' }) : undefined}
				onOpenCrewSheet={crew.length ? () => (sheet = { kind: 'crew' }) : undefined}
			/>
		{:else}
		<div class="mx-auto flex w-full max-w-180 flex-col gap-2">
			{@render v4CodeQuote()}
			{@render aboutParts()}
			<AuraChatComposer
				layout={pane || questions ? 'stacked' : 'pill'}
				bind:value={() => (answering ? answering.typed : draft), writeBox}
				top={questions ? askPanel : undefined}
				action={canBuildNow || questions ? boxAction : undefined}
				answering={answering ? { ready: answering.ready, label: answering.last ? m.clarify_send() : m.clarify_next() } : undefined}
				bind:field
				targetAgentName={dmAgent?.custom ? dmAgent.name : undefined}
				placeholder={answerHint ?? placeholder ?? (pane ? m.workspace_chat_placeholder() : undefined)}
				busy={working}
				pickerAbove
				enterSends={page.data.chat?.enterSends ?? true}
				crew={v4Crew}
				model={modelLabel}
				{models}
				thinking={thinkingChoice}
				attached={uploads.uploaded.length > 0}
				blocked={blockedText}
				describedBy={warning ? `${fixId}-fix` : undefined}
				files={chips.length || removedLine ? composerFiles : undefined}
				notice={warning ? modelFix : undefined}
				onattach={() => picker?.click()}
				whileBusy={build ? 'choose' : 'block'}
				mode={build ? { value: build.mode, onchange: build.setMode } : undefined}
				onsend={(text, when) => (answering ? answer(text) : submit(text, undefined, when))}
				onstop={stop}
				onmodel={(key) => void useModel(key)}
				onthinking={(level) => void useThinking(level)}
			/>
		</div>
		{/if}
	</div>
</div>
{#if viewer && !phone}<div class="cv-drawer">{@render fileViewer(viewer)}</div>{/if}
</div>

{#if phone}
	{@const credits = data.models.groups.find((group) => group.source === 'nomi')?.models.find((option) => option.enabled)}
	<MobileChatSheets
		bind:sheet
		shownTitle={shownTitle ?? m.nav_new_chat()}
		{chatSubtitle}
		{pinned}
		hasProjects={data.projects.length > 0}
		{working}
		messageCount={messages.length}
		{models}
		{modelLabel}
		thinking={thinkingChoice}
		{otherModels}
		creditsModel={credits ? { key: credits.key, label: credits.label } : null}
		crew={v4Crew}
		{groupTitle}
		{groupMembers}
		{addableCrew}
		{feedbackShown}
		bind:replyDelete
		bind:deleteOpen
		bind:fileSheet
		fileSheetDetail={fileSheet ? chipDetail(fileSheet) : ''}
		formatTime={(iso) => clock(iso, time.timeZone)}
		speakerName={nameOf}
		textOf={(message) => splitAttachments(message.content).text}
		onAction={onMenu}
		onRename={(next) => void rename(next)}
		onRate={(message, next) => void ratePhone(message, next)}
		onDislike={(target, feedback) => {
			feedbackShown = { ...feedbackShown, [target.id]: 'disliked' };
			void dislike(target, feedback).then((ok) =>
				ok ? toasts.show({ kind: 'success', title: m.feedback_thanks() }) : (feedbackShown = { ...feedbackShown, [target.id]: null }),
			);
		}}
		onCopy={(text) => void copyText(text)}
		onShareReply={(id) => void share(id)}
		onRegenerate={(id, style) => void regenerate(id, style)}
		onRegenerateWith={(id, key) => void regenerateWith(id, key)}
		onEditMessage={(id) => (editing = id)}
		onSelectText={selectText}
		onAskDeleteReply={(target) => void askDeleteReply(target)}
		onConfirmDeleteReply={(target) => deleteReplyLater(target)}
		onCancelDeleteReply={() => (replyDelete = null)}
		onExportChat={exportChat}
		onConfirmDeleteChat={() => void deleteChat()}
		onPickModel={(key, onCredits, retry) => {
			void useModel(key).then((ok) => ok && retry && retryRun(retry.message, retry.reason, onCredits));
		}}
		onThinking={(level) => void useThinking(level)}
		onAttach={() => picker?.click()}
		onMentionCrew={mentionInComposer}
		onRetryFile={(failed) => uploads.retry(failed.key)}
		onRemoveFile={(failed) => void removeChip(failed)}
	/>
{/if}

{#if shareLink}
	<ChatShareDialog
		bind:open={shareOpen}
		canReply={Boolean(shareReply || shareLink.message_id)}
		hasFiles={chatHasFiles}
		{phone}
		preview={{ agent: mascotForName(shareLink.preview_by), name: shareLink.preview_by ?? m.export_you(), time: clock(new Date(), time.timeZone), excerpt: shareLink.preview }}
		chatMessages={shareLink.chat_messages}
		url={shareUrl}
		expiry={shareDays === null ? m.share_expiry_never() : shareDays === 1 ? m.share_expiry_day() : m.share_expiry_days({ days: String(shareDays) })}
		settings={{ scope: shareLink.scope, mask: shareLink.mask, anyone: shareLink.anyone, files_open: Boolean(shareLink.files_open) }}
		onchange={(settings) => void saveShare(settings, shareDays)}
		onexpiry={() => shareLink && void saveShare({ scope: shareLink.scope, mask: shareLink.mask, anyone: shareLink.anyone, files_open: Boolean(shareLink.files_open) }, EXPIRY[(EXPIRY.indexOf(shareDays) + 1) % EXPIRY.length])}
		oncopy={copyShare}
		onclose={() => (shareOpen = false)}
	/>
{/if}

<ChatMoveDialog bind:open={moveOpen} projects={data.projects} initialChosen={data.chat.inProjectId ?? undefined} onmove={move} />

{#if !phone}
<V4Dialog bind:open={deleteOpen} title={m.chat_delete_title()} size="sm">
	<p class="cv-v4-del-body">{m.chat_delete_body({ count: messages.length })}</p>
	{#snippet footer()}
		<V4Button variant="ghost" onclick={exportChat}>
			<Download size={14} />
			<span>{m.chat_delete_export()}</span>
		</V4Button>
		<V4Button variant="secondary" onclick={() => (deleteOpen = false)}>
			<span>{m.action_cancel()}</span>
		</V4Button>
		<V4Button variant="danger" onclick={deleteChat}>
			<Trash2 size={14} />
			<span>{m.chat_delete()}</span>
		</V4Button>
	{/snippet}
</V4Dialog>
{/if}

<input bind:this={picker} type="file" multiple hidden onchange={pickFiles} />
<p class="sr-only" aria-live="polite">{liveText}</p>
{#if alertText}<p role="alert" class="sr-only">{alertText}</p>{/if}

{#if phone}
	{@const openPdf = viewer
		? {
				id: viewer.file.id,
				name: viewer.file.name,
				meta: [kindLabel(viewer.file), pagesText(viewer.pages) ?? (viewer.file.size !== undefined ? formatBytes(viewer.file.size) : null), m.files_yours_phone()].filter(Boolean).join(' · '),
				status: viewer.status,
				step: viewer.pages ? m.files_opening({ page: String(viewer.page), pages: String(viewer.pages) }) : m.files_opening_page({ page: String(viewer.page) }),
				elapsed: shortElapsed(viewerNow - viewer.started),
				note: m.files_viewer_note_phone(),
				errorBody: viewer.status === 'error' ? m.files_viewer_error_body({ page: String(viewer.page) }) : undefined,
				page: viewer.page,
				attempt: viewer.attempt,
				downloadHref: `/attachments/${viewer.file.id}/content?download`,
			}
		: null}
	{@const openPhoto = made
		? {
				name: m.chat_image_name({ index: String(made.index + 1) }),
				meta: m.chat_image_made_by({ name: made.by }),
				src: made.images[made.index].url,
				where: m.chat_image_where({ index: String(made.index + 1), count: String(made.images.length) }),
				downloadHref: `${made.images[made.index].url}?download`,
			}
		: photo
			? {
					name: photo.file.name,
					meta: [fileMeta(photo.file), m.files_yours_phone()].filter(Boolean).join(' · '),
					src: photo.src ?? `/attachments/${photo.file.id}/content`,
					where: photo.count === 1 ? m.files_photo_where_phone_one() : m.files_photo_where_phone({ index: String(photo.index), count: String(photo.count) }),
					downloadHref: photo.file.id ? `/attachments/${photo.file.id}/content?download` : (photo.src ?? ''),
				}
			: null}
	<MobileFileSheets
		{visionOpen}
		visionGroups={vision.groups}
		visionHidden={vision.hidden}
		pdf={openPdf}
		photo={openPhoto}
		onPickVision={(key) => void pickVisionModel(key)}
		onSendTextOnly={sendTextOnly}
		onCloseVision={closeVision}
		onPdfLoaded={viewerLoaded}
		onPdfRetry={() => void loadViewer()}
		onCloseViewer={() => void closeViewer()}
	/>
{:else}
	{#if made}
		{@const shown = made.images[made.index]}
		<ChatPhotoViewer
			name={m.chat_image_name({ index: String(made.index + 1) })}
			meta={m.chat_image_made_by({ name: made.by })}
			src={shown.url}
			where={m.chat_image_where({ index: String(made.index + 1), count: String(made.images.length) })}
			{phone}
			downloadHref={`${shown.url}?download`}
			onclose={() => void closeViewer()}
		/>
	{/if}

	{#if photo}
		{@const shown = photo}
		<ChatPhotoViewer
			name={shown.file.name}
			meta={[fileMeta(shown.file), m.files_yours(), shown.at ? m.files_sent_at({ time: shown.at }) : null].filter(Boolean).join(' · ')}
			src={shown.src ?? `/attachments/${shown.file.id}/content`}
			where={shown.count === 1
				? m.files_photo_where_one()
				: m.files_photo_where({ index: String(shown.index), count: String(shown.count) })}
			{phone}
			downloadHref={shown.file.id ? `/attachments/${shown.file.id}/content?download` : (shown.src ?? '')}
			onclose={() => void closeViewer()}
		/>
	{/if}
{/if}

<style>
	.cv-v4-pdf-frame {
		min-height: 0;
		width: 100%;
		flex: 1;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface);
	}

	.cv-v4-stream-text {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.6;
		color: var(--nv-text-2);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.cv-v4-stream-text[data-phone='true'] {
		font-size: 16px;
		line-height: 1.55;
		color: var(--nv-text);
	}

	.cv-v4-user {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		gap: 5px;
	}

	.cv-v4-bubble {
		max-width: 560px;
		padding: 11px 14px;
		border-radius: 16px 16px 4px 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
	}

	.cv-v4-text {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.cv-v4-handoff {
		display: flex;
		justify-content: center;
		margin: 4px 0 10px;
	}

	.cv-v4-handoff span {
		padding: 3px 10px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 11.5px;
		font-weight: 500;
	}

	.cv-v4-reply {
		display: flex;
		flex-direction: column;
		gap: 10px;
		width: 100%;
		min-width: 0;
	}

	.cv-v4-reply[data-dimmed='true'] {
		opacity: 0.45;
	}

	.cv-v4-rhead {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.cv-v4-speaker {
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.cv-v4-role {
		padding: 1px 7px;
		border-radius: 6px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-weight: 500;
	}

	.cv-v4-live-step {
		display: contents;
	}

	.cv-v4-rmeta {
		margin-inline-start: auto;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.cv-v4-del-body {
		margin: 0;
		font-size: 14px;
		line-height: 1.55;
		color: var(--nv-text-2);
	}

	.cv-v4-rbody {
		display: flex;
		flex-direction: column;
		gap: 10px;
		min-width: 0;
	}

	.cv-v4-user-meta {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.cv-v4-edit {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 11.5px;
		cursor: pointer;
		opacity: 0;
		transition: opacity var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.cv-v4-user:hover .cv-v4-edit,
	.cv-v4-user:focus-within .cv-v4-edit {
		opacity: 1;
	}

	.cv-v4-edit:hover {
		color: var(--nv-text);
	}

	.cv-v4-ver {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}

	.cv-v4-mini {
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		padding: 0 3px;
	}

	.cv-v4-mini:disabled {
		opacity: 0.35;
		cursor: default;
	}

	.cv-v4-time {
		color: var(--nv-text-3);
	}

	.cv-user-turn[data-fresh='true'] {
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.cv-user-turn[data-fresh='true'] {
				opacity: 0;
				transform: translateY(8px);
			}
		}
	}

	.cv-jump {
		position: absolute;
		top: -48px;
		left: 50%;
		z-index: 15;
		transform: translateX(-50%) translateY(0) scale(1);
		opacity: 1;
		pointer-events: auto;
		transition: opacity var(--nv-dur-base) var(--nv-ease-out), transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.cv-jump[data-shown='false'] {
		opacity: 0;
		transform: translateX(-50%) translateY(8px) scale(0.96);
		pointer-events: none;
		transition: opacity var(--nv-dur-fast) var(--nv-ease-out), transform var(--nv-dur-fast) var(--nv-ease-out);
	}

	.cv-drawer {
		display: flex;
		min-height: 0;
		transition: opacity var(--nv-dur-menu) var(--nv-ease-drawer), transform var(--nv-dur-menu) var(--nv-ease-drawer);
	}

	@media (prefers-reduced-motion: no-preference) {
		@starting-style {
			.cv-drawer {
				opacity: 0;
				transform: translateX(24px);
			}
		}
	}

	.cv-v4-bubble-phone {
		max-width: min(84%, 300px);
	}

	.cv-v4-bubble-phone .cv-v4-text {
		font-size: 15px;
		line-height: 1.45;
	}

	.cv-v4-bubble[data-failed='true'] {
		border-color: var(--nv-danger);
	}

	.cv-v4-pending-meta {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 4px;
	}

	.cv-v4-pending-note {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.cv-v4-pending-note[data-tone='danger'] {
		color: var(--nv-danger);
	}

	.cv-v4-pending-act {
		border: 0;
		background: transparent;
		padding: 6px 4px;
		min-height: 36px;
		font-size: 12.5px;
		font-weight: 500;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
	}

	.cv-jump[data-phone='true'] {
		left: auto;
		right: 14px;
		top: -52px;
		transform: translateY(0) scale(1);
	}

	.cv-jump[data-phone='true'][data-shown='false'] {
		transform: translateY(8px) scale(0.94);
	}

	.cv-v4-m-scroller {
		padding: calc(74px + env(safe-area-inset-top, 0px)) 16px 0;
	}

	.cv-v4-m-scroller[data-has-banners='true'] {
		padding-top: 12px;
	}

	.cv-v4-m-pane-scroller {
		padding-bottom: 24px;
		scroll-padding-bottom: 24px;
	}

	.cv-v4-m-jump-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-md);
		cursor: pointer;
		touch-action: manipulation;
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}


	:global([data-short-viewport]) .cv-v4-m-pane-scroller {
		padding-block: 8px;
	}

	.cv-parked {
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-body);
	}

	.cv-parked span:not(:first-child) {
		min-width: 0;
		flex: 1;
	}

	.cv-v4-m-jump-btn:active {
		transform: scale(0.93);
	}

	.cv-v4-m-jump-badge {
		position: absolute;
		top: -6px;
		right: -4px;
		min-width: 18px;
		height: 18px;
		padding: 0 5px;
		border-radius: 999px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 10.5px;
		font-weight: 700;
		line-height: 18px;
		text-align: center;
		font-variant-numeric: tabular-nums;
	}

	.cv-v4-m-proj-wrap {
		display: flex;
		justify-content: center;
		padding: calc(68px + env(safe-area-inset-top, 0px)) 16px 0;
	}

	.cv-v4-m-proj-pill {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 30px;
		max-width: 100%;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid color-mix(in oklab, var(--nv-accent) 32%, var(--nv-border));
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 12.5px;
		font-weight: 600;
		text-decoration: none;
	}

	.cv-v4-m-proj-pill span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cv-v4-m-banners {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: calc(68px + env(safe-area-inset-top, 0px)) 14px 0;
	}

	.cv-v4-m-banners[data-below-proj='true'],
	.cv-v4-m-banners[data-pane='true'] {
		padding-top: 8px;
	}

	.cv-about {
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.cv-about li {
		display: flex;
		min-width: 0;
		max-width: 100%;
		align-items: center;
		padding-left: 10px;
		border: 1px solid var(--nv-border);
		border-radius: var(--nv-r-md);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: var(--nv-text-control);
		line-height: 1.4;
	}

	.cv-about span {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.cv-about button {
		display: grid;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
	}

	.cv-about button:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	@media (hover: hover) {
		.cv-about button:hover {
			color: var(--nv-text);
		}
	}

	@media (max-width: 768px), (pointer: coarse) {
		.cv-about button {
			width: 44px;
			height: 44px;
		}
	}

	.cv-v4-quote {
		display: flex;
		align-items: center;
		gap: 8px;
		min-width: 0;
		padding: 6px 8px 6px 10px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
	}

	.cv-v4-quote-ic {
		display: inline-flex;
		flex-shrink: 0;
		color: var(--nv-accent-text);
	}

	.cv-v4-quote-ref {
		flex-shrink: 0;
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-micro);
		font-weight: 500;
		color: var(--nv-text);
		font-variant-numeric: tabular-nums;
	}

	.cv-v4-quote-snip {
		min-width: 0;
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-family: var(--nv-font-mono);
		font-size: var(--nv-text-micro);
		color: var(--nv-text-3);
	}

	.cv-v4-quote-close {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		width: 28px;
		height: 28px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.cv-v4-quote-close:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	@media (pointer: coarse), (max-width: 640px) {
		.cv-v4-quote-close {
			min-width: 44px;
			min-height: 44px;
		}
	}

	.cv-v4-m-banner {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 9px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-text);
	}

	.cv-v4-m-banner[data-tone='warn'] {
		border-color: color-mix(in oklab, var(--nv-warn) 36%, var(--nv-border));
		background: var(--nv-warn-soft);
	}

	.cv-v4-m-banner[data-tone='accent'] {
		border-color: color-mix(in oklab, var(--nv-accent) 36%, var(--nv-border));
		background: var(--nv-accent-soft);
	}

	.cv-v4-m-banner-text {
		min-width: 0;
		flex: 1;
	}

	.cv-v4-m-banner-act {
		border: 0;
		background: transparent;
		padding: 4px 6px;
		font-size: 12.5px;
		font-weight: 600;
		color: var(--nv-text);
		text-decoration: none;
		cursor: pointer;
		flex-shrink: 0;
		touch-action: manipulation;
	}

	.cv-v4-m-working {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 6px 8px 6px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.cv-v4-m-work-stack {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
	}

	.cv-v4-m-work-item {
		display: inline-flex;
	}

	.cv-v4-m-work-item + .cv-v4-m-work-item {
		margin-left: -6px;
	}

	.cv-v4-m-work-label {
		min-width: 0;
		flex: 1;
		font-size: 12.5px;
		color: var(--nv-text);
	}

	.cv-v4-cut-text {
		margin: 0;
		font-size: 15px;
		line-height: 1.5;
		color: var(--nv-text);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}

	.cv-v4-older-btn {
		align-self: center;
		border: 0;
		background: transparent;
		padding: 6px 10px;
		border-radius: var(--nv-r-sm);
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		cursor: pointer;
		transition: color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.cv-v4-older-btn:hover {
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.cv-v4-older-loading {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		align-self: center;
		padding: 5px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.cv-v4-divider {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding-block: 4px;
	}

	.cv-v4-divider-line {
		flex: 1;
		height: 1px;
		background: var(--nv-border);
	}

	.cv-v4-by-hand {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		gap: 8px;
		color: var(--nv-text-2);
		font-size: var(--nv-text-control);
		line-height: 1.5;
	}

	.cv-v4-by-hand > :global(:first-child) {
		margin-top: 3px;
	}

	.cv-v4-by-hand > div {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		column-gap: 16px;
	}

	.cv-v4-by-hand p {
		min-width: 0;
		margin: 0;
		overflow-wrap: anywhere;
	}

	.cv-v4-by-hand :global(button) {
		margin-inline-start: -8px;
	}

	.cv-v4-divider-label {
		font-family: var(--nv-font-mono);
		font-size: 10.5px;
		font-weight: 500;
		letter-spacing: 0.05em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.cv-v4-divider[data-tone='accent'] .cv-v4-divider-line {
		background: color-mix(in oklab, var(--nv-accent) 45%, transparent);
	}

	.cv-v4-divider[data-tone='accent'] .cv-v4-divider-label {
		color: var(--nv-accent-text);
	}

	.cv-v4-deleted {
		margin: 0;
		display: flex;
		width: 100%;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.cv-v4-deleted-ic {
		display: inline-flex;
		flex-shrink: 0;
	}

	.cv-v4-deleted-text {
		min-width: 0;
		flex: 1;
		font-style: italic;
	}

	.cv-v4-deleted-undo {
		border: 0;
		background: transparent;
		padding: 4px 8px;
		border-radius: var(--nv-r-sm);
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
		cursor: pointer;
		touch-action: manipulation;
	}

	.cv-v4-followups {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}

	.cv-v4-followup-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 36px;
		padding: 6px 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
		transition: border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.cv-v4-followup-btn:hover {
			border-color: var(--nv-border-strong);
			background: var(--nv-surface-2);
			color: var(--nv-text);
		}
	}

	.cv-v4-pulse-dot {
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		animation: cv-pulse 1.4s ease-in-out infinite;
	}

	@keyframes cv-pulse {
		0%,
		100% {
			opacity: 0.4;
			transform: scale(0.9);
		}
		50% {
			opacity: 1;
			transform: scale(1.1);
		}
	}

	.cv-v4-step-time {
		font-family: var(--nv-font-mono);
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.cv-v4-jump-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		min-width: 36px;
		height: 36px;
		padding: 0 11px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-sm);
		cursor: pointer;
		touch-action: manipulation;
		transition: background var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.cv-v4-jump-btn:active {
		transform: scale(0.94);
	}

	.cv-v4-jump-count {
		font-size: 11.5px;
		font-weight: 600;
		color: var(--nv-accent-text);
		font-variant-numeric: tabular-nums;
	}

	.cv-v4-sent {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-wrap: wrap;
		gap: 6px;
		justify-content: flex-end;
	}

	.cv-v4-sent[data-align='start'] {
		justify-content: flex-start;
	}

	.cv-v4-sent-chip {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		max-width: min(100%, 260px);
		padding: 6px 10px 6px 8px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		touch-action: manipulation;
	}

	.cv-v4-sent-thumb {
		width: 32px;
		height: 32px;
		border-radius: 8px;
		object-fit: cover;
		flex-shrink: 0;
	}

	.cv-v4-sent-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 8px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.cv-v4-sent-copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		gap: 1px;
	}

	.cv-v4-sent-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.cv-v4-sent-meta {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.cv-trouble {
		display: flex;
		justify-content: center;
	}

	.cv-trouble > :global(.cv-v4-note) {
		padding-bottom: 8px;
	}

	.cv-v4-note {
		margin: 0;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
		line-height: 1.4;
		color: var(--nv-text-3);
	}

	.cv-v4-note[data-align='end'] {
		align-self: flex-end;
	}

	.cv-v4-note[data-boxed='true'] {
		display: flex;
		width: 100%;
		padding: 10px 12px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
	}

	.cv-v4-note[data-tone='danger'] {
		color: var(--nv-danger);
	}

	.cv-v4-note-ic {
		display: inline-flex;
		flex-shrink: 0;
	}

	.cv-v4-files-col {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.cv-v4-files-row {
		display: flex;
		align-items: center;
		gap: 6px;
		overflow-x: auto;
		padding: 4px 2px 2px;
	}

	.cv-v4-fix-wrap {
		position: relative;
	}

	.cv-v4-fix {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding: 9px 12px;
		border-radius: 14px;
		border: 1px solid color-mix(in oklab, var(--nv-warn) 38%, var(--nv-border));
		background: var(--nv-warn-soft);
	}

	.cv-v4-fix-text {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		font-size: 12.5px;
		color: var(--nv-text);
	}

	.cv-v4-fix-acts {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.cv-v4-fix-primary,
	.cv-v4-fix-ghost {
		min-height: 32px;
		padding: 0 10px;
		border-radius: 999px;
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
	}

	.cv-v4-fix-primary {
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.cv-v4-fix-ghost {
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
	}

	.cv-v4-images {
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.cv-v4-img-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
	}

	.cv-v4-img-grid[data-phone='true'] {
		gap: 6px;
	}

	.cv-v4-img-grid[data-single='true'] {
		grid-template-columns: minmax(0, 356px);
	}

	.cv-v4-img-tile {
		position: relative;
		box-sizing: border-box;
		height: 200px;
		padding: 0;
		border: 1px solid var(--nv-border);
		border-radius: 14px;
		overflow: hidden;
		background: var(--nv-surface-2);
	}

	.cv-v4-img-btn {
		display: block;
		width: 100%;
		cursor: pointer;
	}

	.cv-v4-img-tile[data-hero='true'] {
		grid-column: 1 / -1;
		height: 200px;
	}

	.cv-v4-img-grid[data-phone='true'] .cv-v4-img-tile:not([data-hero='true']) {
		height: 140px;
	}

	.cv-v4-img-tile img {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.cv-v4-img-actions {
		position: absolute;
		top: 10px;
		right: 10px;
		display: flex;
		gap: 6px;
		opacity: 0;
		transition: opacity var(--nv-dur-fast) ease;
	}

	.cv-v4-img-tile:hover .cv-v4-img-actions,
	.cv-v4-img-tile:focus-within .cv-v4-img-actions {
		opacity: 1;
	}

	.cv-v4-img-act {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: 8px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		cursor: pointer;
		text-decoration: none;
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.cv-v4-img-act:hover {
			background: var(--nv-surface-2);
		}
	}

	.cv-v4-img-making {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 4px;
		height: 200px;
		border-radius: 14px;
		border: 1px dashed var(--nv-border-strong);
		background: var(--nv-surface);
		font-size: 12.5px;
		color: var(--nv-text-2);
	}

	.cv-v4-img-meta {
		margin: 0;
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.cv-v4-estimate {
		margin: 0;
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
		font-family: var(--nv-font-mono);
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.cv-v4-estimate[data-high='true'] {
		color: var(--nv-warn);
	}

	.cv-v4-estimate-warn {
		padding: 1px 6px;
		border-radius: var(--nv-r-pill);
		background: color-mix(in srgb, var(--nv-warn) 14%, transparent);
		font-family: inherit;
		font-weight: 500;
	}

	[data-message-id] {
		content-visibility: auto;
		contain-intrinsic-block-size: auto 120px;
	}

	.cv-root[data-theme='dark'] :global(.ac-send-btn:not([data-ready='true'])) {
		background: var(--nv-surface-2);
		border: 1px solid var(--nv-border-strong);
		color: var(--nv-text-2);
	}

	.cv-root[data-theme='dark'] :global(.ac-send-btn[data-ready='true']) {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.cv-root[data-theme='light'] :global(.ac-send-btn:not([data-ready='true'])),
	:global([data-nv-root][data-theme='light']) .cv-root :global(.ac-send-btn:not([data-ready='true'])) {
		background: var(--nv-surface-2);
		border: 1px solid var(--nv-border-strong);
		color: var(--nv-text-3);
	}

	.cv-root[data-theme='light'] :global(.ac-send-btn[data-ready='true']) {
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.cv-root[data-pane='true'] :global([data-nv-composer])::before {
		inset: -3px;
		filter: blur(12px);
		opacity: 0.24;
	}

	.cv-root[data-pane='true'] :global([data-nv-composer]:focus-within)::before {
		opacity: 0.48;
	}

	.cv-root[data-pane='true'] :global([data-nv-composer][data-active='true'])::before {
		opacity: 0.55;
	}

	.cv-root[data-pane='true'][data-theme='light'] :global([data-nv-composer]:not([data-composer-layout='stacked'])),
	.cv-root[data-pane='true'][data-theme='light'] :global([data-nv-composer][data-composer-layout='stacked']:focus-within),
	.cv-root[data-pane='true'][data-theme='light'] :global([data-nv-composer][data-composer-layout='stacked'][data-active='true']) {
		box-shadow: var(--nv-shadow-card);
	}

	.cv-root :global(.ac-stop-btn svg) {
		fill: currentColor;
	}

	@container (min-width: 441px) {
		.cv-root :global(.ac-pill) {
			gap: 8px;
		}

		.cv-root :global(.ac-pill .ac-input) {
			padding-inline-end: 10px;
		}
	}

	@media (max-width: 640px), (pointer: coarse) {
		.cv-root :global(.ac-input) {
			font-size: 16px;
		}

		.cv-root :global(.ac-wrap[data-phone='true']) {
			padding-inline: 12px;
			padding-bottom: max(12px, env(safe-area-inset-bottom, 0px));
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.cv-v4-pulse-dot {
			animation: none;
		}
		.cv-jump,
		.cv-jump[data-shown='false'] {
			transform: translateX(-50%);
		}
		.cv-jump[data-phone='true'],
		.cv-jump[data-phone='true'][data-shown='false'] {
			transform: none;
		}
	}
</style>
