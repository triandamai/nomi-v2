import { onMount, untrack } from 'svelte';
import { m } from '$lib/paraglide/messages';
import { pageAction } from '$lib/pageAction';
import { clock as appClock } from '$lib/clock';
import { loadCheck, publishWith } from '$lib/projects/publishCheck';
import { sanitizeUiError } from './panels/plainError';
import { deployRows, finished, initialStages, publishState, publishing } from '$lib/projects/deploy';
import type {
	AnalyticsRangeKey,
	BoardColumn,
	DeployOverview,
	HostingMap,
	ExportSummary,
	IssueBoard,
	MetricsRange,
	ProjectAnalyticsOverview,
	ProjectEmailOverview,
	ProjectGeneralSettings,
	ProjectMediaList,
	ProjectMemoryDocsOverview,
	ProjectPersonalizeOverview,
	ProjectRoadmapOverview,
	ProjectSeoAuditOverview,
	ProjectShowcase,
	ProjectShowcaseUpdateInput,
	ProjectSkillRecord,
	ProjectSkillsOverview,
	ProjectSkillTarget,
	ProjectUsage,
	QueryResult,
	RoadmapInitiative,
	RoadmapInitiativeStatus,
	RoadmapMilestone,
	RoadmapMilestoneStatus,
	MemoryDocRecord,
	MemoryDocRevision,
	MemoryDocScope,
	PersonalizeScope,
	ProjectAnalyticsMode,
	ProjectNotificationPrefs,
	SandboxStatus,
	SeoAuditCheck,
} from '$lib/adapters/api';
import { moveOnBoard } from '$lib/projects/issues';
import { toasts } from '$lib/toasts';
import type { DatabaseView, Monitoring, RelayView, TransferTarget } from '$lib/server/workspace';
import { analyticsSummary, clientErrorRows, monitorStats, resourceRows, siteStats, sourceRows, topPageRows, trafficBars } from '$lib/projects/monitor';
import { usageView } from '$lib/projects/usage';
import { getLocale } from '$lib/paraglide/runtime';
import { colourFile } from '$lib/code/colour';
import { pageAddress } from '$lib/projects/previewFrame';
import { fileTree, firstFile, quoteLines } from '$lib/projects/code';

export type PaneView = 'preview' | 'design' | 'code' | 'terminal';
export type SubdomainCheck = { state: 'idle' } | { state: 'checking' } | { state: 'available' } | { state: 'taken'; message: string; suggestions?: string[] };
export type CodeKind = 'keyword' | 'string' | 'fn' | 'number' | 'type' | 'comment' | 'punct';
export type CodeToken = { text: string; kind?: CodeKind };
export type CodeLine = CodeToken[];
import { usesSandbox, type SandboxPhase } from '$lib/projects/sandbox';
import { SandboxRuntime } from '$lib/projects/sandbox.svelte';
import { keepPicture, lastPicture } from '$lib/projects/lastPicture';
import { previewFrame } from '$lib/projects/previewFrame';
import { PreviewFrames } from '$lib/projects/previewFrames.svelte';
import { projectModes, type BuildMode } from '$lib/adapters/build';
import type { PreviewLive } from './components/PreviewStage.svelte';
import { DeviceRuntime } from '$lib/projects/device.svelte';
import { loadsAgainIsolated, loadsAgainShared } from '$lib/projects/isolation';
import { DEVICE_RUNTIME_ON, deviceHref } from '$lib/projects/device';
import { ProjectLive } from '$lib/projects/live.svelte';
import { uploadProjectFile } from '$lib/projects/mediaUpload';
import { distinctInitials, peerFor, pointersIn } from '$lib/projects/peers';
import { closeLink, loadSharing, makeLink, type Sharing } from '$lib/projects/share';
import { goBackTo, loadVersions } from '$lib/projects/versions';
import { closestPlace, follow, type WaitingMessages } from '$lib/chat/build/waiting';
import { answeredRequests, askLine, movableAsk, myOpenRequest, openRequests, type AskQueue, type OwnFix, type PublishRequestRow, type QueuedAsk } from '$lib/projects/asks';
import { goto, invalidate } from '$app/navigation';
import { settledRefresh } from '$lib/live/settle';
import { navigating, page } from '$app/state';
import type { StudioApproval } from '$lib/design/designStudio';
import type { ChatEvent } from '$lib/chat/events';
import { applyChatEventToSora, createSoraTracker, type SoraCanvasActivity } from '$lib/design/soraActivity';
import { editingApi } from '$lib/canvas/api';
import { Canvas, type PeerOnPart } from '$lib/canvas/canvas.svelte';
import type { CanvasTool } from '$lib/canvas/modes';
import { aboutComment, readPin, type CommentPin, type CommentThread, type NewComment, type PreviewComment } from '$lib/canvas/comments';
import { pagePath } from '$lib/canvas/words';
import type { BuildContext } from '$lib/chat/build/context';
import type { Restored } from '$lib/chat/build/undo';
import type { PageData as RoutePageData } from './$types';

/** The workspace's own data: a web app's (a presentation or a video opens in its studio instead). */
type PageData = Exclude<RoutePageData, { kind: 'presentation' } | { kind: 'video' }>;

/** The desktop's tool sheets (the phone opens the same ones as bottom sheets). */
export type ToolSheet =
	| 'deployments'
	| 'issues'
	| 'domain'
	| 'branding'
	| 'seo'
	| 'media'
	| 'email'
	| 'showcase'
	| 'analytics'
	| 'roadmap'
	| 'personalize'
	| 'skills'
	| 'memory'
	| 'usage'
	| 'database'
	| 'hosting'
	| 'settings'
	| 'people'
	| 'environment';
export type DatabaseSection = 'tables' | 'query' | 'files' | 'functions' | 'auth';
/** How often an open Issues sheet reads the board again. */
const BOARD_POLL_MS = 15_000;
const LINE_EVERY_MS = 5_000;
const DEPLOY_RETRY_MS = 1_500;
const DEPLOY_RETRY_MOST_MS = 30_000;
const DEPLOY_TRIES_BEFORE_SAYING_SO = 3;
const PICTURE_AFTER_MS = 20_000;
/** Changes the project's own data doesn't carry: only the panel showing them reads again, if it has. */
const PANEL_EVENTS: Record<string, (ws: Workspace) => void> = {
	'issues.changed': (ws) => void (ws.board && ws.loadBoard()),
	'comments.changed': (ws) => void (ws.commentsLoaded && ws.loadComments()),
	'roadmap.updated': (ws) => void (ws.roadmapData && ws.loadRoadmap()),
	'publish_request.changed': (ws) => void ws.refresh(),
	'memory.updated': () => {},
	'personalize.updated': () => {},
	'skills.updated': () => {},
};
const PEER_TONES = { 1: '#0f766e', 2: '#c2410c' } as const;
/** A `?open=` link, read once when the workspace opens (each layout opens it its own way). */
export type OpenRequest = { open: string; file: string | null };
/** What a new person's invite gave back (People, G10): the link to copy and when it runs out. */
export type InviteSent = { email: string; added: boolean; path: string | null; expiresAt: string | null };

const seoFields = (seo: PageData['project']['seo']) => ({
	seoTitle: seo?.title ?? '',
	seoDescription: seo?.description ?? '',
	seoOgTitle: seo?.og_title ?? '',
	seoOgDescription: seo?.og_description ?? '',
	seoOgImageUrl: seo?.og_image_url ?? '',
	seoTwitterCard: seo?.twitter_card === 'summary' ? ('summary' as const) : ('summary_large_image' as const),
	brandingFaviconUrl: seo?.favicon_url ?? '',
	brandingTheme: seo?.branding_theme === 'light' || seo?.branding_theme === 'dark' ? seo.branding_theme : ('system' as const),
	brandingAccent: seo?.branding_accent ?? '#10b981',
	brandingShowBadge: seo?.show_nomi_badge ?? true,
});

/**
 * A project's workspace, shared by its two layouts (AGENTS.md §9 "A project's workspace"; Mobile
 * Build): the desktop's split and the phone's screen read the same state and call the same
 * actions, and only one of them is mounted. Everything here was the desktop page's script: the
 * deploy overview and its poll, the sandbox, the project's live link (presence, follow, deploy
 * changes), the asks in line and the requests to publish, and every tool's state and action.
 * Made while the page initialises (it starts its own effects and timers there).
 */
export class Workspace {
	readonly #data: () => PageData;
	readonly time = appClock();

	constructor(data: () => PageData, opened: () => unknown = data) {
		this.#data = data;
		this.deploy = untrack(() => data().deploy);
		this.showcased = untrack(() => data().showcase?.showcase ?? false);
		this.codePath = untrack(() => firstFile(data().project.files));

		$effect(() => {
			const next = this.#data().deploy;
			const id = this.projectId;
			untrack(() => {
				const before = this.#deployOf === id ? this.deploy : null;
				this.#deployOf = id;
				if (next) this.settled(before, next);
				this.#deployKnown(next ?? before);
			});
		});
		$effect(() => {
			if (this.deploy) return;
			void this.projectId;
			const brought = this.#data().deployReady;
			let stopped = false;
			let timer: ReturnType<typeof setTimeout> | undefined;
			const look = async (tries: number) => {
				await this.refresh();
				if (stopped || this.deploy) return;
				if (tries >= DEPLOY_TRIES_BEFORE_SAYING_SO) this.deployFailed = true;
				timer = setTimeout(() => void look(tries + 1), Math.min(DEPLOY_RETRY_MS * 2 ** (tries - 1), DEPLOY_RETRY_MOST_MS));
			};
			void Promise.resolve(brought)
				.catch(() => null)
				.then((first) => {
					if (stopped || untrack(() => this.deploy)) return;
					if (first) this.#deployKnown(first);
					else void look(1);
				});
			return () => {
				stopped = true;
				clearTimeout(timer);
			};
		});
		$effect(() => {
			const approval = this.#data().design?.approval ?? null;
			const id = this.projectId;
			untrack(() => this.#approvalShown(id, approval));
		});
		$effect(() => {
			this.showcased = this.#data().showcase?.showcase ?? false;
		});
		$effect(() => {
			this.syncSeoFromProject();
		});
		$effect(() => {
			const peers = this.peersOnParts;
			untrack(() => this.canvas.showPeers(peers));
		});
		$effect(() => {
			void this.canvas.mine;
			void this.peers.length;
			untrack(() => this.view === 'preview' && this.publishFocus(true));
		});
		// The sandbox runs while the workspace is open.
		$effect(() => {
			if (!this.sandboxOn || (this.onDevice ? loadsAgainIsolated(this.projectId) : loadsAgainShared(this.projectId))) return;
			const one = this.onDevice ? new DeviceRuntime(this.projectId) : new SandboxRuntime(this.projectId);
			this.runtime = one;
			void one.start();
			return () => {
				one.stop();
				this.runtime = null;
			};
		});
		$effect(() => {
			void opened();
			untrack(() => {
				const initialState = this.data.sandboxState;
				this.sandboxResolved = null;
				this.sandboxProbing = false;
				this.sandboxUnavailable = null;
				this.sandboxUnavailableError = null;
				this.#probing = null;
				if (initialState === 'retry') void this.probeSandbox();
			});
		});
		$effect(() => {
			const pane = this.workspaceView;
			const view = this.view;
			const previewVisible = this.phone || Boolean(this.data.phone) ? pane === 'pane' : view === 'preview';
			if (!previewVisible) return;
			untrack(() => {
				if (this.runtime instanceof SandboxRuntime) {
					void this.runtime.ensureAwake();
				} else if (
					!this.sandboxOn &&
					!this.onDevice &&
					!this.frame &&
					this.project.stack !== 'static' &&
					this.project.status === 'ready' &&
					(this.sandboxNotice === 'retry' ||
						this.sandboxNotice === 'cooling_down' ||
						this.sandboxNotice === 'allowance_exceeded' ||
						this.data.sandboxState === undefined)
				) {
					void this.probeSandbox();
				}
			});
		});
		$effect(() => {
			const { id, status } = this.project;
			untrack(() => {
				const before = this.#wasAt;
				this.#wasAt = { id, status };
				if (before?.id === id && before.status !== 'ready' && status === 'ready') this.#showFirstVersion();
			});
		});
		$effect(() => {
			if (!this.sandboxOn || this.onDevice || this.viewer) return;
			const id = this.projectId;
			void loadSharing(id).then((sharing) => {
				if (id === this.projectId) this.tryLink = sharing;
			});
		});
		$effect(() => {
			if (!this.stacked) return;
			const { runtime, sandboxPhase: phase } = this;
			const base = runtime?.previewUrl ?? null;
			const answered = runtime instanceof SandboxRuntime ? runtime.answered : null;
			untrack(() => {
				if (base) this.frames.serve(base, answered?.version ?? null);
				else if (phase === 'stopped' || phase === 'failed') this.frames.clear();
				else if (phase === 'starting' || phase === 'waking') this.frames.restarting();
				if (answered) this.frames.answered(answered);
			});
		});
		$effect(() => {
			const link = this.live;
			if (!link || !this.stacked) return;
			return link.onPreviewReady(this.frames.answered);
		});
		$effect(() => {
			if (!this.stacked) return;
			const id = this.projectId;
			let shown: string | null = null;
			void lastPicture(id).then((picture) => {
				if (!picture || id !== this.projectId) return;
				shown = URL.createObjectURL(picture);
				this.picture = shown;
			});
			return () => {
				this.frames.clear();
				this.picture = null;
				if (shown) URL.revokeObjectURL(shown);
			};
		});
		$effect(() => {
			if (!this.stacked || !this.frames.front || this.frames.back || this.starter) return;
			const [id, path] = [this.projectId, untrack(() => this.previewFocus.path)];
			const quiet = setTimeout(() => void keepPicture(id, pagePath(path)), PICTURE_AFTER_MS);
			return () => clearTimeout(quiet);
		});
		onMount(() => {
			const tick = setInterval(() => {
				if (!document.hidden) this.now = new Date();
			}, 3000);
			return () => clearInterval(tick);
		});
		// `?open=`: read once, then the address is tidied so a reload doesn't open it again.
		onMount(() => {
			const open = page.url.searchParams.get('open');
			if (!open) return;
			this.opened = { open, file: page.url.searchParams.get('file') };
			const url = new URL(page.url);
			url.searchParams.delete('open');
			url.searchParams.delete('file');
			void goto(url, { replaceState: true, noScroll: true, keepFocus: true });
		});
		// The Issues sheet reads the board when it opens, and again while it's open (the crew moves cards too).
		$effect(() => {
			if (this.sheet !== 'issues' || !this.project.id) return;
			untrack(() => void this.loadBoard());
			const timer = setInterval(() => !document.hidden && void this.loadBoard(), BOARD_POLL_MS);
			return () => clearInterval(timer);
		});
		$effect(() => {
		// Another project opened in this page starts again from its own month.
			if (this.sheet !== 'usage' || !this.project.id) return;
			untrack(() => void this.loadUsage(null));
		});
		$effect(() => {
			if (this.sheet === 'database' && this.canRead) void this.loadDatabase(this.dbSource, this.dbTable);
		});
		$effect(() => {
			if (this.sheet !== 'hosting' || !this.project.id) return;
			void this.liveUrl;
			void this.liveNumber;
			untrack(() => void this.loadHosting());
		});
		$effect(() => {
			if (this.sheet !== 'branding' || !this.projectId) return;
			untrack(() => void this.loadBranding());
		});
		$effect(() => {
			if (this.sheet !== 'seo' || !this.project.id) return;
			untrack(() => void this.loadSeoAudit());
		});
		$effect(() => {
			if (this.sheet !== 'media' || !this.project.id) return;
			untrack(() => void this.loadMedia(this.mediaFolder));
		});
		$effect(() => {
			if (this.sheet !== 'email' || !this.project.id) return;
			untrack(() => void this.loadEmail());
		});
		$effect(() => {
			if (this.sheet !== 'showcase' || !this.project.id) return;
			untrack(() => void this.loadShowcaseDetail());
		});
		$effect(() => {
			if (this.sheet !== 'analytics' || !this.project.id) return;
			const range = this.analyticsRange;
			untrack(() => void this.loadAnalytics(range));
		});
		$effect(() => {
			if (this.sheet !== 'roadmap' || !this.project.id) return;
			untrack(() => void this.loadRoadmap());
		});
		$effect(() => {
			if (this.sheet !== 'personalize' || !this.project.id) return;
			untrack(() => void this.loadPersonalize());
		});
		$effect(() => {
			if (this.sheet !== 'memory' || !this.project.id) return;
			untrack(() => void this.loadMemoryDocs());
		});
		$effect(() => {
			if (this.sheet !== 'skills' || !this.project.id) return;
			untrack(() => void this.loadSkills());
		});
		$effect(() => {
			if (this.sheet !== 'settings' || !this.project.id) return;
			untrack(() => void this.loadGeneralSettings());
		});
		$effect(() => {
			if (this.codeOpen && this.codePath) void this.readFile(this.codePath);
		});
		// The project's live link keeps the person counted as here while the workspace is open.
		$effect(() => {
			const one = new ProjectLive(this.projectId);
			this.live = one;
			one.start();
			return () => {
				one.stop();
				this.live = null;
			};
		});
		$effect(() => {
			this.live?.moveTo({ view: this.view, path: this.view === 'code' ? this.codePath : null });
		});
		$effect(() => {
			void this.view;
			void this.device;
			void this.codePath;
			untrack(() => this.publishFocus(true));
		});
		$effect(() => {
			const target = this.following;
			if (!target) return;
			untrack(() => this.live?.requestFollowSync(target));
		});
		$effect(() => {
			const link = this.live;
			if (!link) return;
			return link.onFollowSyncRequest(() => this.publishFocus(true));
		});
		$effect(() => {
			const where = this.followedView;
			const focus = this.followedFocus;
			const path = focus?.view === 'code' && focus.path ? focus.path : this.followedPath;
			if (!where || (where === 'terminal' && !this.sandboxOn)) return;
			untrack(() => {
				if (this.view !== where) this.view = where;
				if (where === 'code' && path && path !== this.codePath) this.openFile(path);
				if (where === 'preview' && focus?.view === 'preview' && focus.device && this.device !== focus.device) {
					this.device = focus.device;
				}
			});
		});
		$effect(() => {
			if (this.following && (!this.followed || this.view !== untrack(() => this.followedView))) this.following = null;
		});
		$effect(() => {
			if (!this.live || !Object.keys(this.live.pointers).length) return;
			const timer = setInterval(() => (this.pointerClock = Date.now()), 1000);
			return () => clearInterval(timer);
		});
		$effect(() => {
			if (!this.inLine) return;
			const timer = setInterval(() => void this.loadQueue(), LINE_EVERY_MS);
			return () => clearInterval(timer);
		});
		onMount(() => {
			void this.loadQueue();
			void this.loadRequests();
		});
		$effect(() => {
			const link = this.live;
			if (!link) return;
			const project = settledRefresh(() => void invalidate('app:workspace-project'), () => !!navigating.to);
			let openedBefore = false;
			const stop = link.onDeployChange((event) => {
				void this.loadRequests();
				const panels = event ? PANEL_EVENTS[event] : undefined;
				if (panels) return panels(this);
				void this.refresh();
				if (event || openedBefore) project.schedule();
				if (!event) openedBefore = true;
			});
			const stopSteps = link.onPublishStep((publish, step) => this.#publishReached(publish, step));
			return () => {
				stop();
				stopSteps();
				project.cancel();
			};
		});
		$effect(() => {
			const link = this.live;
			const runtime = this.runtime;
			if (!link || !runtime) return;
			return link.onSandboxChange(() => {
				void runtime.onSandboxChange();
			});
		});
	}

	/** The phone's layout is showing (a few toasts say things its own way). */
	phone = false;

	get data() {
		return this.#data();
	}
	readonly project = $derived(this.data.project);
	/** A static site's own files, sandboxed; the address carries a grant that lasts an hour at most. */
	readonly staticPreview = $derived(this.data.preview);

	// ── Publishing ────────────────────────────────────────────────────────────────────────────
	deploy = $state<DeployOverview | null>(null);
	deployFailed = $state(false);
	#deployOf: string | null = null;
	#refreshing: Promise<void> | null = null;
	#refreshAgain = false;
	now = $state(new Date());
	readonly liveRow = $derived(this.deploy?.publishes.find((one) => one.is_live && one.environment === 'production'));
	readonly liveUrl = $derived(this.deploy?.url ?? this.data.live?.url ?? null);
	readonly liveNumber = $derived(this.liveRow?.version ?? this.data.live?.deploys ?? null);
	/** Completed stages waiting to publish before the first publish. */
	readonly initialStages = $derived(initialStages(this.project));
	/** What the Publish button says. */
	readonly button = $derived(this.deploy ? publishState(this.deploy, this.initialStages, this.now) : ({ state: 'off' } as const));
	readonly productionPublishes = $derived(this.deploy?.publishes.filter((one) => one.environment === 'production') ?? []);
	readonly rows = $derived(this.deploy ? deployRows(this.productionPublishes, this.now, this.time.timeZone) : []);
	readonly nextNumber = $derived((this.deploy?.publishes.reduce((top, one) => Math.max(top, one.version), 0) ?? 0) + 1);
	readonly status = $derived(
		this.liveUrl
			? { label: m.workspace_status_live(), tone: 'accent' as const }
			: this.project.status === 'building'
				? { label: m.workspace_status_building(), tone: 'quiet' as const }
				: this.project.status === 'ready'
					? { label: m.workspace_status_ready(), tone: 'warning' as const }
					: { label: m.workspace_status_planning(), tone: 'quiet' as const },
	);
	readonly shownUrl = $derived(this.liveUrl ? this.liveUrl.replace(/^https?:\/\//, '').replace(/\/$/, '') : m.workspace_preview_files());
	readonly initials = $derived(
		(this.data.person?.name ?? '')
			.split(/\s+/)
			.map((word: string) => word.charAt(0))
			.join('')
			.slice(0, 2)
			.toUpperCase() || '·',
	);

	#publishReached(publish: string, step: string) {
		if (!this.deploy?.publishes.some((one) => one.id === publish)) return;
		this.deploy = { ...this.deploy, publishes: this.deploy.publishes.map((one) => (one.id === publish && one.status === 'running' ? { ...one, step } : one)) };
	}

	#deployKnown(next: DeployOverview | null) {
		this.deploy = next;
		this.deployFailed = false;
	}

	refresh(): Promise<void> {
		if (this.#refreshing) {
			this.#refreshAgain = true;
			return this.#refreshing;
		}
		const reading = async () => {
			do {
				this.#refreshAgain = false;
				await this.#readDeploy();
			} while (this.#refreshAgain);
		};
		this.#refreshing = reading().finally(() => (this.#refreshing = null));
		return this.#refreshing;
	}

	async #readDeploy() {
		const id = this.project.id;
		const response = await fetch(`/projects/${id}/deploy`).catch(() => null);
		if (!response?.ok) return;
		const next = (await response.json().catch(() => null)) as DeployOverview | null;
		if (!next || id !== this.project.id) return;
		this.settled(this.deploy, next);
		this.#deployKnown(next);
	}

	retryDeploy = () => {
		this.deployFailed = false;
		void this.refresh();
	};

	#approvalSeen: { id: string; at: number } | null = null;
	#approvalShown(id: string, approval: StudioApproval | null) {
		const before = this.#approvalSeen;
		const at = approval ? Date.parse(approval.created_at) : 0;
		this.#approvalSeen = { id, at };
		if (!approval || before?.id !== id || at <= before.at || !this.me || approval.user_id === this.me) return;
		const name = this.people?.people.find((one) => one.user_id === approval.user_id)?.name;
		if (name) toasts.show({ kind: 'success', title: m.studio_approved_by({ name, version: approval.version }) });
	}

	/** A publish that has just finished says so: live with a way back, or failed with its reason. */
	settled(before: DeployOverview | null, after: DeployOverview) {
		const done = finished(before, after);
		if (done?.status === 'succeeded') {
			const previous = after.publishes.find((one) => one.status === 'succeeded' && one.id !== done.id && one.can_roll_back && one.environment === done.environment);
			// A phone says a roll back as the pen draws it (J1r3Q): which build it is, and Restore.
			if (this.phone && done.rollback_of_version !== null) {
				toasts.show({
					kind: 'success',
					title: m.pb_rolled_back_live({ number: done.version }),
					detail: m.pb_same_build({ number: done.rollback_of_version }),
					...(previous && { action: { label: m.pb_restore({ number: previous.version }), onclick: () => void this.rollBack(previous.id) } }),
				});
				return;
			}
			toasts.show({
				kind: 'success',
				title: m.deploy_live({ number: done.version }),
				...(previous && { action: { label: m.deploy_roll_back_to({ number: previous.version }), onclick: () => void this.rollBack(previous.id) } }),
			});
		} else if (done?.status === 'failed') {
			toasts.show({ kind: 'error', title: after.url ? m.publish_failed_online() : m.publish_failed_nothing(), detail: sanitizeUiError(done.error, m.deploy_failed_body()) });
		}
	}

	confirming = $state(false);
	checkBeforePublish = () => loadCheck(this.project.id);
	startPublish = async (tables: string[]) => {
		const answer = await publishWith(this.project.id, tables);
		if ('started' in answer) {
			await this.refresh();
			this.confirming = false;
		}
		return answer;
	};

	rollingBack = $state<string>();
	async rollBack(publishId: string) {
		this.rollingBack = publishId;
		const result = await pageAction(`/projects/${this.project.id}`, 'rollback', { publish: publishId });
		this.rollingBack = undefined;
		if (!result.ok) {
			if (result.message) toasts.show({ kind: 'error', title: m.deploy_couldnt_start(), detail: result.message });
			return;
		}
		await this.refresh();
	}

	cancellingPublish = $state(false);
	cancelPublish = async (publishId?: string) => {
		const target = publishId ?? this.deploy?.publishes.find((one) => one.status === 'running')?.id;
		if (!target || this.cancellingPublish) return;
		this.cancellingPublish = true;
		try {
			const response = await fetch(`/projects/${this.project.id}/deploy?publishId=${encodeURIComponent(target)}`, { method: 'DELETE' }).catch(() => null);
			if (!response || !response.ok) {
				const body = (await response?.json().catch(() => null)) as { error?: string } | null;
				toasts.show({ kind: 'error', title: body?.error || m.action_failed() });
				return;
			}
			await this.refresh();
		} finally {
			this.cancellingPublish = false;
		}
	};

	// ── The sandbox ───────────────────────────────────────────────────────────────────────────
	/** The project runs on this device (WebContainer) instead of the sandbox: the person chose "Use your device instead". */
	readonly onDevice = $derived(Boolean(this.data.deviceRun));
	sandboxResolved = $state<boolean | null>(null);
	sandboxProbing = $state(false);
	sandboxUnavailable = $state<'cooling_down' | 'allowance_exceeded' | 'disabled' | 'retry' | null>(null);
	sandboxUnavailableError = $state<string | null>(null);
	#probing: Promise<void> | null = null;
	readonly sandboxEffective = $derived(this.sandboxResolved ?? this.data.sandbox);
	/** A runtime serves the preview and the terminal: the backend's sandbox, or this device. */
	readonly sandboxOn = $derived(this.sandboxEffective || this.onDevice);
	readonly sandboxNotice = $derived(
		this.sandboxEffective
			? null
			: (this.sandboxUnavailable ??
				(this.data.sandboxState && this.data.sandboxState !== 'active' && this.data.sandboxState !== 'browser'
					? this.data.sandboxState
					: null)),
	);
	readonly sandboxCoolingDown = $derived(!this.sandboxOn && this.sandboxNotice === 'cooling_down');
	readonly sandboxAllowanceExceeded = $derived(!this.sandboxOn && this.sandboxNotice === 'allowance_exceeded');
	readonly projectId = $derived(this.project.id);
	runtime = $state<SandboxRuntime | DeviceRuntime | null>(null);
	readonly sandboxPhase = $derived(this.runtime?.phase ?? 'loading');
	readonly modes = $derived(projectModes(this.project));
	readonly #savedMode = $derived(this.modes.chat_mode);
	chatMode = $derived(this.#savedMode);
	#setMode = (mode: BuildMode) => void (this.chatMode = mode);
	readonly stacked = $derived(this.modes.build_order === 'build_first' && this.sandboxEffective && !this.onDevice);
	readonly frames = new PreviewFrames(() => this.previewFocus.path);
	readonly starter = $derived(this.runtime instanceof SandboxRuntime && this.runtime.starter);
	picture = $state<string | null>(null);
	readonly #onScreen = $derived(previewFrame({ url: this.frames.front?.url ?? null, phase: this.sandboxPhase, starter: this.starter, nextLoading: this.frames.back !== null }));
	readonly liveStage = $derived<PreviewLive | null>(
		this.stacked
			? {
					frames: this.frames,
					note: this.#onScreen.note,
					picture: this.picture,
					place: () => ({ scrollX: this.previewFocus.scrollX, scrollY: this.previewFocus.scrollY }),
					onswap: () => this.frameSwapped(),
				}
			: null,
	);
	#wasAt: { id: string; status: string } | null = null;
	#showFirstVersion() {
		if (this.view === 'code' || this.view === 'terminal') return;
		this.view = 'preview';
		if (this.stacked && this.currentPreviewPath !== '/') this.frames.open('/');
	}
	openPage = (path: string) => {
		this.view = 'preview';
		this.workspaceView = 'pane';
		if (!this.stacked || pagePath(path) === this.currentPreviewPath) return;
		this.previewFocus = { ...this.previewFocus, path, scrollX: 0, scrollY: 0 };
		this.frames.open(path);
	};
	goToPage = (path: string) => {
		this.previewFocus = { ...this.previewFocus, path, scrollX: 0, scrollY: 0 };
		if (this.stacked) return this.frames.open(path);
		this.#asked = { base: this.#home, path };
		this.reloads += 1;
	};
	#asked = $state.raw<{ base: string | null; path: string } | null>(null);
	readonly #home = $derived(this.sandboxOn ? (this.runtime?.previewUrl ?? null) : (this.staticPreview ?? this.liveUrl));
	readonly frame = $derived(this.stacked ? this.#onScreen.url : this.#home && this.#asked?.base === this.#home ? pageAddress(this.#home, this.#asked.path) : this.#home);
	readonly sandboxCantStart = $derived(
		!this.sandboxOn &&
			!this.sandboxProbing &&
			!this.sandboxCoolingDown &&
			!this.sandboxAllowanceExceeded &&
			!this.frame &&
			this.project.stack !== 'static' &&
			this.project.status === 'ready',
	);
	readonly stageError = $derived(
		this.sandboxOn
			? (this.runtime?.error ?? null)
			: this.sandboxCoolingDown
				? (this.sandboxUnavailableError ?? this.data.sandboxError ?? m.sandbox_failed_body())
				: this.sandboxCantStart
					? m.sandbox_cant_start_body()
					: null,
	);
	readonly stagePhase = $derived<SandboxPhase>(this.sandboxOn ? this.sandboxPhase : this.sandboxCoolingDown || this.sandboxCantStart ? 'failed' : 'loading');
	readonly stageOn = $derived(this.sandboxOn || this.sandboxProbing || this.sandboxCoolingDown || this.sandboxCantStart);
	readonly creating = $derived(this.runtime instanceof SandboxRuntime && this.runtime.creating);
	/**
	 * Where "Use your device instead" goes, offered when the sandbox is off or can't be used (it
	 * failed or stopped): the workspace again, isolated so WebContainer can run (a full load).
	 */
	readonly deviceLink = $derived(
		!DEVICE_RUNTIME_ON || this.onDevice || Boolean(this.data.phone)
			? null
			: this.sandboxCoolingDown
				? deviceHref(this.projectId)
				: !this.sandboxEffective
					? this.frame
						? null
						: deviceHref(this.projectId)
					: this.sandboxPhase === 'failed' || this.sandboxPhase === 'stopped'
						? deviceHref(this.projectId)
						: null,
	);
	async probeSandbox() {
		if (this.#probing) return this.#probing;
		const id = this.projectId;
		const showLoading = this.sandboxNotice === 'retry';
		const run = (async () => {
			if (showLoading) this.sandboxProbing = true;
			try {
				const response = await fetch(`/projects/${encodeURIComponent(id)}/sandbox/status`).catch(() => null);
				if (id !== this.projectId || !response?.ok) return;
				const status = (await response.json().catch(() => null)) as SandboxStatus | null;
				if (id !== this.projectId || !status) return;
				if (usesSandbox(status)) {
					this.sandboxResolved = true;
					this.sandboxUnavailable = null;
					this.sandboxUnavailableError = null;
				} else if (status.runtime === 'sandbox') {
					this.sandboxResolved = false;
					this.sandboxUnavailable =
						status.unavailable_reason === 'cooling_down' || status.unavailable_reason === 'allowance_exceeded'
							? status.unavailable_reason
							: 'disabled';
					this.sandboxUnavailableError = status.error ?? null;
				} else if (status.runtime === 'browser') {
					this.sandboxResolved = false;
					this.sandboxUnavailable = null;
					this.sandboxUnavailableError = null;
				}
			} finally {
				if (id === this.projectId) this.sandboxProbing = false;
				this.#probing = null;
			}
		})();
		this.#probing = run;
		return run;
	}
	async retrySandbox() {
		if (this.runtime) {
			await this.runtime.retry();
			return;
		}
		const id = this.projectId;
		this.sandboxProbing = true;
		try {
			const response = await fetch(`/projects/${encodeURIComponent(id)}/sandbox/start`, { method: 'POST', body: JSON.stringify({ retry: true }) }).catch(() => null);
			if (id !== this.projectId) return;
			if (response?.ok) {
				this.sandboxResolved = true;
				this.sandboxUnavailable = null;
				this.sandboxUnavailableError = null;
			} else {
				await this.probeSandbox();
			}
		} finally {
			if (id === this.projectId) this.sandboxProbing = false;
		}
	}
	/** Leaving the sandbox for the device stops it, so it doesn't keep running (and billing) beside it; best effort. */
	useDevice = () => {
		if (this.sandboxEffective) void fetch(`/projects/${encodeURIComponent(this.projectId)}/sandbox/stop`, { method: 'POST' }).catch(() => undefined);
	};
	/** Ask Koda to fix: the sandbox's error quoted above the composer, on the chat. */
	askToFix = () => {
		const error = this.runtime?.error || m.sandbox_failed_body();
		this.quote = { file: m.sandbox_quote_file(), range: m.sandbox_quote_range(), snippet: error, text: m.sandbox_fix_text({ error }) };
		this.workspaceView = 'chat';
	}

	// ── Domain ────────────────────────────────────────────────────────────────────────────────
	readonly address = $derived(this.data.address);
	readonly newAddress = $derived(this.address?.base_domain ? m.projects_deploy_new_url({ domain: this.address.base_domain }) : m.projects_deploy_new_url_plain());
	renaming = $state(false);
	name = $state('');
	check = $state<SubdomainCheck>({ state: 'idle' });
	saving = $state(false);
	#checkTimer: ReturnType<typeof setTimeout> | undefined;
	startRenaming = () => {
		this.name = this.address?.subdomain ?? '';
		this.check = { state: 'idle' };
		this.renaming = true;
	}
	checkSoon = (next: string) => {
		clearTimeout(this.#checkTimer);
		const wanted = next.trim().toLowerCase();
		if (!wanted || wanted === this.address?.subdomain) return void (this.check = { state: 'idle' });
		this.check = { state: 'checking' };
		this.#checkTimer = setTimeout(async () => {
			const response = await fetch(`/projects/${this.project.id}/domain/check?name=${encodeURIComponent(wanted)}`).catch(() => null);
			const answer = response ? ((await response.json().catch(() => null)) as { available?: boolean; message?: string; suggestions?: string[]; error?: string } | null) : null;
			if (this.name.trim().toLowerCase() !== wanted) return;
			if (!answer || answer.error !== undefined) this.check = { state: 'taken', message: answer?.error || m.domain_check_failed() };
			else this.check = answer.available ? { state: 'available' } : { state: 'taken', message: answer.message || m.domain_taken(), suggestions: answer.suggestions };
		}, 400);
	}
	saveName = async () => {
		this.saving = true;
		const result = await pageAction(`/projects/${this.project.id}`, 'domain', { name: this.name });
		this.saving = false;
		if (!result.ok) {
			this.check = { state: 'taken', message: result.message || m.action_failed() };
			return;
		}
		this.renaming = false;
		toasts.show({ kind: 'success', title: m.domain_changed() });
		await invalidate('app:workspace-project');
	}

	readonly ownDomains = $derived(this.data.ownDomains ?? []);
	newDomain = $state('');
	domainBusy = $state<string | null>(null);
	domainError = $state<string | null>(null);
	removingDomain = $state<string | null>(null);
	async domainAction(name: 'domainAdd' | 'domainCheck' | 'domainPrimary' | 'domainRemove', hostname: string, done?: string): Promise<boolean> {
		this.domainBusy = `${name}:${hostname}`;
		this.domainError = null;
		const result = await pageAction(`/projects/${this.project.id}`, name, { hostname });
		this.domainBusy = null;
		if (!result.ok) {
			this.domainError = result.message || m.action_failed();
			return false;
		}
		if (done) toasts.show({ kind: 'success', title: done });
		await invalidate('app:workspace-project');
		return true;
	}

	// ── Issues ────────────────────────────────────────────────────────────────────────────────
	/** The board as the server last had it (a move shows at once, then the server's board replaces it). */
	board = $state<BoardColumn[] | null>(null);
	boardFailed = $state(false);
	async loadBoard() {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/issues`).catch(() => null);
		if (!response?.ok) {
			this.boardFailed = !this.board;
			return;
		}
		this.board = ((await response.json()) as IssueBoard).columns;
		this.boardFailed = false;
	}
	async #issueAction(body: Record<string, unknown>): Promise<boolean> {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/issues`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }).catch(() => null);
		if (response?.ok) return true;
		toasts.show({ kind: 'error', title: m.board_err(), ...(response && { detail: (await response.text().catch(() => '')) || undefined }) });
		return false;
	}
	moveIssue = async (number: number, columnId: string, index: number) => {
		const issue = this.board?.flatMap((column) => column.issues).find((one) => one.number === number);
		if (!this.board || !issue) return;
		const before = this.board;
		this.board = moveOnBoard(before, issue, columnId, index);
		if (!(await this.#issueAction({ action: 'move', number, column: columnId, index }))) this.board = before;
		await this.loadBoard();
	};
	retryIssue = async (number: number) => {
		if (await this.#issueAction({ action: 'retry', number })) await this.loadBoard();
	};

	// ── Monitor ───────────────────────────────────────────────────────────────────────────────
	range = $state<MetricsRange>('24h');
	monitoring = $state<Monitoring | null>(null);
	monitorFailed = $state(false);
	async loadMonitoring(asked: MetricsRange) {
		const response = await fetch(`/projects/${this.project.id}/monitor?range=${asked}`).catch(() => null);
		if (asked !== this.range) return;
		this.monitorFailed = !response?.ok;
		this.monitoring = response?.ok ? ((await response.json()) as Monitoring) : null;
	}
	readonly stats = $derived(this.monitoring?.metrics ? monitorStats(this.monitoring.metrics) : null);
	/** A site is watched by its visits; an app leads with its requests and errors. */
	readonly site = $derived(this.project.stack === 'static');
	readonly traffic = $derived(this.monitoring?.metrics ? trafficBars(this.monitoring.metrics.buckets, this.time.timeZone, this.site ? 'visitors' : 'requests') : null);
	readonly resources = $derived(this.monitoring?.usage ? resourceRows(this.monitoring.usage) : null);
	readonly siteNumbers = $derived(this.monitoring?.metrics ? siteStats(this.monitoring.metrics, this.now) : null);
	readonly sources = $derived(sourceRows(this.monitoring?.metrics?.sources));
	readonly analytics = $derived(this.monitoring?.metrics ? analyticsSummary(this.monitoring.metrics) : null);
	readonly topPages = $derived(topPageRows(this.monitoring?.metrics?.top_pages));
	readonly clientErrors = $derived(clientErrorRows(this.monitoring?.metrics?.client_errors));

	// ── SEO & share preview ───────────────────────────────────────────────────────────────────
	seoTitle = $state('');
	seoDescription = $state('');
	seoOgTitle = $state('');
	seoOgDescription = $state('');
	seoOgImageUrl = $state('');
	seoTwitterCard = $state<'summary_large_image' | 'summary'>('summary_large_image');
	brandingFaviconUrl = $state('');
	brandingTheme = $state<'system' | 'light' | 'dark'>('system');
	brandingAccent = $state('#10b981');
	brandingShowBadge = $state(true);
	brandingCanHideBadge = $state(true);
	brandingPlanName = $state('Pro');
	brandingLoading = $state(false);
	brandingFailed = $state(false);
	brandingSaving = $state(false);
	brandingIconUploading = $state(false);
	seoSaving = $state(false);
	seoUploading = $state(false);
	#savedSeo: { projectId: string; fields: ReturnType<typeof seoFields> } | null = null;
	syncSeoFromProject() {
		const projectId = this.project.id;
		const fields = seoFields(this.project.seo);
		const before = this.#savedSeo?.projectId === projectId ? this.#savedSeo.fields : null;
		this.#savedSeo = { projectId, fields };
		const changed = Object.entries(fields).filter(([field, value]) => before?.[field as keyof typeof fields] !== value);
		Object.assign(this, Object.fromEntries(changed));
	}
	loadBranding = async () => {
		this.brandingLoading = true;
		this.brandingFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/branding`).catch(() => null);
		this.brandingLoading = false;
		if (!response?.ok) {
			this.brandingFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as import('$lib/adapters/api').ProjectBrandingResponse | null;
		if (!body || !('twitter_card' in body)) {
			this.brandingFailed = true;
			return;
		}
		this.takeBranding(body);
	};
	takeBranding(saved: import('$lib/adapters/api').ProjectBrandingResponse) {
		this.seoTitle = saved.title ?? '';
		this.seoDescription = saved.description ?? '';
		this.seoOgTitle = saved.og_title ?? '';
		this.seoOgDescription = saved.og_description ?? '';
		this.seoOgImageUrl = saved.og_image_url ?? '';
		this.seoTwitterCard = saved.twitter_card === 'summary' ? 'summary' : 'summary_large_image';
		this.brandingFaviconUrl = saved.favicon_url ?? '';
		this.brandingTheme = saved.branding_theme === 'light' || saved.branding_theme === 'dark' ? saved.branding_theme : 'system';
		this.brandingAccent = saved.branding_accent ?? '#10b981';
		this.brandingShowBadge = saved.show_nomi_badge ?? true;
		this.brandingCanHideBadge = saved.can_hide_badge;
		this.brandingPlanName = saved.plan_name || 'Free';
	}
	saveBranding = async (input: import('$lib/adapters/api').ProjectSeoInput) => {
		if (this.brandingSaving) return;
		this.brandingSaving = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/branding`, {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		this.brandingSaving = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.branding_save_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return;
		}
		const body = (await response.json().catch(() => null)) as import('$lib/adapters/api').ProjectBrandingResponse | null;
		if (body && 'twitter_card' in body) this.takeBranding(body);
		toasts.show({ kind: 'success', title: m.branding_saved() });
		await invalidate('app:workspace-project');
	};
	uploadBrandingIcon = async (file: File) => {
		if (this.brandingIconUploading) return;
		this.brandingIconUploading = true;
		const send = () =>
			fetch(`/projects/${encodeURIComponent(this.project.id)}/branding/icon`, {
				method: 'POST',
				headers: { 'content-type': file.type || 'application/octet-stream' },
				body: file,
			}).catch(() => null);
		let response = await send();
		if (response?.status === 401) {
			await invalidate('app:workspace-project');
			response = await send();
		}
		this.brandingIconUploading = false;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.branding_tab_icon_failed() });
			return;
		}
		const body = (await response.json().catch(() => null)) as { favicon_url?: string } | null;
		if (body?.favicon_url) this.brandingFaviconUrl = body.favicon_url;
		toasts.show({ kind: 'success', title: m.branding_tab_icon_saved() });
		await invalidate('app:workspace-project');
	};
	removeBrandingIcon = async () => {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/branding/icon`, { method: 'DELETE' }).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.branding_tab_icon_failed() });
			return;
		}
		this.brandingFaviconUrl = '';
		toasts.show({ kind: 'success', title: m.branding_tab_icon_removed() });
		await invalidate('app:workspace-project');
	};
	readonly canEditSeo = $derived((this.deploy?.role ?? null) !== 'viewer');
	readonly sharePreview = $derived({
		title: this.seoOgTitle.trim() || this.seoTitle.trim() || this.project.name,
		...(this.seoOgDescription.trim() || this.seoDescription.trim() || this.project.description
			? { description: this.seoOgDescription.trim() || this.seoDescription.trim() || this.project.description || undefined }
			: {}),
		...(this.seoOgImageUrl.trim() ? { image: this.seoOgImageUrl.trim() } : {}),
	});
	saveSeo = async (seo: import('$lib/adapters/api').ProjectSeoInput) => {
		if (this.seoSaving) return;
		this.seoSaving = true;
		const result = await pageAction(`/projects/${this.project.id}`, 'seo', {
			title: seo.title ?? '',
			description: seo.description ?? '',
			og_title: seo.og_title ?? '',
			og_description: seo.og_description ?? '',
			og_image_url: seo.og_image_url ?? '',
			twitter_card: seo.twitter_card ?? 'summary_large_image',
		});
		this.seoSaving = false;
		if (!result.ok) {
			if (result.message) toasts.show({ kind: 'error', title: m.seo_save_failed(), detail: result.message });
			return;
		}
		toasts.show({ kind: 'success', title: m.seo_saved() });
		await invalidate('app:workspace-project');
	};
	uploadSeoBanner = async (file: File) => {
		if (this.seoUploading) return;
		this.seoUploading = true;
		const send = () =>
			fetch(`/projects/${this.project.id}/seo/banner`, {
				method: 'POST',
				headers: { 'content-type': file.type || 'application/octet-stream' },
				body: file,
			}).catch(() => null);
		let response = await send();
		if (response?.status === 401) {
			await invalidate('app:workspace-project');
			response = await send();
		}
		this.seoUploading = false;
		if (!response?.ok) {
			const detail = response ? (await response.text().catch(() => '')).trim().slice(0, 200) : '';
			toasts.show({ kind: 'error', title: m.seo_banner_failed(), ...(detail ? { detail } : {}) });
			return;
		}
		const body = (await response.json().catch(() => null)) as { og_image_url?: string } | null;
		if (body?.og_image_url) this.seoOgImageUrl = body.og_image_url;
		toasts.show({ kind: 'success', title: m.seo_banner_saved() });
		await invalidate('app:workspace-project');
	};
	removeSeoBanner = async () => {
		const response = await fetch(`/projects/${this.project.id}/seo/banner`, { method: 'DELETE' }).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.seo_banner_failed() });
			return;
		}
		this.seoOgImageUrl = '';
		toasts.show({ kind: 'success', title: m.seo_banner_removed() });
		await invalidate('app:workspace-project');
	};

	// ── Tokens & cost ─────────────────────────────────────────────────────────────────────────
	usageMonth = $state<string | null>(null);
	usage = $state<ProjectUsage | null>(null);
	usageFailed = $state(false);
	usageLoading = $state(false);
	async loadUsage(asked: string | null) {
		this.usageMonth = asked;
		this.usageLoading = true;
		this.usageFailed = false;
		const response = await fetch(`/projects/${this.project.id}/usage${asked ? `?month=${asked}` : ''}`).catch(() => null);
		// A slow answer for a month the person already left is dropped.
		if (asked !== this.usageMonth) return;
		const next = response?.ok ? ((await response.json().catch(() => null)) as ProjectUsage | null) : null;
		if (asked !== this.usageMonth) return;
		this.usageLoading = false;
		if (next) this.usage = next;
		else this.usageFailed = true;
	}
	readonly usageShown = $derived(this.usage ? usageView(this.usage, getLocale()) : null);

	// ── Database ──────────────────────────────────────────────────────────────────────────────
	dbSource = $state<'development' | 'production'>('development');
	dbSection = $state<DatabaseSection>('tables');
	dbTable = $state<string | null>(null);
	database = $state<DatabaseView | null>(null);
	dbLoading = $state(false);
	relay = $state<RelayView | null>(null);
	relayLoading = $state(false);
	relayRetrying = $state(false);
	dbAutoconfiguring = $state(false);
	querySql = $state('');
	queryRunning = $state(false);
	queryResult = $state<QueryResult | null>(null);
	queryError = $state<string | null>(null);
	async loadDatabase(source: 'development' | 'production', table: string | null) {
		this.dbLoading = true;
		this.relayLoading = true;
		const query = new URLSearchParams({ source, ...(table && { table }) });
		const [dbResp, relayResp] = await Promise.all([
			fetch(`/projects/${this.project.id}/database?${query}`).catch(() => null),
			fetch(`/projects/${this.project.id}/database/relay?source=${source}`).catch(() => null),
		]);
		this.dbLoading = false;
		this.relayLoading = false;
		this.database = dbResp ? ((await dbResp.json().catch(() => ({ error: '', status: 503 }))) as DatabaseView) : { error: '', status: 503 };
		this.relay = relayResp ? ((await relayResp.json().catch(() => ({ error: '', status: 503 }))) as RelayView) : { error: '', status: 503 };
	}
	refreshDatabase = async () => {
		await this.loadDatabase(this.dbSource, this.dbTable);
	};
	setDatabaseSource = (source: 'development' | 'production') => {
		if (this.dbSource === source) return;
		this.dbSource = source;
		this.dbTable = null;
		this.editingRows = false;
		this.queryResult = null;
		this.queryError = null;
	};
	selectDatabaseTable = (schemaTable: string) => {
		this.dbTable = schemaTable;
		this.editingRows = false;
	};
	retryRelay = async () => {
		this.relayRetrying = true;
		const response = await fetch(`/projects/${this.project.id}/database/relay?source=${this.dbSource}`, { method: 'POST' }).catch(() => null);
		this.relayRetrying = false;
		if (!response?.ok) {
			const body = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.database_failed_title(), detail: body?.error || undefined });
			return;
		}
		await this.loadDatabase(this.dbSource, this.dbTable);
	};
	autoconfigDevDatabase = async () => {
		if (this.dbAutoconfiguring) return;
		this.dbAutoconfiguring = true;
		const response = await fetch(`/projects/${this.project.id}/database/autoconfig`, { method: 'POST' }).catch(() => null);
		this.dbAutoconfiguring = false;
		if (!response?.ok) {
			const body = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.database_autoconfig_failed(), detail: body?.error || undefined });
			return;
		}
		toasts.show({ kind: 'success', title: m.database_autoconfig_success() });
		await this.loadDatabase('development', this.dbTable);
	};
	runQuery = async (overrideSql?: string) => {
		const sql = (overrideSql ?? this.querySql).trim();
		if (!sql || this.queryRunning) return;
		if (overrideSql !== undefined) this.querySql = overrideSql;
		this.queryRunning = true;
		this.queryError = null;
		const response = await fetch(`/projects/${this.project.id}/database/query`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ sql, source: this.dbSource }),
		}).catch(() => null);
		this.queryRunning = false;
		if (!response) {
			this.queryError = m.database_failed_body();
			this.queryResult = null;
			return;
		}
		const body = (await response.json().catch(() => null)) as (QueryResult & { error?: string }) | null;
		if (!response.ok || !body || 'error' in body) {
			this.queryError = body?.error || m.database_failed_body();
			this.queryResult = null;
			return;
		}
		this.queryResult = body;
		if (body.rows_affected !== null) void this.loadDatabase(this.dbSource, this.dbTable);
	};
	openTableInQuery = (tableName: string) => {
		const quoted = `"${tableName.replace(/"/g, '""')}"`;
		this.dbSection = 'query';
		void this.runQuery(`SELECT * FROM ${quoted} LIMIT 100`);
	};
	/** Databases live where apps are published: without it there's nothing to read. */
	readonly canRead = $derived(this.deploy?.available !== false);
	editingRows = $state(false);
	readonly browsed = $derived(this.database && !('error' in this.database) && this.database.rows && this.database.table ? { table: this.database.table, rows: this.database.rows } : null);
	readonly dbKey = $derived(this.browsed?.table.primary_key?.length ? this.browsed.table.primary_key : null);
	saveCell = async (row: number, column: number, value: string): Promise<boolean> => {
		if (!this.browsed || !this.dbKey) return false;
		const { table, rows: shown } = this.browsed;
		const raw = shown.rows[row];
		const key = Object.fromEntries(this.dbKey.map((name) => [name, raw[shown.columns.indexOf(name)]]));
		const response = await fetch(`/projects/${this.project.id}/database/rows`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ source: this.dbSource, schema: table.schema, table: table.name, key, changes: { [shown.columns[column]]: value } }),
		}).catch(() => null);
		const body = response ? ((await response.json().catch(() => null)) as { row?: Record<string, unknown>; error?: string } | null) : null;
		if (!response?.ok || !body?.row) {
			toasts.show({ kind: 'error', title: m.database_edit_failed(), detail: body?.error || undefined });
			return false;
		}
		const kept = body.row;
		shown.rows[row] = shown.columns.map((name, at) => (name in kept ? kept[name] : raw[at]));
		toasts.show({ kind: 'success', title: m.database_saved() });
		return true;
	};

	// ── Settings: transfer, take down, delete, rename ─────────────────────────────────────────
	dialog = $state<'transfer' | 'takedown' | 'delete' | 'rename' | null>(null);
	targets = $state<TransferTarget[]>([]);
	targetQuery = $state('');
	target = $state<string | null>(null);
	confirmName = $state('');
	renameName = $state('');
	projectRenaming = $state(false);
	acting = $state(false);
	actError = $state<string>();
	openDialog(which: 'transfer' | 'takedown' | 'delete' | 'rename') {
		if (which !== 'rename' && !this.projectAdmin) return;
		this.confirmName = '';
		this.renameName = this.project.name;
		this.actError = undefined;
		this.target = null;
		this.dialog = which;
		if (which === 'transfer') void this.findTargets('');
	}
	findTimer: ReturnType<typeof setTimeout> | undefined;
	async findTargets(query: string) {
		const response = await fetch(`/projects/${this.project.id}/transfer?q=${encodeURIComponent(query)}`).catch(() => null);
		this.targets = response?.ok ? ((await response.json()) as TransferTarget[]) : [];
	}
	async act(name: 'transfer' | 'takedown' | 'delete' | 'rename', fields: Record<string, string>) {
		this.acting = true;
		this.actError = undefined;
		const result = await pageAction(`/projects/${this.project.id}`, name, fields);
		this.acting = false;
		if (!result.ok) return void (this.actError = result.message || m.action_failed());
		if (name === 'rename') {
			this.dialog = null;
			this.project.name = fields.name;
			toasts.show({ kind: 'success', title: m.projects_renamed({ name: fields.name }) });
			await invalidate('app:workspace-project');
		} else if (name === 'takedown') {
			this.dialog = null;
			toasts.show({ kind: 'success', title: m.takedown_done({ name: this.project.name }) });
			await invalidate('app:workspace-project');
			await this.refresh();
		}
	}
	async renameFromBar(nextName: string) {
		const wanted = nextName.trim();
		if (!wanted || wanted === this.project.name) return;
		const result = await pageAction(`/projects/${this.project.id}`, 'rename', { name: wanted });
		if (!result.ok) {
			toasts.show({ kind: 'error', title: result.message || m.action_failed() });
			return;
		}
		this.project.name = wanted;
		toasts.show({ kind: 'success', title: m.projects_renamed({ name: wanted }) });
		await invalidate('app:workspace-project');
	}

	// ── People and Environment ────────────────────────────────────────────────────────────────
	readonly people = $derived(this.data.people);
	readonly secrets = $derived(this.data.secrets);
	readonly projectAdmin = $derived(this.people?.my_role === 'admin');
	readonly roles = $derived([
		{ value: 'admin', label: m.people_role_admin() },
		{ value: 'member', label: m.people_role_member() },
		{ value: 'viewer', label: m.people_role_viewer() },
	]);
	inviteEmail = $state('');
	inviteRole = $state<'build' | 'prompt' | 'view'>('build');
	peopleError = $state<string>();
	busyPeople = $state(false);
	/** The last invite sent: the phone shows its link to copy (Invite & build together, step 3). */
	invited = $state<InviteSent | null>(null);
	async peopleAct(name: 'invite' | 'role' | 'remove' | 'access', fields: Record<string, string>, done: string): Promise<boolean> {
		this.busyPeople = true;
		this.peopleError = undefined;
		const result = await pageAction(`/projects/${this.project.id}`, name, fields);
		this.busyPeople = false;
		if (!result.ok) {
			if (name === 'invite') this.peopleError = result.message || m.action_failed();
			else if (result.message) toasts.show({ kind: 'error', title: m.action_failed(), detail: result.message });
			return false;
		}
		if (name === 'invite') {
			const sent = result.data as { invited?: string; added?: boolean; path?: string | null; expires_at?: string | null };
			this.invited = { email: sent.invited ?? this.inviteEmail.trim(), added: sent.added ?? false, path: sent.path ?? null, expiresAt: sent.expires_at ?? null };
			this.inviteEmail = '';
		}
		toasts.show({ kind: 'success', title: done });
		await invalidate('app:workspace-project');
		return true;
	}
	envName = $state('');
	envValue = $state('');
	envError = $state<{ field?: string; message: string }>();
	savingEnv = $state(false);
	saveSecret = async (): Promise<boolean> => {
		this.savingEnv = true;
		this.envError = undefined;
		const result = await pageAction(`/projects/${this.project.id}`, 'secret', { name: this.envName, value: this.envValue });
		this.savingEnv = false;
		if (!result.ok) {
			this.envError = { field: result.field, message: result.message || m.action_failed() };
			return false;
		}
		toasts.show({ kind: 'success', title: m.env_saved({ name: this.envName.trim().toUpperCase() }) });
		this.envName = '';
		this.envValue = '';
		await invalidate('app:workspace-project');
		return true;
	}
	async removeSecret(name: string) {
		const result = await pageAction(`/projects/${this.project.id}`, 'unsecret', { name });
		if (!result.ok) return void (result.message && toasts.show({ kind: 'error', title: m.action_failed(), detail: result.message }));
		toasts.show({ kind: 'success', title: m.env_removed({ name }) });
		await invalidate('app:workspace-project');
	}

	// ── Share and Export ──────────────────────────────────────────────────────────────────────
	sharing = $state(false);
	showcased = $state(false);
	async setShown(next: boolean) {
		const before = this.showcased;
		this.showcased = next;
		const result = await pageAction(`/projects/${this.project.id}`, 'showcase', { showcase: String(next) });
		if (!result.ok) {
			this.showcased = before;
			if (result.message) toasts.show({ kind: 'error', title: m.action_failed(), detail: result.message });
		}
	}
	exporting = $state(false);
	summary = $state<ExportSummary | null>(null);
	openExport = async () => {
		this.exporting = true;
		const response = await fetch(`/projects/${this.project.id}/export/summary`).catch(() => null);
		this.summary = response?.ok ? ((await response.json()) as ExportSummary) : null;
	}
	pushing = $state(false);
	repo = $state('');
	createRepo = $state(true);
	privateRepo = $state(true);
	pushError = $state<string>();
	sendingPush = $state(false);
	push = async () => {
		this.sendingPush = true;
		this.pushError = undefined;
		const result = await pageAction(`/projects/${this.project.id}`, 'github', { repo: this.repo, create: String(this.createRepo), private: String(this.privateRepo) });
		this.sendingPush = false;
		if (!result.ok) return void (this.pushError = result.message || m.action_failed());
		this.pushing = false;
		toasts.show({ kind: 'success', title: m.github_pushed({ repo: this.repo.trim() }) });
	}

	view = $state<PaneView>('preview');
	device = $state<'desktop' | 'phone'>('desktop');
	reloads = $state(0);
	sheet = $state<ToolSheet | null>(null);
	/** A `?open=` the workspace was opened with; the layout on show acts on it once. */
	opened = $state<OpenRequest | null>(null);

	// ── Code ──────────────────────────────────────────────────────────────────────────────────
	workspaceView = $state<'chat' | 'pane'>('chat');
	codePath = $state<string | null>(null);
	codeText = $state<string | null>(null);
	/** The file's lines once coloured; null until then, while the code view shows them plain. */
	codeLines = $state<CodeLine[] | null>(null);
	codeBinary = $state(false);
	codeSaving = $state(false);
	quote = $state<ReturnType<typeof quoteLines> | null>(null);
	readonly canEditCode = $derived(this.people ? this.people.my_role !== 'viewer' : true);
	readonly tree = $derived(fileTree(this.project.files, this.codePath));
	/** The phone's Code screen is open on a file (the desktop's Code view reads `view`). */
	phoneFile = $state(false);
	readonly codeOpen = $derived(this.view === 'code' || this.phoneFile);
	openFile = (path: string) => {
		// The file already open stays as it's read (clearing it would wait on a read that never comes).
		if (path === this.codePath) return;
		this.codeText = null;
		this.codeLines = null;
		this.codePath = path;
	};
	async readFile(path: string) {
		const response = await fetch(`/projects/${this.project.id}/file?path=${encodeURIComponent(path)}&plain=1`).catch(() => null);
		const file = response?.ok ? ((await response.json()) as { content?: string; binary: boolean }) : null;
		if (path !== this.codePath) return;
		this.codeBinary = file?.binary ?? false;
		this.codeText = file && !file.binary ? (file.content ?? '') : null;
		this.codeLines = null;
		await this.#colour(path);
	}
	async #colour(path: string) {
		const text = this.codeText;
		if (!text) return;
		const lines = await colourFile(text, path);
		if (path === this.codePath && text === this.codeText) this.codeLines = lines;
	}
	saveFile = async (path: string, content: string): Promise<boolean> => {
		this.codeSaving = true;
		try {
			const response = await fetch(`/projects/${this.project.id}/file`, {
				method: 'PUT',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ path, content, plain: true })
			}).catch(() => null);
			if (!response?.ok) return false;
			if (this.codePath === path) {
				this.codeText = content;
				this.codeBinary = false;
				this.codeLines = null;
				void this.#colour(path);
			}
			await invalidate('app:workspace-project');
			return true;
		} finally {
			this.codeSaving = false;
		}
	};
	createFile = async (path: string): Promise<boolean> => {
		const ok = await this.saveFile(path, '');
		if (ok) {
			this.codePath = path;
			this.codeText = '';
			this.codeBinary = false;
			this.codeLines = [];
		}
		return ok;
	};
	deleteFile = async (path: string): Promise<boolean> => {
		const response = await fetch(`/projects/${this.project.id}/file?path=${encodeURIComponent(path)}`, {
			method: 'DELETE'
		}).catch(() => null);
		if (!response?.ok) return false;
		await invalidate('app:workspace-project');
		if (this.codePath === path) {
			const remaining = this.project.files.filter((f) => f.path !== path);
			const next = firstFile(remaining);
			this.codePath = next;
			this.codeText = null;
			this.codeLines = null;
			this.codeBinary = false;
		}
		return true;
	};
	importFiles = async (fileList: FileList, folder: string): Promise<{ ok: boolean; imported?: number; error?: string }> => {
		const list = Array.from(fileList);
		if (list.length === 1 && list[0].name.toLowerCase().endsWith('.zip')) {
			const buffer = await list[0].arrayBuffer();
			const response = await fetch(`/projects/${this.project.id}/import`, {
				method: 'POST',
				headers: { 'content-type': 'application/zip' },
				body: buffer
			}).catch(() => null);
			const data = (await response?.json().catch(() => null)) as { imported?: number; error?: string } | null;
			if (!response?.ok) return { ok: false, error: data?.error };
			await invalidate('app:workspace-project');
			if (!this.codePath) this.codePath = firstFile(this.project.files);
			return { ok: true, imported: data?.imported ?? 1 };
		}
		const prefix = folder.replace(/^\/+|\/+$/g, '');
		const payload: { path: string; content: string; encoding?: 'base64' }[] = [];
		for (const file of list) {
			const rel = (file.webkitRelativePath || file.name).replace(/^\/+/, '');
			const target = prefix ? `${prefix}/${rel}` : rel;
			const bytes = new Uint8Array(await file.arrayBuffer());
			const isBinary = bytes.includes(0);
			if (isBinary) {
				let binaryStr = '';
				for (let i = 0; i < bytes.length; i++) binaryStr += String.fromCharCode(bytes[i]);
				payload.push({ path: target, content: btoa(binaryStr), encoding: 'base64' });
			} else {
				payload.push({ path: target, content: new TextDecoder().decode(bytes) });
			}
		}
		const response = await fetch(`/projects/${this.project.id}/import`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ mode: 'files', files: payload, finish: true })
		}).catch(() => null);
		const data = (await response?.json().catch(() => null)) as { imported?: number; error?: string } | null;
		if (!response?.ok) return { ok: false, error: data?.error };
		await invalidate('app:workspace-project');
		if (payload[0]) this.openFile(payload[0].path);
		return { ok: true, imported: data?.imported ?? payload.length };
	};
	importFromUrl = async (url: string, path: string): Promise<{ ok: boolean; imported?: number; error?: string }> => {
		const response = await fetch(`/projects/${this.project.id}/import`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ mode: 'url', url, path })
		}).catch(() => null);
		const data = (await response?.json().catch(() => null)) as { imported?: number; error?: string } | null;
		if (!response?.ok) return { ok: false, error: data?.error };
		await invalidate('app:workspace-project');
		if (!this.codePath) this.codePath = firstFile(this.project.files);
		return { ok: true, imported: data?.imported ?? 1 };
	};
	importFromGit = async (repo: string, ref: string): Promise<{ ok: boolean; imported?: number; error?: string }> => {
		const response = await fetch(`/projects/${this.project.id}/import`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ mode: 'github', repo, ref })
		}).catch(() => null);
		const data = (await response?.json().catch(() => null)) as { imported?: number; error?: string } | null;
		if (!response?.ok) return { ok: false, error: data?.error };
		await invalidate('app:workspace-project');
		if (!this.codePath) this.codePath = firstFile(this.project.files);
		return { ok: true, imported: data?.imported ?? 1 };
	};
	/** A whole file quoted above the composer (its own Ask, or dropped on the chat from the tree), on the chat. */
	quoteFile = (path: string) => {
		this.quote = { file: path, range: m.code_whole_file(), snippet: '', text: m.code_about_file({ file: path }) };
		this.workspaceView = 'chat';
	};
	askAbout = (from: number, to: number) => {
		if (!this.codePath || this.codeText === null) return;
		this.quote = quoteLines(this.codePath, this.codeText.split('\n'), from, to);
		this.workspaceView = 'chat';
	};
	askAboutFile = () => {
		if (!this.codePath) return;
		this.quote = { file: this.codePath, range: m.code_whole_file(), snippet: '', text: m.code_about_file({ file: this.codePath }) };
		this.workspaceView = 'chat';
	};


	// ── Building together ─────────────────────────────────────────────────────────────────────
	live = $state<ProjectLive | null>(null);
	readonly where = $derived({ preview: m.workspace_preview(), design: m.workspace_design(), code: m.workspace_code(), terminal: m.workspace_terminal() });
	/** Sora's design pane shows once the project has previews or directions to look at. */
	readonly hasDesign = $derived(Boolean((this.data.design?.previews?.length ?? 0) > 0 || (this.data.design?.directions?.directions?.length ?? 0) > 0));
	/** Live Sora canvas activity derived from the chat's existing realtime stream (zero extra sockets). */
	soraTracker = $state(createSoraTracker());
	readonly soraActivity = $derived<SoraCanvasActivity | null>(this.soraTracker.state.active ? this.soraTracker.state : null);
	handleChatEvent = (event: ChatEvent) => {
		const wasActive = this.soraTracker.state.active;
		const next = applyChatEventToSora(this.soraTracker, event);
		this.soraTracker = next;
		// Seamlessly open the Design tab when Sora starts creating a design on the project.
		if (!wasActive && next.state.active && this.view === 'preview') {
			this.view = 'design';
		}
		if (next.shouldRefresh) {
			if (!this.hasDesign && this.view === 'preview') {
				this.view = 'design';
			}
			void invalidate('app:workspace-project');
		} else if (event.kind === 'ChatSettled') {
			void invalidate('app:workspace-project');
			if (this.sandboxPhase === 'stopped' || this.sandboxPhase === 'failed') void this.runtime?.retry();
		}
	};
	handleChatResumed = () => {
		this.soraTracker = createSoraTracker();
		void invalidate('app:workspace-project');
	};
	readonly buildingOrPublished = $derived(Boolean(this.liveUrl || (this.deploy?.publishes && this.deploy.publishes.length > 0) || this.project.status === 'building' || this.sandboxPhase === 'running'));
	readonly paneViews = $derived<PaneView[]>(['preview', 'code', 'design', ...(this.sandboxOn ? (['terminal'] as const) : [])]);
	readonly myName = $derived(this.data.person?.name ?? '');
	/** Faces are told apart by their initials: yours and everyone else's, made distinct together. */
	readonly faces = $derived(distinctInitials([this.myName, ...(this.live?.people ?? []).map((person) => person.name)]));
	/** A teammate's colour comes from their name, as in the chat. */
	readonly peers = $derived((this.live?.people ?? []).map((person, index) => ({ ...person, initials: this.faces[index + 1], peer: peerFor(person.name) })));
	following = $state<string | null>(null);
	readonly followed = $derived(this.peers.find((person) => person.user_id === this.following) ?? null);
	readonly followedFocus = $derived(this.following && this.live ? (this.live.focuses[this.following] ?? null) : null);
	readonly followedView = $derived(this.followed ? ((this.followed.view ?? this.followedFocus?.view ?? 'preview') as PaneView) : null);
	readonly followedPath = $derived(this.followed?.path ?? (this.followedFocus?.view === 'code' ? (this.followedFocus.path ?? null) : null));
	readonly followedDesignFocus = $derived(
		this.followed && this.view === 'design' && this.followedFocus?.view === 'design'
			? {
					panX: this.followedFocus.pan_x,
					panY: this.followedFocus.pan_y,
					zoom: this.followedFocus.zoom,
					wx: this.followedFocus.wx,
					wy: this.followedFocus.wy,
				}
			: null,
	);
	readonly followedCodeLine = $derived(
		this.followed && this.view === 'code' && this.followedFocus?.view === 'code' && (!this.followedFocus.path || this.followedFocus.path === this.codePath)
			? (this.followedFocus.line ?? null)
			: null,
	);
	readonly followedPreviewFocus = $derived(
		this.followed && this.view === 'preview' && this.followedFocus?.view === 'preview' ? this.followedFocus : null,
	);
	codeLine = $state(1);
	designFocus: { panX: number; panY: number; zoom: number; wx?: number; wy?: number } | null = null;
	previewFocus = $state<{ scrollX: number; scrollY: number; path: string; rx?: number; ry?: number }>({ scrollX: 0, scrollY: 0, path: '/' });
	publishFocus = (immediate = false) => {
		if (!this.live) return;
		if (this.view === 'design') {
			this.live.sendFocus(
				{
					view: 'design',
					pan_x: this.designFocus?.panX,
					pan_y: this.designFocus?.panY,
					zoom: this.designFocus?.zoom,
					wx: this.designFocus?.wx,
					wy: this.designFocus?.wy,
				},
				immediate,
			);
			return;
		}
		if (this.view === 'code') {
			this.live.sendFocus({ view: 'code', path: this.codePath ?? undefined, line: this.codeLine }, immediate);
			return;
		}
		if (this.view === 'preview') {
			if (this.device === 'desktop') {
				this.live.sendFocus(
					{
						view: 'preview',
						device: 'desktop',
						scroll_x: this.previewFocus.scrollX,
						scroll_y: this.previewFocus.scrollY,
						preview_path: this.previewFocus.path,
						rx: this.previewFocus.rx,
						ry: this.previewFocus.ry,
						part: this.canvas.mine ?? undefined,
					},
					immediate,
				);
			} else {
				this.live.sendFocus(
					{
						view: 'preview',
						device: 'phone',
						scroll_x: this.previewFocus.scrollX,
						scroll_y: this.previewFocus.scrollY,
						preview_path: this.previewFocus.path,
						part: this.canvas.mine ?? undefined,
					},
					immediate,
				);
			}
		}
	};
	readonly peersOnParts = $derived.by<PeerOnPart[]>(() =>
		this.peers.flatMap(({ user_id, name, peer }) => {
			const focus = this.live?.focuses[user_id];
			if (focus?.view !== 'preview' || !focus.part || pagePath(focus.preview_path ?? '/') !== this.currentPreviewPath) return [];
			return [{ id: user_id, name, tone: PEER_TONES[peer], ...$state.snapshot(focus.part) }];
		}),
	);
	reportDesignFocus = (focus: { panX: number; panY: number; zoom: number; wx?: number; wy?: number }) => {
		this.designFocus = focus;
		if (this.view === 'design') this.publishFocus(false);
	};
	reportCodeLine = (line: number) => {
		if (!Number.isFinite(line) || line < 1) return;
		this.codeLine = Math.round(line);
		if (this.view === 'code') this.publishFocus(false);
	};
	reportPreviewMessage = (raw: unknown) => {
		if (!raw || typeof raw !== 'object') return;
		if (this.canvas.hear(raw)) return;
		const pin = readPin(raw);
		if (pin) return this.placePin(pin);
		const msg = raw as { type?: unknown; scrollX?: unknown; scrollY?: unknown; path?: unknown; rx?: unknown; ry?: unknown; force?: unknown };
		if (msg.type !== 'nomi:preview-state' || this.#backToPlace(msg.path)) return;
		const scrollX = typeof msg.scrollX === 'number' && Number.isFinite(msg.scrollX) ? Math.max(0, msg.scrollX) : this.previewFocus.scrollX;
		const scrollY = typeof msg.scrollY === 'number' && Number.isFinite(msg.scrollY) ? Math.max(0, msg.scrollY) : this.previewFocus.scrollY;
		const path = typeof msg.path === 'string' && msg.path ? msg.path.slice(0, 300) : this.previewFocus.path;
		const rx = typeof msg.rx === 'number' && Number.isFinite(msg.rx) ? Math.min(1, Math.max(0, msg.rx)) : this.previewFocus.rx;
		const ry = typeof msg.ry === 'number' && Number.isFinite(msg.ry) ? Math.min(1, Math.max(0, msg.ry)) : this.previewFocus.ry;
		this.previewFocus = { scrollX, scrollY, path, rx, ry };
		if (this.view === 'preview') {
			this.publishFocus(Boolean(msg.force));
			if (this.device === 'desktop' && typeof rx === 'number' && typeof ry === 'number') {
				this.live?.point('preview', rx, ry);
			}
		}
	};

	previewFrame = $state.raw<HTMLIFrameElement | null>(null);
	readonly canvas = new Canvas(
		(message) => this.previewFrame?.contentWindow?.postMessage(message, '*'),
		() => this.canvasTools,
		{ ...editingApi(() => this.projectId, (listener) => this.live?.onPictureChange(listener) ?? (() => {})), saved: (saved) => this.#onEditsSaved(saved) },
	);
	#returnTo: { scrollX: number; scrollY: number; path: string; tries: number } | null = null;
	frameLoading = () => {
		if (this.canvas.mode === 'edit') this.#returnTo ??= { ...this.previewFocus, tries: 3 };
		this.canvas.loading();
	};
	frameSwapped = () => {
		this.canvas.loading();
		this.canvas.hear({ type: 'nomi:canvas-ready' });
	};
	#backToPlace(path: unknown): boolean {
		const back = this.#returnTo;
		if (!back) return false;
		back.tries -= 1;
		if (path === back.path || back.tries === 0) this.#returnTo = null;
		this.previewFrame?.contentWindow?.postMessage({ type: 'nomi:preview-sync', scrollX: back.scrollX, scrollY: back.scrollY, path: back.path }, '*');
		return true;
	}
	#onEditsSaved = ({ version, before }: { version: number | null; before: number | null }) => {
		if (version !== null) void invalidate('app:workspace-project');
		toasts.show({ kind: 'success', title: m.canvas_saved(), ...(before !== null && { action: { label: m.canvas_restore(), onclick: () => void this.restoreBefore(before) } }) });
	};
	restoreBefore = async (before: number) => {
		const answer = await this.goBack(before);
		if (answer === 'building') toasts.show({ kind: 'info', title: m.undo_busy() });
		else if (answer !== 'done') toasts.show({ kind: 'error', title: answer === 'no_files' ? m.undo_no_files() : m.canvas_restore_failed() });
	};
	goBack = async (version: number): Promise<Restored> => {
		const answer = await goBackTo(this.projectId, version);
		if (answer !== 'done') return answer;
		await invalidate('app:workspace-project');
		toasts.show({ kind: 'success', title: m.canvas_restored() });
		return answer;
	};
	tryLink = $state.raw<Sharing | null>(null);
	sharingToTry = $state(false);
	readonly canShare = $derived(Boolean(this.liveUrl) || this.tryLink?.available === true);
	share = () => {
		if (this.liveUrl) this.sharing = true;
		else if (this.canShare) this.sharingToTry = true;
	};
	makeTryLink = async () => {
		const made = await makeLink(this.projectId);
		if ('link' in made) this.tryLink = { available: true, shares: [made.link], closed_by: null };
		return made;
	};
	closeTryLink = (id: string) => closeLink(this.projectId, id);
	versionsOpen = $state(false);
	loadVersions = (before?: number) => loadVersions(this.projectId, before);
	comments = $state<PreviewComment[]>([]);
	commentsLoading = $state(false);
	commentsError = $state<string | null>(null);
	commentsLoaded = $state(false);
	pin = $state.raw<CommentPin | null>(null);
	selectedCommentId = $state<string | null>(null);
	pendingAttachments = $state<{ id: string; files: File[]; text?: string } | null>(null);
	#attachmentSeq = 0;

	readonly currentPreviewPath = $derived(pagePath(this.previewFocus.path));
	readonly openCommentsCount = $derived(this.comments.filter((c) => !c.parent_id && c.status === 'open').length);

	openComments = () => {
		if (!this.commentsLoaded && !this.commentsLoading) void this.loadComments();
	};

	closeComments = () => {
		this.pin = null;
		this.selectedCommentId = null;
	};

	placePin = (pin: CommentPin | null) => {
		if (pin) this.selectedCommentId = null;
		this.pin = pin;
	};

	loadComments = async () => {
		if (this.commentsLoading) return;
		this.commentsLoading = true;
		this.commentsError = null;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/comments`).catch(() => null);
		this.commentsLoading = false;
		if (!response?.ok) {
			this.commentsError = m.canvas_comment_load_failed();
			return;
		}
		const body = (await response.json().catch(() => null)) as { comments?: PreviewComment[] } | null;
		this.comments = Array.isArray(body?.comments) ? body.comments : [];
		this.commentsLoaded = true;
	};

	createComment = async (input: NewComment): Promise<boolean> => {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/comments`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.canvas_comment_save_failed() });
			return false;
		}
		const created = (await response.json().catch(() => null)) as PreviewComment | null;
		if (created?.id) {
			this.comments = [...this.comments, created];
			this.commentsLoaded = true;
			if (!created.parent_id) this.selectedCommentId = created.id;
		} else {
			await this.loadComments();
		}
		return true;
	};

	updateCommentStatus = async (commentId: string, status: 'open' | 'resolved') => {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/comments/${encodeURIComponent(commentId)}`, {
			method: 'PATCH',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ status }),
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.canvas_comment_update_failed() });
			return;
		}
		const updated = (await response.json().catch(() => null)) as PreviewComment | null;
		this.comments = this.comments.map((c) => (c.id === commentId ? (updated ?? { ...c, status }) : c));
	};

	deleteComment = async (commentId: string) => {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/comments/${encodeURIComponent(commentId)}`, {
			method: 'DELETE',
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.canvas_comment_delete_failed() });
			return;
		}
		this.comments = this.comments.filter((c) => c.id !== commentId && c.parent_id !== commentId);
		if (this.selectedCommentId === commentId) this.selectedCommentId = null;
	};

	sendDrawingToKoda = (file: File) => {
		this.#attachmentSeq += 1;
		this.pendingAttachments = { id: `draw-${this.#attachmentSeq}`, files: [file], text: m.canvas_draw_message({ page: this.currentPreviewPath }) };
		this.canvas.use('browse');
	};

	sendCommentToKoda = (thread: CommentThread) => {
		const text = aboutComment(thread);
		this.quote = { file: m.canvas_comment_pin({ number: thread.number }), range: '', snippet: thread.root.body, text };
		this.canvas.use('browse');
	};
	pointerClock = $state(Date.now());
	readonly pointers = $derived.by(() => {
		if (!this.live) return [];
		if (this.view === 'preview' && this.device === 'phone') return [];
		const base = pointersIn(this.live.pointers, this.view, this.pointerClock).map((pointer) => ({ ...pointer, peer: peerFor(pointer.name) }));
		if (this.followed && this.view === 'design' && this.followedDesignFocus && typeof this.followedDesignFocus.wx === 'number' && typeof this.followedDesignFocus.wy === 'number') {
			const others = base.filter((pointer) => pointer.user_id !== this.followed?.user_id);
			return [...others, { user_id: this.followed.user_id, name: this.followed.name, x: 0.5, y: 0.5, view: 'design', at: Date.now(), peer: this.followed.peer }];
		}
		if (this.followed && this.view === 'preview' && this.device === 'desktop' && this.followedPreviewFocus && typeof this.followedPreviewFocus.rx === 'number' && typeof this.followedPreviewFocus.ry === 'number') {
			const others = base.filter((pointer) => pointer.user_id !== this.followed?.user_id);
			return [...others, { user_id: this.followed.user_id, name: this.followed.name, x: this.followedPreviewFocus.rx, y: this.followedPreviewFocus.ry, view: 'preview', at: Date.now(), peer: this.followed.peer }];
		}
		return base;
	});
	trackPointer = (event: PointerEvent) => {
		if (this.view === 'preview' && this.device === 'phone') return;
		const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
		const x = (event.clientX - box.left) / Math.max(1, box.width);
		const y = (event.clientY - box.top) / Math.max(1, box.height);
		this.live?.point(this.view, x, y);
		if (this.view === 'preview' && this.device === 'desktop') {
			this.previewFocus = { ...this.previewFocus, rx: Math.min(1, Math.max(0, x)), ry: Math.min(1, Math.max(0, y)) };
			this.publishFocus(false);
		}
	};

	// ── Asks in line ──────────────────────────────────────────────────────────────────────────
	asks = $state<QueuedAsk[]>([]);
	ahead = $state<number | null>(null);
	waiting = $state<WaitingMessages>({});
	fixing = $state<OwnFix | null>(null);
	#closest = $state<number | null>(null);
	readonly inLine = $derived(this.modes.build_order === 'build_first' && this.ahead !== null);
	#readingQueue: Promise<void> | null = null;
	#queueAgain = false;
	loadQueue(): Promise<void> {
		if (this.#readingQueue) {
			this.#queueAgain = true;
			return this.#readingQueue;
		}
		this.#readingQueue = (async () => {
			do {
				this.#queueAgain = false;
				const response = await fetch(`/projects/${this.project.id}/queue`).catch(() => null);
				// The line is a nicety: when it can't be read, the last one stays until the chat moves on.
				if (response?.ok) this.#lineIs((await response.json()) as AskQueue);
			} while (this.#queueAgain);
			this.#readingQueue = null;
		})();
		return this.#readingQueue;
	}
	#lineIs({ asks, ahead = this.ahead, fixing = this.fixing }: AskQueue) {
		this.asks = asks;
		this.ahead = ahead;
		this.fixing = fixing;
		this.#closest = closestPlace(this.#closest, ahead);
		if (this.modes.build_order === 'build_first') this.waiting = follow(this.waiting, { asks, ahead });
	}
	#mine = (messageId: string) => !this.viewer && this.asks.some((ask) => ask.message_id === messageId && ask.mine);
	#takeBack = async (messageId: string) => {
		const { [messageId]: _, ...others } = this.waiting;
		this.waiting = others;
		return this.removeAsk(this.asks.find((ask) => ask.message_id === messageId));
	};
	readonly viewer = $derived(this.deploy?.role === 'viewer');
	readonly build = $derived<BuildContext | null>(
		this.modes.build_order === 'build_first'
			? {
					mode: this.chatMode,
					setMode: this.#setMode,
					openPage: this.openPage,
					waiting: this.waiting,
					mine: this.#mine,
					takeBack: this.#takeBack,
					canChange: !this.viewer,
					publish: this.deploy?.role === 'admin' && this.button.state === 'ready' ? () => (this.confirming = true) : undefined,
					place: this.#closest !== null && this.#closest > 1 ? this.#closest : null,
					fixing: this.fixing,
					project: { id: this.project.id, name: this.project.name },
					restore: this.viewer ? undefined : this.goBack,
					history: () => (this.versionsOpen = true),
					share: this.tryLink?.available ? () => (this.sharingToTry = true) : undefined,
				}
			: null,
	);
	readonly canvasTools = $derived<readonly CanvasTool[]>(this.viewer ? ['comment'] : ['edit', 'select', 'draw', 'comment']);
	readonly shownAsks = $derived(this.build ? this.asks.filter((ask) => ask.state !== 'running' && ask.when === 'after').map((ask) => ({ ...ask, state: 'queued' as const })) : this.asks);
	readonly line = $derived(askLine(this.shownAsks));
	readonly movable = $derived(this.viewer || this.build ? -1 : movableAsk(this.asks));
	async letFirst(index: number) {
		const ask = this.shownAsks[index];
		if (!ask) return;
		const response = await fetch(`/projects/${this.project.id}/queue/${encodeURIComponent(ask.id)}`, { method: 'POST' }).catch(() => null);
		const body = response ? ((await response.json().catch(() => null)) as (Partial<AskQueue> & { message?: string }) | null) : null;
		if (response?.ok && body?.asks) return this.#lineIs({ asks: body.asks, ahead: body.ahead });
		toasts.show({ kind: 'error', title: m.queue_move_failed(), detail: body?.message || undefined });
		void this.loadQueue();
	}
	async removeAsk(ask: QueuedAsk | undefined): Promise<boolean> {
		if (!ask || ask.state === 'running' || this.viewer) return false;
		const response = await fetch(`/projects/${this.project.id}/queue/${encodeURIComponent(ask.id)}`, { method: 'DELETE' }).catch(() => null);
		const body = response ? ((await response.json().catch(() => null)) as (Partial<AskQueue> & { message?: string }) | null) : null;
		if (response?.ok && body?.asks) {
			this.#lineIs({ asks: body.asks, ahead: body.ahead });
			return true;
		}
		toasts.show({ kind: 'error', title: m.queue_remove_failed(), detail: body?.message || undefined });
		void this.loadQueue();
		return false;
	}

	// ── Requests to publish ───────────────────────────────────────────────────────────────────
	readonly me = $derived(this.people?.me ?? null);
	readonly role = $derived(this.deploy?.role ?? null);
	requestRows = $state<PublishRequestRow[]>([]);
	async loadRequests() {
		const response = await fetch(`/projects/${this.project.id}/requests`).catch(() => null);
		if (!response?.ok) return;
		const next = ((await response.json()) as { requests: PublishRequestRow[] }).requests;
		for (const answer of answeredRequests(this.requestRows, next, this.me)) {
			toasts.show(
				answer.status === 'approved'
					? { kind: 'success', title: m.publish_request_approved({ name: answer.by }) }
					: { kind: 'info', title: m.publish_request_declined({ name: answer.by }), detail: m.publish_request_answer_note() },
			);
		}
		this.requestRows = next;
	}
	readonly theirs = $derived(this.role === 'admin' ? openRequests(this.requestRows, this.me) : []);
	readonly mine = $derived(this.role === 'member' ? myOpenRequest(this.requestRows, this.me) : null);
	mineOpen = $state(false);
	asking = $state(false);
	askPublish = async () => {
		this.asking = true;
		const result = await pageAction(`/projects/${this.project.id}`, 'ask');
		this.asking = false;
		if (!result.ok) return void (result.message && toasts.show({ kind: 'error', title: m.publish_ask_failed(), detail: result.message }));
		toasts.show({ kind: 'success', title: m.publish_asked_toast() });
		await this.loadRequests();
	}
	answering = $state<string | null>(null);
	async answerRequest(row: PublishRequestRow, action: 'approve' | 'decline' | 'cancel') {
		if (this.answering) return;
		this.answering = row.id;
		const result = await pageAction(`/projects/${this.project.id}`, 'answer', { request: row.id, action });
		this.answering = null;
		const name = row.requested_by_name.split(/\s+/)[0];
		if (!result.ok) {
			// Approving publishes: where the publish can't start, the request stays open and the backend says why.
			if (result.message) toasts.show({ kind: 'error', title: action === 'approve' ? m.deploy_couldnt_start() : m.publish_request_answer_failed(), detail: result.message });
		} else if (action === 'approve') {
			toasts.show({ kind: 'success', title: m.publish_request_publishing({ name }) });
		} else if (action === 'decline') {
			toasts.show({ kind: 'success', title: m.publish_request_declined_done({ name }) });
		} else {
			this.mineOpen = false;
			toasts.show({ kind: 'success', title: m.publish_request_cancelled() });
		}
		await this.loadRequests();
		if (result.ok && action === 'approve') await this.refresh();
	}
	review = () => {
		this.view = 'preview';
		this.workspaceView = 'pane';
	}

	// ── SEO Audit ─────────────────────────────────────────────────────────────────────────────
	seoAudit = $state<ProjectSeoAuditOverview | null>(null);
	seoAuditLoading = $state(false);
	seoAuditFailed = $state(false);
	seoAuditRunning = $state(false);
	async loadSeoAudit() {
		this.seoAuditLoading = true;
		this.seoAuditFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/seo/audit`).catch(() => null);
		this.seoAuditLoading = false;
		if (!response?.ok) {
			this.seoAuditFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectSeoAuditOverview | null;
		if (!body) {
			this.seoAuditFailed = true;
			return;
		}
		this.seoAudit = body;
	}
	async runSeoAudit() {
		if (this.seoAuditRunning) return;
		this.seoAuditRunning = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/seo/audit/run`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ audit_type: 'quick' }),
		}).catch(() => null);
		this.seoAuditRunning = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.seo_audit_run_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectSeoAuditOverview | null;
		if (body) this.seoAudit = body;
		toasts.show({ kind: 'success', title: m.seo_audit_run_done() });
	}
	askKodaToFixSeoCheck = (check: SeoAuditCheck) => {
		const prompt = check.fix_prompt || `Fix the SEO audit issue "${check.title}": ${check.summary}`;
		this.quote = { file: 'SEO Audit', range: check.title, snippet: check.summary, text: prompt };
		this.sheet = null;
		this.workspaceView = 'chat';
	};

	// ── Files & Media ─────────────────────────────────────────────────────────────────────────
	mediaFolder = $state('');
	mediaList = $state<ProjectMediaList | null>(null);
	mediaLoading = $state(false);
	mediaFailed = $state(false);
	mediaUploading = $state(false);
	async loadMedia(folder = this.mediaFolder) {
		this.mediaFolder = folder;
		this.mediaLoading = true;
		this.mediaFailed = false;
		const qs = folder ? `?folder=${encodeURIComponent(folder)}` : '';
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/media${qs}`).catch(() => null);
		this.mediaLoading = false;
		if (!response?.ok) {
			this.mediaFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectMediaList | null;
		if (!body) {
			this.mediaFailed = true;
			return;
		}
		this.mediaList = body;
	}
	async uploadMediaFiles(files: File[]) {
		if (!files.length || this.mediaUploading) return;
		this.mediaUploading = true;
		let uploaded = 0;
		let failedMessage: string | null = null;
		const maxBytes = this.mediaList?.max_file_bytes ?? null;
		for (const file of files) {
			const outcome = await uploadProjectFile(this.project.id, file, this.mediaFolder || null, maxBytes);
			if (outcome === 'ok') {
				uploaded += 1;
				continue;
			}
			if (!failedMessage) {
				if (outcome === 'too_large') failedMessage = m.media_upload_too_large({ mb: Math.floor((maxBytes ?? 500 * 1024 * 1024) / 1024 / 1024) });
				else if (outcome === 'expired') failedMessage = m.media_upload_session_expired();
				else if (outcome === 'no_permission') failedMessage = m.media_upload_no_permission();
				else if (outcome === 'empty') failedMessage = m.media_upload_empty();
				else if (outcome === 'offline') failedMessage = m.media_upload_offline();
				else failedMessage = m.media_upload_failed();
			}
		}
		this.mediaUploading = false;
		if (uploaded > 0) await this.loadMedia(this.mediaFolder);
		if (failedMessage) {
			toasts.show({ kind: 'error', title: failedMessage });
			return;
		}
		toasts.show({ kind: 'success', title: m.media_upload_done() });
	}
	async createMediaFolder(name: string): Promise<boolean> {
		const trimmed = name.trim();
		if (!trimmed) return false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/media/folders`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ folder: this.mediaFolder, name: trimmed }),
		}).catch(() => null);
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.media_folder_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return false;
		}
		toasts.show({ kind: 'success', title: m.media_folder_created() });
		await this.loadMedia(this.mediaFolder);
		return true;
	}
	async deleteMediaItems(ids: string[]) {
		if (!ids.length) return;
		const response =
			ids.length === 1
				? await fetch(`/projects/${encodeURIComponent(this.project.id)}/media/${encodeURIComponent(ids[0])}`, { method: 'DELETE' }).catch(() => null)
				: await fetch(`/projects/${encodeURIComponent(this.project.id)}/media/bulk-delete`, {
						method: 'POST',
						headers: { 'content-type': 'application/json' },
						body: JSON.stringify({ ids }),
					}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.media_delete_failed() });
			return;
		}
		toasts.show({ kind: 'success', title: m.media_deleted() });
		await this.loadMedia(this.mediaFolder);
	}

	// ── Email ─────────────────────────────────────────────────────────────────────────────────
	emailOverview = $state<ProjectEmailOverview | null>(null);
	emailLoading = $state(false);
	emailFailed = $state(false);
	emailBusy = $state(false);
	async loadEmail() {
		this.emailLoading = true;
		this.emailFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email`).catch(() => null);
		this.emailLoading = false;
		if (!response?.ok) {
			this.emailFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectEmailOverview | null;
		if (!body) {
			this.emailFailed = true;
			return;
		}
		this.emailOverview = body;
	}
	async addEmailIdentity(kind: 'address' | 'domain', value: string): Promise<boolean> {
		const trimmed = value.trim();
		if (!trimmed || this.emailBusy) return false;
		this.emailBusy = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/identities`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ kind, value: trimmed }),
		}).catch(() => null);
		this.emailBusy = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.email_identity_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return false;
		}
		toasts.show({ kind: 'success', title: m.email_identity_added() });
		await this.loadEmail();
		return true;
	}
	async verifyEmailIdentity(identityId: string) {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/identities/${encodeURIComponent(identityId)}/verify`, {
			method: 'POST',
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.email_verify_failed() });
			return;
		}
		toasts.show({ kind: 'success', title: m.email_identity_verified() });
		await this.loadEmail();
	}
	async removeEmailIdentity(identityId: string) {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/identities/${encodeURIComponent(identityId)}`, {
			method: 'DELETE',
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.email_identity_remove_failed() });
			return;
		}
		toasts.show({ kind: 'success', title: m.email_identity_removed() });
		await this.loadEmail();
	}
	async sendProjectEmail(input: { from_address: string; to_address: string; subject: string; body: string }): Promise<boolean> {
		if (this.emailBusy) return false;
		this.emailBusy = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/send`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		this.emailBusy = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.email_send_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return false;
		}
		toasts.show({ kind: 'success', title: m.email_sent() });
		await this.loadEmail();
		return true;
	}
	async addEmailSuppression(email: string, reason = 'manual'): Promise<boolean> {
		const trimmed = email.trim();
		if (!trimmed) return false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/suppressions`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ email: trimmed, reason }),
		}).catch(() => null);
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.email_suppression_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return false;
		}
		toasts.show({ kind: 'success', title: m.email_suppression_added() });
		await this.loadEmail();
		return true;
	}
	async removeEmailSuppression(suppressionId: string) {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/suppressions/${encodeURIComponent(suppressionId)}`, {
			method: 'DELETE',
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.email_suppression_failed() });
			return;
		}
		toasts.show({ kind: 'success', title: m.email_suppression_removed() });
		await this.loadEmail();
	}
	async importEmailSuppressions(csv: string): Promise<boolean> {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/email/suppressions/import`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ csv }),
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.email_import_failed() });
			return false;
		}
		toasts.show({ kind: 'success', title: m.email_import_done() });
		await this.loadEmail();
		return true;
	}

	// ── Showcase ──────────────────────────────────────────────────────────────────────────────
	showcaseDetail = $state<ProjectShowcase | null>(null);
	showcaseLoading = $state(false);
	showcaseFailed = $state(false);
	showcaseSaving = $state(false);
	showcaseUploading = $state(false);
	async loadShowcaseDetail() {
		this.showcaseLoading = true;
		this.showcaseFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/showcase`).catch(() => null);
		this.showcaseLoading = false;
		if (!response?.ok) {
			this.showcaseFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectShowcase | null;
		if (!body) {
			this.showcaseFailed = true;
			return;
		}
		this.showcaseDetail = body;
		this.showcased = body.showcase;
	}
	async saveShowcaseDetail(input: ProjectShowcaseUpdateInput): Promise<boolean> {
		if (this.showcaseSaving) return false;
		this.showcaseSaving = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/showcase`, {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		this.showcaseSaving = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.showcase_save_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return false;
		}
		const body = (await response.json().catch(() => null)) as ProjectShowcase | null;
		if (body) {
			this.showcaseDetail = body;
			this.showcased = body.showcase;
		}
		toasts.show({ kind: 'success', title: m.showcase_saved() });
		return true;
	}
	async uploadShowcaseScreenshot(file: File) {
		if (this.showcaseUploading) return;
		this.showcaseUploading = true;
		const send = () =>
			fetch(`/projects/${encodeURIComponent(this.project.id)}/showcase/screenshots`, {
				method: 'POST',
				headers: { 'content-type': file.type || 'image/png' },
				body: file,
			}).catch(() => null);
		let response = await send();
		if (response?.status === 401) {
			const renewed = await fetch('/attachments/session', { method: 'POST' }).catch(() => null);
			if (renewed?.ok) response = await send();
		}
		this.showcaseUploading = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			toasts.show({ kind: 'error', title: m.showcase_upload_failed(), ...(err?.error ? { detail: err.error } : {}) });
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectShowcase | null;
		if (body) this.showcaseDetail = body;
		toasts.show({ kind: 'success', title: m.showcase_upload_done() });
	}
	async removeShowcaseScreenshot(shotId: string) {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/showcase/screenshots/${encodeURIComponent(shotId)}`, {
			method: 'DELETE',
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.showcase_remove_failed() });
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectShowcase | null;
		if (body) this.showcaseDetail = body;
		toasts.show({ kind: 'success', title: m.showcase_removed() });
	}

	// ── Analytics ─────────────────────────────────────────────────────────────────────────────
	analyticsRange = $state<AnalyticsRangeKey>('7d');
	analyticsData = $state<ProjectAnalyticsOverview | null>(null);
	analyticsLoading = $state(false);
	analyticsFailed = $state(false);
	hosting = $state<{ project: string; map: HostingMap } | null>(null);
	hostingFailed = $state(false);
	async loadHosting() {
		const id = this.project.id;
		if (this.hosting?.project !== id) this.hosting = null;
		this.hostingFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(id)}/hosting`).catch(() => null);
		const map = response?.ok ? ((await response.json().catch(() => null)) as HostingMap | null) : null;
		if (id !== this.project.id) return;
		if (map) this.hosting = { project: id, map };
		else this.hostingFailed = true;
	}

	async loadAnalytics(range: AnalyticsRangeKey = this.analyticsRange) {
		this.analyticsRange = range;
		this.analyticsLoading = true;
		this.analyticsFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/analytics?range=${encodeURIComponent(range)}`).catch(() => null);
		this.analyticsLoading = false;
		if (!response?.ok) {
			const err = response ? ((await response.json().catch(() => null)) as { error?: string } | null) : null;
			if (response?.status === 403 && err?.error) {
				toasts.show({ kind: 'info', title: err.error });
				return;
			}
			this.analyticsFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectAnalyticsOverview | null;
		if (!body) {
			this.analyticsFailed = true;
			return;
		}
		this.analyticsData = body;
	}

	// ── Roadmap ───────────────────────────────────────────────────────────────────────────────
	roadmapData = $state<ProjectRoadmapOverview | null>(null);
	roadmapLoading = $state(false);
	roadmapFailed = $state(false);
	roadmapBusy = $state(false);
	async loadRoadmap() {
		this.roadmapLoading = true;
		this.roadmapFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/roadmap`).catch(() => null);
		this.roadmapLoading = false;
		if (!response?.ok) {
			this.roadmapFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectRoadmapOverview | null;
		if (!body) {
			this.roadmapFailed = true;
			return;
		}
		this.roadmapData = body;
	}
	async createRoadmapInitiative(input: {
		title: string;
		status?: RoadmapInitiativeStatus;
		product_notes?: string;
		engineering_notes?: string;
	}): Promise<RoadmapInitiative | null> {
		if (this.roadmapBusy) return null;
		this.roadmapBusy = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/roadmap/initiatives`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		this.roadmapBusy = false;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.roadmap_save_failed() });
			return null;
		}
		const created = (await response.json().catch(() => null)) as RoadmapInitiative | null;
		if (created) {
			this.roadmapData = { initiatives: [...(this.roadmapData?.initiatives ?? []), created] };
			toasts.show({ kind: 'success', title: m.roadmap_initiative_created() });
		}
		return created;
	}
	async updateRoadmapInitiative(
		initId: string,
		patch: Partial<{ title: string; status: RoadmapInitiativeStatus; product_notes: string; engineering_notes: string }>,
	): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/roadmap/initiatives/${encodeURIComponent(initId)}`,
			{
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(patch),
			},
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.roadmap_save_failed() });
			return false;
		}
		const updated = (await response.json().catch(() => null)) as RoadmapInitiative | null;
		if (updated && this.roadmapData) {
			this.roadmapData = {
				initiatives: this.roadmapData.initiatives.map((item) => (item.id === initId ? updated : item)),
			};
		}
		return true;
	}
	async deleteRoadmapInitiative(initId: string): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/roadmap/initiatives/${encodeURIComponent(initId)}`,
			{ method: 'DELETE' },
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.roadmap_delete_failed() });
			return false;
		}
		if (this.roadmapData) {
			this.roadmapData = {
				initiatives: this.roadmapData.initiatives.filter((item) => item.id !== initId),
			};
		}
		toasts.show({ kind: 'success', title: m.roadmap_initiative_deleted() });
		return true;
	}
	async createRoadmapMilestone(initId: string, title: string): Promise<RoadmapMilestone | null> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/roadmap/initiatives/${encodeURIComponent(initId)}/milestones`,
			{
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ title }),
			},
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.roadmap_save_failed() });
			return null;
		}
		const created = (await response.json().catch(() => null)) as RoadmapMilestone | null;
		await this.loadRoadmap();
		return created;
	}
	async updateRoadmapMilestone(
		msId: string,
		patch: Partial<{ title: string; status: RoadmapMilestoneStatus }>,
	): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/roadmap/milestones/${encodeURIComponent(msId)}`,
			{
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(patch),
			},
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.roadmap_save_failed() });
			return false;
		}
		await this.loadRoadmap();
		return true;
	}
	async deleteRoadmapMilestone(msId: string): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/roadmap/milestones/${encodeURIComponent(msId)}`,
			{ method: 'DELETE' },
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.roadmap_delete_failed() });
			return false;
		}
		await this.loadRoadmap();
		return true;
	}
	askKodaToBuildMilestone(initiative: RoadmapInitiative, milestone: RoadmapMilestone) {
		this.quote = {
			file: initiative.title,
			range: milestone.title,
			snippet: initiative.product_notes || milestone.title,
			text: `Build the roadmap milestone "${milestone.title}" for initiative "${initiative.title}".`,
		};
		this.sheet = null;
		this.workspaceView = 'chat';
	}

	// ── Personalize ───────────────────────────────────────────────────────────────────────────
	personalizeData = $state<ProjectPersonalizeOverview | null>(null);
	personalizeLoading = $state(false);
	personalizeFailed = $state(false);
	personalizeSaving = $state<PersonalizeScope | null>(null);
	async loadPersonalize() {
		this.personalizeLoading = true;
		this.personalizeFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/personalize`).catch(() => null);
		this.personalizeLoading = false;
		if (!response?.ok) {
			this.personalizeFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectPersonalizeOverview | null;
		if (!body) {
			this.personalizeFailed = true;
			return;
		}
		this.personalizeData = body;
	}
	async savePersonalize(scope: PersonalizeScope, content: string): Promise<boolean> {
		this.personalizeSaving = scope;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/personalize`, {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ scope, content }),
		}).catch(() => null);
		this.personalizeSaving = null;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.personalize_save_failed() });
			return false;
		}
		const body = (await response.json().catch(() => null)) as ProjectPersonalizeOverview | null;
		if (body) this.personalizeData = body;
		toasts.show({ kind: 'success', title: m.personalize_saved() });
		return true;
	}

	// ── Memory Docs ───────────────────────────────────────────────────────────────────────────
	memoryDocsData = $state<ProjectMemoryDocsOverview | null>(null);
	memoryDocsLoading = $state(false);
	memoryDocsFailed = $state(false);
	memorySaving = $state(false);
	memoryHistory = $state<MemoryDocRevision[]>([]);
	memoryHistoryLoading = $state(false);
	async loadMemoryDocs() {
		this.memoryDocsLoading = true;
		this.memoryDocsFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/memory/docs`).catch(() => null);
		this.memoryDocsLoading = false;
		if (!response?.ok) {
			this.memoryDocsFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectMemoryDocsOverview | null;
		if (!body) {
			this.memoryDocsFailed = true;
			return;
		}
		this.memoryDocsData = body;
	}
	async createMemoryDoc(scope: MemoryDocScope, filename: string): Promise<MemoryDocRecord | null> {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/memory/docs`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ scope, filename, content: '' }),
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.memory_save_failed() });
			return null;
		}
		const created = (await response.json().catch(() => null)) as MemoryDocRecord | null;
		await this.loadMemoryDocs();
		if (created) toasts.show({ kind: 'success', title: m.memory_file_created() });
		return created;
	}
	async saveMemoryDoc(docId: string, content: string): Promise<boolean> {
		if (this.memorySaving) return false;
		this.memorySaving = true;
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/memory/docs/${encodeURIComponent(docId)}`,
			{
				method: 'PUT',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ content }),
			},
		).catch(() => null);
		this.memorySaving = false;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.memory_save_failed() });
			return false;
		}
		const saved = (await response.json().catch(() => null)) as MemoryDocRecord | null;
		if (saved && this.memoryDocsData) {
			this.memoryDocsData = {
				...this.memoryDocsData,
				docs: this.memoryDocsData.docs.map((doc) => (doc.id === docId ? saved : doc)),
			};
		}
		toasts.show({ kind: 'success', title: m.memory_doc_saved() });
		return true;
	}
	async deleteMemoryDoc(docId: string): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/memory/docs/${encodeURIComponent(docId)}`,
			{ method: 'DELETE' },
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.memory_delete_failed() });
			return false;
		}
		await this.loadMemoryDocs();
		toasts.show({ kind: 'success', title: m.memory_file_deleted() });
		return true;
	}
	async loadMemoryHistory(docId: string) {
		this.memoryHistoryLoading = true;
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/memory/docs/${encodeURIComponent(docId)}/history`,
		).catch(() => null);
		this.memoryHistoryLoading = false;
		if (!response?.ok) {
			this.memoryHistory = [];
			return;
		}
		const body = (await response.json().catch(() => null)) as { revisions?: MemoryDocRevision[] } | null;
		this.memoryHistory = body?.revisions ?? [];
	}
	async restoreMemoryDoc(docId: string, revId: string): Promise<MemoryDocRecord | null> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/memory/docs/${encodeURIComponent(docId)}/restore/${encodeURIComponent(revId)}`,
			{ method: 'POST' },
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.memory_restore_failed() });
			return null;
		}
		const restored = (await response.json().catch(() => null)) as MemoryDocRecord | null;
		await this.loadMemoryDocs();
		toasts.show({ kind: 'success', title: m.memory_restored() });
		return restored;
	}

	// ── App Skills ────────────────────────────────────────────────────────────────────────────
	skillsData = $state<ProjectSkillsOverview | null>(null);
	skillsLoading = $state(false);
	skillsFailed = $state(false);
	skillsBusy = $state(false);
	async loadSkills() {
		this.skillsLoading = true;
		this.skillsFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/skills`).catch(() => null);
		this.skillsLoading = false;
		if (!response?.ok) {
			this.skillsFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectSkillsOverview | null;
		if (!body) {
			this.skillsFailed = true;
			return;
		}
		this.skillsData = body;
	}
	async createSkill(input: {
		name: string;
		description: string;
		target_agent: ProjectSkillTarget;
		instructions: string;
	}): Promise<ProjectSkillRecord | null> {
		if (this.skillsBusy) return null;
		this.skillsBusy = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/skills`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		this.skillsBusy = false;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.skills_save_failed() });
			return null;
		}
		const created = (await response.json().catch(() => null)) as ProjectSkillRecord | null;
		if (created) {
			this.skillsData = { skills: [created, ...(this.skillsData?.skills ?? [])] };
			toasts.show({ kind: 'success', title: m.skills_created() });
		}
		return created;
	}
	async updateSkill(
		skillId: string,
		patch: Partial<{ name: string; description: string; target_agent: ProjectSkillTarget; instructions: string; enabled: boolean }>,
	): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/skills/${encodeURIComponent(skillId)}`,
			{
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify(patch),
			},
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.skills_save_failed() });
			return false;
		}
		const updated = (await response.json().catch(() => null)) as ProjectSkillRecord | null;
		if (updated && this.skillsData) {
			this.skillsData = {
				skills: this.skillsData.skills.map((s) => (s.id === skillId ? updated : s)),
			};
		}
		return true;
	}
	async deleteSkill(skillId: string): Promise<boolean> {
		const response = await fetch(
			`/projects/${encodeURIComponent(this.project.id)}/skills/${encodeURIComponent(skillId)}`,
			{ method: 'DELETE' },
		).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.skills_delete_failed() });
			return false;
		}
		if (this.skillsData) {
			this.skillsData = {
				skills: this.skillsData.skills.filter((s) => s.id !== skillId),
			};
		}
		toasts.show({ kind: 'success', title: m.skills_deleted() });
		return true;
	}

	// ── General App Settings ──────────────────────────────────────────────────────────────────
	generalSettings = $state<ProjectGeneralSettings | null>(null);
	generalSettingsLoading = $state(false);
	generalSettingsFailed = $state(false);
	generalSettingsSaving = $state(false);
	async loadGeneralSettings() {
		this.generalSettingsLoading = true;
		this.generalSettingsFailed = false;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/settings`).catch(() => null);
		this.generalSettingsLoading = false;
		if (!response?.ok) {
			this.generalSettingsFailed = true;
			return;
		}
		const body = (await response.json().catch(() => null)) as ProjectGeneralSettings | null;
		if (!body) {
			this.generalSettingsFailed = true;
			return;
		}
		this.generalSettings = body;
	}
	async saveGeneralSettings(patch: {
		name?: string;
		slug?: string;
		show_nomi_badge?: boolean;
		analytics_mode?: ProjectAnalyticsMode;
		notification_prefs?: ProjectNotificationPrefs;
	}): Promise<boolean> {
		if (this.generalSettingsSaving) return false;
		this.generalSettingsSaving = true;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/settings`, {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(patch),
		}).catch(() => null);
		this.generalSettingsSaving = false;
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.settings_app_save_failed() });
			return false;
		}
		const body = (await response.json().catch(() => null)) as ProjectGeneralSettings | null;
		if (body) {
			this.generalSettings = body;
			if (patch.name && patch.name !== this.project.name) {
				await invalidate('app:workspace-project');
			}
		}
		toasts.show({ kind: 'success', title: m.settings_app_saved() });
		return true;
	}
}
