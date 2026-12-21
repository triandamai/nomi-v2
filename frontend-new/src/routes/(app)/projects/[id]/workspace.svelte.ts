import { onMount, untrack } from 'svelte';
import { m } from '$lib/paraglide/messages';
import { pageAction } from '$lib/pageAction';
import { clock as appClock } from '$lib/clock';
import { deployRows, initialStages, publishState, publishing } from '$lib/projects/deploy';
import type { BoardColumn, DeployOverview, ExportSummary, IssueBoard, MetricsRange, ProjectUsage, QueryResult } from '$lib/adapters/api';
import { moveOnBoard } from '$lib/projects/issues';
import { toasts } from '$lib/ds/overlays/toasts.svelte';
import type { PaneView } from '$lib/ds/projects/PaneTabs.svelte';
import type { SubdomainCheck } from '$lib/ds/projects/SubdomainField.svelte';
import type { DatabaseView, Monitoring, RelayView, TransferTarget } from '$lib/server/workspace';
import { analyticsSummary, clientErrorRows, monitorStats, resourceRows, siteStats, sourceRows, topPageRows, trafficBars } from '$lib/projects/monitor';
import { usageView } from '$lib/projects/usage';
import { getLocale } from '$lib/paraglide/runtime';
import type { CodeLine } from '$lib/ds/chat/code';
import { fileTree, firstFile, quoteLines } from '$lib/projects/code';
import { SandboxRuntime } from '$lib/projects/sandbox.svelte';
import { DeviceRuntime } from '$lib/projects/device.svelte';
import { deviceHref } from '$lib/projects/device';
import { ProjectLive } from '$lib/projects/live.svelte';
import { distinctInitials, peerFor, pointersIn } from '$lib/projects/peers';
import { answeredRequests, askLine, movableAsk, myOpenRequest, openRequests, type PublishRequestRow, type QueuedAsk } from '$lib/projects/asks';
import { goto, invalidate } from '$app/navigation';
import { page } from '$app/state';
import type { ChatEvent } from '$lib/chat/events';
import { applyChatEventToSora, createSoraTracker, type SoraCanvasActivity } from '$lib/design/soraActivity';
import {
	formatCommentPrompt,
	formatElementContext,
	formatTextEditPrompt,
	normalizeRoutePath,
	parseCommentPin,
	parseElementSelected,
	parseTextEdited,
	type CommentPinPayload,
	type CommentThread,
	type PreviewComment,
	type ToolbarMode,
} from './previewToolbar';
import type { PageData as RoutePageData } from './$types';

/** The workspace's own data: a web app's (a presentation or a video opens in its studio instead). */
type PageData = Exclude<RoutePageData, { kind: 'presentation' } | { kind: 'video' }>;

/** The desktop's tool sheets (the phone opens the same ones as bottom sheets). */
export type ToolSheet = 'deployments' | 'issues' | 'domain' | 'seo' | 'monitor' | 'usage' | 'database' | 'settings' | 'people' | 'environment';
export type DatabaseSection = 'tables' | 'query' | 'files' | 'functions' | 'auth';
/** How often an open Issues sheet reads the board again. */
const BOARD_POLL_MS = 15_000;
/** A `?open=` link, read once when the workspace opens (each layout opens it its own way). */
export type OpenRequest = { open: string; file: string | null };
/** What a new person's invite gave back (People, G10): the link to copy and when it runs out. */
export type InviteSent = { email: string; added: boolean; path: string | null; expiresAt: string | null };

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

	constructor(data: () => PageData) {
		this.#data = data;
		this.deploy = untrack(() => data().deploy);
		this.showcased = untrack(() => data().showcase?.showcase ?? false);
		this.codePath = untrack(() => firstFile(data().project.files));

		$effect(() => {
			this.deploy = this.#data().deploy;
		});
		$effect(() => {
			this.showcased = this.#data().showcase?.showcase ?? false;
		});
		$effect(() => {
			this.syncSeoFromProject();
		});
		// The sandbox runs while the workspace is open.
		$effect(() => {
			if (!this.sandboxOn) return;
			const one = this.onDevice ? new DeviceRuntime(this.projectId) : new SandboxRuntime(this.projectId);
			this.runtime = one;
			void one.start();
			return () => {
				one.stop();
				this.runtime = null;
			};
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
		$effect(() => {
			if (this.sheet !== 'monitor' || !this.liveUrl) return;
			const asked = this.range;
			void this.loadMonitoring(asked);
			const timer = setInterval(() => !document.hidden && void this.loadMonitoring(asked), 30_000);
			return () => clearInterval(timer);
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
		onMount(() => {
			void this.loadQueue();
			void this.loadRequests();
		});
		$effect(() => {
			const link = this.live;
			if (!link) return;
			return link.onDeployChange(() => {
				void this.loadRequests();
				void this.refresh();
			});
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

	async refresh() {
		const response = await fetch(`/projects/${this.project.id}/deploy`).catch(() => null);
		if (!response?.ok) return;
		const next = (await response.json()) as DeployOverview;
		this.settled(this.deploy, next);
		this.deploy = next;
	}

	/** A publish that has just finished says so: live with a way back, or failed with its reason. */
	settled(before: DeployOverview | null, after: DeployOverview) {
		const was = before?.publishes.find((one) => one.status === 'running');
		if (!was) return;
		const done = after.publishes.find((one) => one.id === was.id);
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
			toasts.show({ kind: 'error', title: m.deploy_failed({ number: done.version }), detail: done.error ?? m.deploy_failed_body() });
		}
	}

	confirming = $state(false);
	sending = $state(false);
	startPublish = async () => {
		this.sending = true;
		const result = await pageAction(`/projects/${this.project.id}`, 'publish');
		this.sending = false;
		this.confirming = false;
		if (!result.ok) {
			if (result.message) toasts.show({ kind: 'error', title: m.deploy_couldnt_start(), detail: result.message });
			return;
		}
		await this.refresh();
	}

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

	// ── The sandbox ───────────────────────────────────────────────────────────────────────────
	/** The project runs on this device (WebContainer) instead of the sandbox: the person chose "Use your device instead". */
	readonly onDevice = $derived(Boolean(this.data.deviceRun));
	/** A runtime serves the preview and the terminal: the backend's sandbox, or this device. */
	readonly sandboxOn = $derived(this.data.sandbox || this.onDevice);
	readonly projectId = $derived(this.project.id);
	runtime = $state<SandboxRuntime | DeviceRuntime | null>(null);
	readonly sandboxPhase = $derived(this.runtime?.phase ?? 'loading');
	readonly frame = $derived(this.sandboxOn ? (this.runtime?.previewUrl ?? null) : (this.liveUrl ?? this.staticPreview));
	/**
	 * Where "Use your device instead" goes, offered when the sandbox is off or can't be used (it
	 * failed or stopped): the workspace again, isolated so WebContainer can run (a full load).
	 */
	readonly deviceLink = $derived(
		this.onDevice ? null : !this.data.sandbox ? (this.frame ? null : deviceHref(this.projectId)) : this.sandboxPhase === 'failed' || this.sandboxPhase === 'stopped' ? deviceHref(this.projectId) : null,
	);
	/** Leaving the sandbox for the device stops it, so it doesn't keep running (and billing) beside it; best effort. */
	useDevice = () => {
		if (this.data.sandbox) void fetch(`/projects/${encodeURIComponent(this.projectId)}/sandbox/stop`, { method: 'POST' }).catch(() => undefined);
	};
	/** Ask Koda to fix: the sandbox's error quoted above the composer, on the chat. */
	askToFix = () => {
		const error = this.runtime?.error || m.sandbox_failed_body();
		this.quote = { file: m.sandbox_quote_file(), range: m.sandbox_quote_range(), snippet: error, text: m.sandbox_fix_text({ error }) };
		this.workspaceView = 'chat';
	}

	// ── Domain ────────────────────────────────────────────────────────────────────────────────
	readonly address = $derived(this.data.address);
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
	seoSaving = $state(false);
	seoUploading = $state(false);
	#seoSyncedFor = '';
	syncSeoFromProject() {
		const seo = this.project.seo;
		const key = `${this.project.id}:${seo?.title ?? ''}:${seo?.description ?? ''}:${seo?.og_title ?? ''}:${seo?.og_description ?? ''}:${seo?.og_image_url ?? ''}:${seo?.twitter_card ?? ''}`;
		if (key === this.#seoSyncedFor) return;
		this.#seoSyncedFor = key;
		this.seoTitle = seo?.title ?? '';
		this.seoDescription = seo?.description ?? '';
		this.seoOgTitle = seo?.og_title ?? '';
		this.seoOgDescription = seo?.og_description ?? '';
		this.seoOgImageUrl = seo?.og_image_url ?? '';
		this.seoTwitterCard = seo?.twitter_card === 'summary' ? 'summary' : 'summary_large_image';
	}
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
	/** The file's lines as the server highlighted them; null until it's read (or when it couldn't be). */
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
		const response = await fetch(`/projects/${this.project.id}/file?path=${encodeURIComponent(path)}`).catch(() => null);
		const file = response?.ok ? ((await response.json()) as { content?: string; binary: boolean; lines?: CodeLine[] }) : null;
		if (path !== this.codePath) return;
		this.codeBinary = file?.binary ?? false;
		this.codeText = file && !file.binary ? (file.content ?? '') : null;
		this.codeLines = file?.lines ?? null;
	}
	saveFile = async (path: string, content: string): Promise<boolean> => {
		this.codeSaving = true;
		try {
			const response = await fetch(`/projects/${this.project.id}/file`, {
				method: 'PUT',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ path, content })
			}).catch(() => null);
			if (!response?.ok) return false;
			const saved = (await response.json().catch(() => null)) as { lines?: CodeLine[] } | null;
			if (this.codePath === path) {
				this.codeText = content;
				this.codeBinary = false;
				this.codeLines = saved?.lines ?? null;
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
		}
	};
	readonly buildingOrPublished = $derived(Boolean(this.liveUrl || (this.deploy?.publishes && this.deploy.publishes.length > 0) || this.project.status === 'building' || this.sandboxPhase === 'running'));
	readonly paneViews = $derived<PaneView[]>(['preview', 'design', 'code', ...(this.sandboxOn ? (['terminal'] as const) : [])]);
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
					},
					immediate,
				);
			}
		}
	};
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
		if (this.handleToolbarMessage(raw)) return;
		const msg = raw as { type?: unknown; scrollX?: unknown; scrollY?: unknown; path?: unknown; rx?: unknown; ry?: unknown; force?: unknown };
		if (msg.type !== 'nomi:preview-state') return;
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

	// ── Live preview toolbar (T / S / D / C) ──────────────────────────────────────────────────
	toolbarMode = $state<ToolbarMode>('browse');
	comments = $state<PreviewComment[]>([]);
	commentsLoading = $state(false);
	commentsError = $state<string | null>(null);
	commentsLoaded = $state(false);
	pendingPin = $state<CommentPinPayload | null>(null);
	selectedCommentId = $state<string | null>(null);
	pendingAttachments = $state<{ id: string; files: File[]; text?: string } | null>(null);
	#attachmentSeq = 0;

	readonly currentPreviewPath = $derived(normalizeRoutePath(this.previewFocus.path));
	readonly openCommentsCount = $derived(this.comments.filter((c) => !c.parent_id && c.status === 'open').length);

	setToolbarMode = (mode: ToolbarMode) => {
		this.toolbarMode = mode;
		if (mode !== 'comment') {
			this.pendingPin = null;
			this.selectedCommentId = null;
		} else if (!this.commentsLoaded && !this.commentsLoading) {
			void this.loadComments();
		}
	};

	handleToolbarMessage = (raw: unknown): boolean => {
		const selected = parseElementSelected(raw);
		if (selected) {
			this.quote = {
				file: selected.designId ?? selected.tag,
				range: selected.selector,
				snippet: selected.textSnippet,
				text: formatElementContext(selected),
			};
			this.workspaceView = 'chat';
			this.toolbarMode = 'browse';
			return true;
		}
		const edited = parseTextEdited(raw);
		if (edited) {
			this.quote = {
				file: edited.designId ?? 'text',
				range: edited.selector,
				snippet: `${edited.before} → ${edited.after}`,
				text: formatTextEditPrompt(edited),
			};
			this.workspaceView = 'chat';
			this.toolbarMode = 'browse';
			return true;
		}
		const pin = parseCommentPin(raw);
		if (pin) {
			this.selectedCommentId = null;
			this.pendingPin = pin;
			if (!this.commentsLoaded && !this.commentsLoading) void this.loadComments();
			return true;
		}
		return false;
	};

	loadComments = async () => {
		if (this.commentsLoading) return;
		this.commentsLoading = true;
		this.commentsError = null;
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/comments`).catch(() => null);
		this.commentsLoading = false;
		if (!response?.ok) {
			this.commentsError = 'Could not load comments. Please try again.';
			return;
		}
		const body = (await response.json().catch(() => null)) as { comments?: PreviewComment[] } | null;
		this.comments = Array.isArray(body?.comments) ? body.comments : [];
		this.commentsLoaded = true;
	};

	createComment = async (input: {
		parent_id?: string;
		route_path: string;
		selector?: string;
		design_id?: string;
		x_pct?: number;
		y_pct?: number;
		body: string;
	}): Promise<boolean> => {
		const response = await fetch(`/projects/${encodeURIComponent(this.project.id)}/comments`, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify(input),
		}).catch(() => null);
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: 'Could not save comment. Please try again.' });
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
			toasts.show({ kind: 'error', title: 'Could not update comment. Please try again.' });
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
			toasts.show({ kind: 'error', title: 'Could not delete comment. Please try again.' });
			return;
		}
		this.comments = this.comments.filter((c) => c.id !== commentId && c.parent_id !== commentId);
		if (this.selectedCommentId === commentId) this.selectedCommentId = null;
	};

	sendDrawingToKoda = (file: File) => {
		this.#attachmentSeq += 1;
		this.pendingAttachments = {
			id: `draw-${this.#attachmentSeq}-${Date.now()}`,
			files: [file],
			text: `Please update the preview (${this.currentPreviewPath}) based on the attached annotated screenshot.`,
		};
		this.workspaceView = 'chat';
		this.toolbarMode = 'browse';
	};

	sendCommentToKoda = (thread: CommentThread) => {
		const route = normalizeRoutePath(thread.root.route_path);
		this.quote = {
			file: `Comment #${thread.number}`,
			range: route,
			snippet: thread.root.body,
			text: formatCommentPrompt(thread),
		};
		this.workspaceView = 'chat';
		this.selectedCommentId = null;
		this.toolbarMode = 'browse';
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
				if (response?.ok) this.asks = ((await response.json()) as { asks: QueuedAsk[] }).asks;
			} while (this.#queueAgain);
			this.#readingQueue = null;
		})();
		return this.#readingQueue;
	}
	readonly viewer = $derived(this.deploy?.role === 'viewer');
	readonly line = $derived(askLine(this.asks));
	readonly movable = $derived(this.viewer ? -1 : movableAsk(this.asks));
	async letFirst(index: number) {
		const ask = this.asks[index];
		if (!ask) return;
		const response = await fetch(`/projects/${this.project.id}/queue/${encodeURIComponent(ask.id)}`, { method: 'POST' }).catch(() => null);
		const body = response ? ((await response.json().catch(() => null)) as { asks?: QueuedAsk[]; message?: string } | null) : null;
		if (response?.ok && body?.asks) return void (this.asks = body.asks);
		toasts.show({ kind: 'error', title: m.queue_move_failed(), detail: body?.message || undefined });
		void this.loadQueue();
	}
	async removeAsk(index: number) {
		const ask = this.asks[index];
		if (!ask || ask.state === 'running' || this.viewer) return;
		const response = await fetch(`/projects/${this.project.id}/queue/${encodeURIComponent(ask.id)}`, { method: 'DELETE' }).catch(() => null);
		const body = response ? ((await response.json().catch(() => null)) as { asks?: QueuedAsk[]; message?: string } | null) : null;
		if (response?.ok && body?.asks) return void (this.asks = body.asks);
		toasts.show({ kind: 'error', title: m.queue_remove_failed(), detail: body?.message || undefined });
		void this.loadQueue();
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
}
