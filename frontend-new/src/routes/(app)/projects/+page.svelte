<script lang="ts">
	import {
		Activity,
		ArrowDownAZ,
		ArrowLeft,
		ArrowUpDown,
		ArrowUpRight,
		Building2,
		Calendar,
		CalendarCheck,
		Check,
		ChevronDown,
		CircleAlert,
		CircleCheck,
		Clapperboard,
		Clock,
		Copy,
		Download,
		Ellipsis,
		PanelLeftOpen,
		ExternalLink,
		FileText,
		FolderInput,
		FolderPlus,
		FolderSearch,
		Globe,
		MessageCircle,
		Pencil,
		Plus,
		Presentation,
		Search,
		SearchX,
		Send,
		Settings,
		Share2,
		Store,
		Trash2,
		Wrench,
		X,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { madeFacts, type MadeSummary } from '$lib/projects/made';
	import { onMount, tick } from 'svelte';
	import { goto, invalidate } from '$app/navigation';
	import { refreshInBackground } from '$lib/navigation/refresh';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { pageAction } from '$lib/pageAction';
	import { filterCounts, projectCards, runningFor, visibleCards, type ProjectCardData } from '$lib/projects/list';
	import { alertTitle, databaseName, detailLine, liveLine, moveTargets, panelParts, projectChats, took } from '$lib/projects/about';
	import type { DeployOverview } from '$lib/adapters/api';
	import type { MoveChoices, ProjectAbout } from '$lib/server/projects';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import ProjectPageHeader from '$lib/ds/projects/ProjectPageHeader.svelte';
	import ProjectComposer from '$lib/ds/projects/ProjectComposer.svelte';
	import ProjectToolbar, { type ProjectFilter } from '$lib/ds/projects/ProjectToolbar.svelte';
	import type { ProjectSort } from '$lib/ds/projects/SortMenu.svelte';
	import ProjectCard from '$lib/ds/projects/ProjectCard.svelte';
	import type { ProjectActions } from '$lib/ds/projects/ProjectCardMenu.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import { phoneScreen } from '$lib/ds/shells/phoneScreen.svelte';
	import ProjectCardLoading from '$lib/ds/projects/ProjectCardLoading.svelte';
	import ProjectEmpty from '$lib/ds/projects/ProjectEmpty.svelte';
	import FirstProject from '$lib/ds/projects/FirstProject.svelte';
	import LoadError from '$lib/ds/projects/LoadError.svelte';
	import ProjectDialog from '$lib/ds/projects/ProjectDialog.svelte';
	import StopDialog from '$lib/ds/projects/StopDialog.svelte';
	import DeployDialog from '$lib/ds/projects/DeployDialog.svelte';
	import ProjectMoveDialog, { type MoveTarget } from '$lib/ds/projects/ProjectMoveDialog.svelte';
	import ProjectDetailPanel from '$lib/ds/projects/ProjectDetailPanel.svelte';
	import AskField from '$lib/ds/projects/AskField.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import V4Button from '$lib/ui/primitives/Button.svelte';
	import V4Dialog from '$lib/ui/primitives/Dialog.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import ChatWorkspaceShell from '../ChatWorkspaceShell.svelte';

	// Projects (App / Projects JyWON): the projects of the workspace they come from. The composer
	// starts one (its chat opens with Koda on it); the toolbar filters, finds and sorts; each card
	// says where the project is and carries its one next action (Flow / Projects — Act from the card
	// syolc): Stop while Koda works (asked first), Resume once stopped, Deploy for a draft (its
	// facts first; the card then follows the publish to live). Its menu (Card menu M9O0iU) opens,
	// visits, moves it to another workspace, exports, deletes (asked first), and opens the
	// workspace's own Share, Settings and Take down. Selecting a card shows it in the detail panel
	// (Detail panel pgSon): what's in it, its chats, and asking Koda for a change; × or Escape closes
	// it. Before any project, the starters fill the composer; before a workspace is chosen, the page
	// asks for one; when the list can't be read it says so with Retry, and the composer still works
	// (Loading, offline & errors c6fFB). Left out (AGENTS.md §9, BACKEND_TODO.md): Community,
	// importing, rename and duplicate, failed and down states, and the panel's picture of the app.
	let { data } = $props();

	const PATH = '/projects';
	let now = $state(new Date());
	// Projects with a publish started here, and since when: the card follows it until it's done.
	let deploying = $state<Record<string, string>>({});
	const active = $derived(new Set(data.chats.filter((chat) => chat.own && chat.active).map((chat) => chat.id)));
	const cards = $derived(projectCards(data.list?.projects ?? [], now, { active, deploying, publishing: data.publishing === true }));
	let filter = $state<ProjectFilter>('all');
	let query = $state('');
	let sort = $state<ProjectSort>('updated');
	const shown = $derived(visibleCards(cards, filter, query, sort));
	const counts = $derived(filterCounts(cards));

	const orgId = $derived(data.list?.org_id ?? page.data.workspaces?.find((workspace: { chosen: boolean }) => workspace.chosen)?.id ?? null);
	const workspaceName = $derived(page.data.workspaces?.find((workspace: { id: string }) => workspace.id === orgId)?.name ?? '');
	const canMove = $derived((page.data.workspaces?.length ?? 0) > 1);
	// Each tab's own empty state (App / Projects → Empty / Tab eI37L draws Needs you's).
	const TAB_EMPTY: Record<ProjectFilter, { title: () => string; body: () => string }> = {
		all: { title: m.projects_tab_empty_title, body: m.projects_tab_empty_body },
		live: { title: m.projects_live_empty_title, body: m.projects_live_empty_body },
		building: { title: m.projects_building_empty_title, body: m.projects_building_empty_body },
		attention: { title: m.projects_attention_empty_title, body: m.projects_attention_empty_body },
	};

	// Back from a project deleted or moved away in its workspace: say so, then tidy the address.
	onMount(() => {
		const deleted = page.url.searchParams.get('deleted');
		const moved = page.url.searchParams.get('moved');
		const openNew = page.url.searchParams.get('new');
		if (openNew === '1' && phone.current) {
			phoneSheet = { kind: 'new' };
			void goto(PATH, { replaceState: true, noScroll: true, keepFocus: true });
			return;
		}
		if (!deleted && !moved) return;
		toasts.show({ kind: 'success', title: deleted ? m.projects_deleted({ name: deleted }) : m.projects_moved({ name: moved ?? '' }) });
		void goto(PATH, { replaceState: true, noScroll: true, keepFocus: true });
	});

	// While Koda works on a card or a publish runs, the page looks again: every 3 s for a publish
	// (its time runs on the card), every 5 s for the list while a card shows Koda at work.
	onMount(() => {
		let beats = 0;
		const timer = setInterval(() => {
			beats += 1;
			const ids = Object.keys(deploying);
			if (ids.length) now = new Date();
			if (document.visibilityState !== 'visible') return;
			if (ids.length && beats % 3 === 0) for (const id of ids) void followDeploy(id);
			if (beats % 5 === 0 && cards.some((card) => card.next === 'stop')) void refreshInBackground('app:projects');
		}, 1000);
		return () => clearInterval(timer);
	});

	let description = $state('');
	let starting = $state(false);
	// The kind of project the composer starts (Web app · Presentation · Video).
	let newKind = $state<'web' | 'presentation' | 'video'>('web');
	async function build(text: string, seo?: import('$lib/adapters/api').ProjectSeoInput, bannerFile?: File | null, includeAdmin?: boolean) {
		if (starting) return;
		starting = true;
		const fields: Record<string, string | Blob> = { description: text, org: orgId ?? '', kind: newKind };
		if (includeAdmin) fields.include_admin = 'true';
		if (seo?.title) fields.seo_title = seo.title;
		if (seo?.description) fields.seo_description = seo.description;
		if (seo?.og_title) fields.seo_og_title = seo.og_title;
		if (seo?.og_description) fields.seo_og_description = seo.og_description;
		if (seo?.og_image_url) fields.seo_og_image_url = seo.og_image_url;
		if (seo?.twitter_card) fields.seo_twitter_card = seo.twitter_card;
		if (bannerFile) fields.seo_banner = bannerFile;
		const result = await pageAction(PATH, 'start', fields);
		starting = false;
		if (!result.ok && result.message) toasts.show({ kind: 'error', title: m.projects_start_failed(), detail: result.message });
	}

	const starters = [
		{ icon: CalendarCheck, label: m.projects_starter_booking(), meta: m.projects_starter_app_db() },
		{ icon: Store, label: m.projects_starter_warung(), meta: m.projects_starter_app_db() },
		{ icon: FileText, label: m.projects_starter_portfolio(), meta: m.projects_starter_site() },
	].map((starter) => ({ ...starter, onpick: (label: string) => (description = label) }));

	// The list couldn't be read: Retry shows the cards' places while it's read again.
	let retrying = $state(false);
	async function retry() {
		retrying = true;
		await invalidate('app:projects');
		retrying = false;
	}
	const failedAt = $derived(data.failure ? new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hour12: false }).format(new Date(data.failure.at)) : '');

	// An action that didn't go through says why; an empty message is a sign-in being renewed, said nothing of.
	function failed(message: string | undefined, title = m.action_failed()) {
		if (message === '') return;
		toasts.show({ kind: 'error', title, ...(message && message !== title && { detail: message }) });
	}

	// The detail panel: what's in the selected project, read when it's selected.
	let selectedId = $state<string | null>(null);
	// A selected presentation's facts (its slides, versions and files), read when it's picked.
	let made = $state<{ id: string; facts: ReturnType<typeof madeFacts> } | null>(null);
	$effect(() => {
		const card = selected;
		if (!card || card.kind !== 'presentation' || made?.id === card.id) return;
		const id = card.id;
		void fetch(`/projects/${encodeURIComponent(id)}/summary`)
			.then((response) => (response.ok ? (response.json() as Promise<MadeSummary>) : null))
			.then((summary) => {
				if (summary) made = { id, facts: madeFacts(summary) };
			})
			.catch(() => {});
	});
	const selected = $derived(cards.find((card) => card.id === selectedId) ?? null);
	let about = $state<Record<string, ProjectAbout | null>>({});
	async function readAbout(id: string): Promise<ProjectAbout | null> {
		const response = await fetch(`/projects/${id}/about`).catch(() => null);
		const read = response?.ok ? ((await response.json()) as ProjectAbout) : null;
		about[id] = read;
		return read;
	}
	function select(card: ProjectCardData) {
		selectedId = card.id;
		asking = false;
		if (!(card.id in about)) void readAbout(card.id);
	}
	// On a desktop wide enough for the list and the panel, the first project shows in it, as drawn.
	onMount(() => {
		if (window.matchMedia('(min-width: 80rem)').matches && shown[0]) select(shown[0]);
	});
	function closePanel() {
		const id = selectedId;
		selectedId = null;
		asking = false;
		if (id) void tick().then(() => document.querySelector<HTMLElement>(`[data-project="${id}"] h3 button`)?.focus());
	}
	function onkeydown(event: KeyboardEvent) {
		if (event.key !== 'Escape' || !selectedId || event.defaultPrevented || document.querySelector('dialog[open]')) return;
		if (asking) asking = false;
		else closePanel();
	}

	// Asking from the panel (step 2): the change goes to Koda in the project's chat; the card shows the work.
	let asking = $state(false);
	let question = $state('');
	async function startAsking() {
		asking = true;
		await tick();
		document.querySelector<HTMLTextAreaElement>('[data-asking] textarea')?.focus();
	}
	async function sendAsk(card: ProjectCardData, text: string) {
		asking = false;
		const result = await pageAction(PATH, 'ask', { session: card.sessionId, text });
		if (!result.ok) return failed(result.message);
		await invalidate('app:projects');
	}

	// Stop (step 1): asked first; the toast offers Resume.
	let stopOpen = $state(false);
	let stopCard = $state<ProjectCardData | null>(null);
	async function stop(card: ProjectCardData) {
		const result = await pageAction(PATH, 'stop', { session: card.sessionId });
		if (!result.ok) return failed(result.message);
		toasts.show({ kind: 'info', title: m.projects_stopped_toast({ name: card.name }), detail: m.projects_stopped_toast_detail(), action: { label: m.projects_action_resume(), onclick: () => void resume(card) } });
		await invalidate('app:projects');
	}
	async function resume(card: ProjectCardData) {
		const result = await pageAction(PATH, 'resume', { session: card.sessionId });
		if (!result.ok) return failed(result.message);
		await invalidate('app:projects');
	}

	// Deploy (steps 6–8): its facts first, then the card follows the publish until it's live.
	let deployOpen = $state(false);
	let deployCard = $state<ProjectCardData | null>(null);
	let deployData = $state('');
	let started: Record<string, number> = {};
	async function askDeploy(card: ProjectCardData) {
		const read = card.id in about ? about[card.id] : await readAbout(card.id);
		const database = read?.database;
		deployData = database === null || database === undefined ? m.projects_part_unknown() : (databaseName(database) ?? m.projects_data_none());
		deployCard = card;
		deployOpen = true;
	}
	async function deploy(card: ProjectCardData) {
		const result = await pageAction(PATH, 'deploy', { id: card.id });
		if (!result.ok) return failed(result.message, m.deploy_couldnt_start());
		started[card.id] = Date.now();
		deploying[card.id] = new Date().toISOString();
	}
	async function followDeploy(id: string) {
		const card = cards.find((one) => one.id === id);
		const response = await fetch(`/projects/${id}/deploy`).catch(() => null);
		if (!card || !response?.ok) return;
		const overview = (await response.json()) as DeployOverview;
		const since = (started[id] ?? 0) - 5000;
		const run = overview.publishes.find((one) => one.environment === 'production' && Date.parse(one.created_at) >= since);
		if (!run || run.status === 'running' || overview.backend_setup) {
			if (run) deploying[id] = run.created_at;
			return;
		}
		delete deploying[id];
		delete started[id];
		if (run.status === 'succeeded') {
			const host = (overview.url ?? run.url ?? '').replace(/^https?:\/\//, '').replace(/\/+$/, '');
			const time = run.finished_at ? took(Math.max(0, Math.round((Date.parse(run.finished_at) - Date.parse(run.created_at)) / 1000))) : runningFor(run.created_at, new Date());
			toasts.show({
				kind: 'success',
				title: m.projects_live_toast({ name: card.name }),
				detail: m.projects_live_toast_detail({ url: host, time }),
				...(host && { action: { label: m.projects_copy_url(), onclick: () => void navigator.clipboard?.writeText(`https://${host}`).then(() => toasts.show({ kind: 'success', title: m.projects_url_copied() })) } }),
			});
		} else {
			failed(run.error ?? undefined, m.projects_deploy_failed_toast({ name: card.name }));
		}
		delete about[id];
		await invalidate('app:projects');
	}

	// Move (step 5): the workspaces it can go to; picking one and Move project moves it at once.
	let moveOpen = $state(false);
	let moveCard = $state<ProjectCardData | null>(null);
	let moveChoices = $state<MoveTarget[]>([]);
	let moveValue = $state<string>();
	async function askMove(card: ProjectCardData) {
		const response = await fetch(`/projects/${card.id}/move`).catch(() => null);
		if (!response?.ok) return failed(undefined);
		const choices = (await response.json()) as MoveChoices;
		moveChoices = moveTargets(choices);
		moveValue = undefined;
		moveCard = card;
		moveOpen = true;
	}
	async function move(card: ProjectCardData, target: string) {
		const workspace = moveChoices.find((one) => one.id === target)?.name ?? '';
		const result = await pageAction(PATH, 'move', { id: card.id, target, name: card.name });
		if (!result.ok) return failed(result.message);
		if (selectedId === card.id) selectedId = null;
		toasts.show({ kind: 'success', title: m.projects_moved_to({ name: card.name, workspace }) });
		await invalidate('app:projects');
	}

	let deleting = $state<ProjectCardData | null>(null);
	let deleteConfirm = $state('');
	$effect(() => {
		if (!deleting) deleteConfirm = '';
	});
	let busy = $state(false);
	async function remove() {
		if (!deleting) return;
		busy = true;
		const name = deleting.name;
		const id = deleting.id;
		const result = await pageAction(PATH, 'delete', { id });
		busy = false;
		if (!result.ok) return failed(result.message);
		deleting = null;
		if (selectedId === id) selectedId = null;
		toasts.show({ kind: 'success', title: m.projects_deleted({ name }) });
		await invalidate('app:projects');
	}

	// What needs the person: Answer opens the project's chat where Koda waits; Fix and Check say it
	// to Koda there, and the toast leads to it.
	async function askKoda(card: ProjectCardData, what: 'fix' | 'check') {
		const result = await pageAction(PATH, what, { session: card.sessionId });
		if (!result.ok) return failed(result.message);
		toasts.show({ kind: 'success', title: m.projects_asked_koda({ name: card.name }), action: { label: m.projects_action_open(), onclick: () => void goto(card.href) } });
		await invalidate('app:projects');
	}

	// Rename (F2 or the menu) on the card itself, and Duplicate (⌘D or the menu).
	let renamingId = $state<string | null>(null);
	async function rename(card: ProjectCardData, name: string) {
		const wanted = name.trim();
		renamingId = null;
		if (!wanted || wanted === card.name) return;
		const result = await pageAction(PATH, 'rename', { id: card.id, name: wanted });
		if (!result.ok) return failed(result.message);
		toasts.show({ kind: 'success', title: m.projects_renamed({ name: wanted }) });
		await invalidate('app:projects');
	}
	async function duplicate(card: ProjectCardData) {
		const result = await pageAction(PATH, 'duplicate', { id: card.id });
		if (!result.ok) return failed(result.message);
		const copy = String(result.data.duplicated ?? '');
		toasts.show({ kind: 'success', title: m.projects_duplicated({ name: card.name }), ...(copy && { action: { label: m.projects_duplicate_open(), onclick: () => void goto(`/projects/${copy}`) } }) });
		await invalidate('app:projects');
	}

	function action(card: ProjectCardData): (() => void) | undefined {
		if (card.next === 'stop')
			return () => {
				stopCard = card;
				stopOpen = true;
			};
		if (card.next === 'resume') return () => void resume(card);
		if (card.next === 'deploy') return () => void askDeploy(card);
		if (card.next === 'answer') return () => void goto(card.href);
		if (card.next === 'fix' || card.next === 'check') {
			const what = card.next;
			return () => void askKoda(card, what);
		}
		return undefined;
	}
	const workspace = (card: ProjectCardData, open: string) => () => goto(`${card.href}?open=${open}`);
	/** What a card's menu (a desktop) or its sheet (a phone) can do to it. */
	function cardActions(card: ProjectCardData): ProjectActions {
		return {
			onopen: () => goto(card.href),
			...(card.url && { onvisit: () => window.open(`https://${card.url}`, '_blank', 'noopener') }),
			onrename: () => (renamingId = card.id),
			onduplicate: () => void duplicate(card),
			...(canMove && { onmove: () => void askMove(card) }),
			...(card.liveUrl && { onshare: workspace(card, 'share') }),
			onexport: workspace(card, 'export'),
			onsettings: workspace(card, 'settings'),
			...(card.url && { ontakedown: workspace(card, 'takedown') }),
			ondelete: () => (deleting = card),
		};
	}

	const phoneGuess = () => Boolean(page.data.phone);
	const phone = phoneView(phoneGuess());
	let drawerOpen = $state(false);
	type PhoneSheet =
		| { kind: 'card'; card: ProjectCardData }
		| { kind: 'rename'; card: ProjectCardData }
		| { kind: 'new' }
		| { kind: 'sort' }
		| { kind: 'workspace' };
	let phoneSheet = $state<PhoneSheet | null>(null);
	let renameDraft = $state('');
	const screen = phoneScreen();
	$effect(() => {
		screen.inside = phone.current && selectedId !== null;
		return () => (screen.inside = false);
	});
	function openCardSheet(card: ProjectCardData) {
		phoneSheet = { kind: 'card', card };
		if (!(card.id in about)) void readAbout(card.id);
	}
	const sheetClosed = (kind: PhoneSheet['kind']) => () => phoneSheet?.kind === kind && (phoneSheet = null);
	const phoneCounts = $derived(filterCounts(cards, query));
	const filterOptions = $derived([
		...(phoneCounts.attention > 0 ? [{ value: 'attention', label: m.projects_phone_needs_you(), count: phoneCounts.attention }] : []),
		{ value: 'all', label: m.projects_filter_all(), count: phoneCounts.all },
		{ value: 'live', label: m.projects_filter_live(), count: phoneCounts.live },
		{ value: 'building', label: m.projects_filter_building(), count: phoneCounts.building },
		...(phoneCounts.attention > 0 ? [] : [{ value: 'attention', label: m.projects_phone_needs_you(), count: phoneCounts.attention }]),
	]);
	const workspaceHref = $derived(orgId ? `/settings/workspaces/${orgId}` : null);
	type WorkspaceRow = { id: string; name: string; meta: string; chosen: boolean };
	const SORT_ICON = { updated: Clock, status: CircleAlert, name: ArrowDownAZ, created: Calendar } as const;
	const PHONE_SORTS: { value: ProjectSort; label: () => string }[] = [
		{ value: 'updated', label: m.projects_sort_updated },
		{ value: 'status', label: m.projects_phone_sort_status },
		{ value: 'name', label: m.projects_phone_sort_name },
		{ value: 'created', label: m.projects_sort_created },
	];
	const workspaces = $derived((page.data.workspaces ?? []) as WorkspaceRow[]);
	async function chooseWorkspace(id: string) {
		const name = workspaces.find((one) => one.id === id)?.name ?? '';
		const response = await fetch('/preferences/project-org', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ org_id: id }) }).catch(() => null);
		if (!response?.ok) return void toasts.show({ kind: 'error', title: m.workspace_choose_failed() });
		await Promise.all([invalidate('app:shell'), invalidate('app:projects')]);
		toasts.show({ kind: 'success', title: m.workspace_chosen({ name }) });
	}
	function cardBadgeTone(status: ProjectCardData['status']): 'accent' | 'warn' | 'danger' | 'neutral' {
		if (status === 'live') return 'accent';
		if (status === 'building' || status === 'attention') return 'warn';
		if (status === 'failed' || status === 'down') return 'danger';
		return 'neutral';
	}
	function cardStatusText(card: ProjectCardData): string {
		if (card.statusLabel) return card.statusLabel;
		if (card.status === 'live') return m.projects_filter_live();
		if (card.status === 'building') return m.projects_filter_building();
		if (card.status === 'attention') return m.projects_phone_needs_you();
		if (card.status === 'failed') return 'Needs fix';
		if (card.status === 'down') return m.projects_status_down();
		if (card.status === 'stopped') return 'Paused';
		return 'Draft';
	}
	function cardActionLabel(card: ProjectCardData): string {
		if (card.next === 'stop') return m.reply_stop();
		if (card.next === 'resume') return 'Resume';
		if (card.next === 'deploy') return 'Publish';
		if (card.next === 'answer') return m.projects_action_answer();
		if (card.next === 'fix') return m.projects_action_fix();
		if (card.next === 'check') return m.projects_action_check();
		return m.projects_action_open();
	}
</script>

<svelte:head><title>{m.nav_projects()} · {m.app_name()}</title></svelte:head>
<svelte:window {onkeydown} />

{#if phone.current}
	<ChatWorkspaceShell
		theme={data.theme}
		personName={data.person.name}
		recents={data.recents}
		unread={data.unread}
		usage={data.usage}
		crew={data.crew.rows}
		bind:drawerOpen
	>
		{#if selected}
			{@render phoneDetail(selected)}
		{:else}
			<div class="mp-root">
				<header class="mp-head">
					<button
						type="button"
						class="mp-glass"
						aria-label="Open navigation menu"
						onclick={() => (drawerOpen = true)}
					>
						<Icon icon={PanelLeftOpen} size={18} />
						{#if data.unread > 0}
							<span class="mp-dot" aria-label="{data.unread} unread"></span>
						{/if}
					</button>

					{#if workspaces.length > 0}
						<button
							type="button"
							class="mp-ws-pill"
							aria-label={m.projects_phone_workspace({ name: workspaceName || 'Workspace' })}
							onclick={() => (phoneSheet = { kind: 'workspace' })}
						>
							<span class="mp-ws-dot" aria-hidden="true"></span>
							<span class="mp-ws-name">{workspaceName || m.nav_projects()}</span>
							<Icon icon={ChevronDown} size={13} />
						</button>
					{:else}
						<h1 class="mp-title">{m.nav_projects()}</h1>
					{/if}

					<div class="mp-head-acts">
						{#if orgId && cards.length > 0}
							<button
								type="button"
								class="mp-glass"
								aria-label={m.projects_phone_sort()}
								onclick={() => (phoneSheet = { kind: 'sort' })}
							>
								<Icon icon={ArrowUpDown} size={16} />
							</button>
						{/if}
						{#if orgId}
							<button
								type="button"
								class="mp-glass mp-glass-accent"
								aria-label={m.projects_phone_new()}
								onclick={() => (phoneSheet = { kind: 'new' })}
							>
								<Icon icon={Plus} size={18} />
							</button>
						{/if}
					</div>
				</header>

				<div class="mp-scroll" data-nv-scroll data-has-search={orgId && cards.length > 0 ? 'true' : undefined}>
					{#if workspaces.length > 0}
						<h1 class="sr-only">{m.nav_projects()}</h1>
					{/if}
					{#if orgId && cards.length > 0}
						<div class="mp-filters" role="tablist" aria-label={m.projects_filter()}>
							{#each filterOptions as opt (opt.value)}
								<button
									type="button"
									role="tab"
									aria-selected={filter === opt.value}
									class="mp-filter-pill"
									data-active={filter === opt.value}
									onclick={() => (filter = opt.value as ProjectFilter)}
								>
									<span>{opt.label}</span>
									{#if opt.count > 0}
										<span class="mp-filter-count">{opt.count}</span>
									{/if}
								</button>
							{/each}
						</div>
					{/if}

					{#if !orgId}
						<div class="mp-empty">
							<Mascot agent="koda" size={32} live />
							<p class="mp-empty-title">{m.projects_no_workspace_title()}</p>
							<p class="mp-empty-body">{m.projects_no_workspace_body()}</p>
							<V4Button variant="primary" href="/settings/workspaces">{m.projects_choose_workspace()}</V4Button>
						</div>
					{:else if retrying}
						<div class="mp-skel-list" aria-busy="true">
							{#each { length: 3 }, idx (idx)}
								<div class="mp-skel-card"></div>
							{/each}
						</div>
					{:else if !data.list}
						<div class="mp-banner-wrap">
							<StateBanner
								kind="error"
								title="Couldn’t load your apps"
								detail="Check your connection and try again."
								actionLabel={m.action_retry()}
								onAction={retry}
							/>
						</div>
					{:else if cards.length === 0}
						<div class="mp-empty">
							<Mascot agent="koda" size={32} live />
							<p class="mp-empty-title">{m.projects_phone_first_title()}</p>
							<p class="mp-empty-body">{m.projects_phone_first_body()}</p>
							<V4Button variant="primary" onclick={() => (phoneSheet = { kind: 'new' })}>
								<Icon icon={Plus} size={15} />
								<span>{m.projects_phone_new_title()}</span>
							</V4Button>
						</div>
					{:else if shown.length === 0}
						<div class="mp-empty">
							<Mascot agent="koda" size={32} live />
							<p class="mp-empty-title">{query.trim() ? m.projects_no_match_title({ query: query.trim() }) : TAB_EMPTY[filter].title()}</p>
							<p class="mp-empty-body">{query.trim() ? m.projects_no_match_body({ workspace: workspaceName }) : TAB_EMPTY[filter].body()}</p>
							{#if query.trim()}
								<V4Button variant="secondary" size="sm" onclick={() => (query = '')}>
									{m.projects_clear_search()}
								</V4Button>
							{/if}
						</div>
					{:else}
						<ul class="mp-cards">
							{#each shown as card (card.id)}
								{@const run = action(card)}
								{@const kindGlyph = card.kind === 'video' ? Clapperboard : card.kind === 'presentation' ? Presentation : Globe}
								<li data-project={card.id}>
									<article aria-label={card.name} class="mp-card">
									<div class="mp-card-top">
										<h3 class="mp-card-h3">
											<button type="button" class="mp-card-head-btn" aria-label={card.name} onclick={() => select(card)}>
												<span class="mp-card-kind" aria-hidden="true">
													<Icon icon={kindGlyph} size={16} />
												</span>
												<span class="mp-card-title-copy">
													<span class="mp-card-name">{card.name}</span>
													<span class="mp-card-meta">{card.url || card.footer}</span>
												</span>
											</button>
										</h3>
										<button
											type="button"
											class="mp-card-more"
											aria-label={`${card.name} actions`}
											onclick={() => openCardSheet(card)}
										>
											<Icon icon={Ellipsis} size={18} />
										</button>
									</div>

									{#if card.description}
										<p class="mp-card-desc">{card.description}</p>
									{/if}

									<div class="mp-card-foot">
										<Badge tone={cardBadgeTone(card.status)}>{cardStatusText(card)}</Badge>
										<div class="mp-card-acts">
											{#if run}
												<V4Button variant="secondary" size="sm" onclick={run}>
													{cardActionLabel(card)}
												</V4Button>
											{/if}
											<V4Button variant="primary" size="sm" href={card.href}>
												<span>{m.projects_action_open()}</span>
												<Icon icon={ArrowUpRight} size={13} />
											</V4Button>
										</div>
									</div>
									</article>
								</li>
							{/each}
						</ul>
					{/if}
				</div>

				{#if orgId && cards.length > 0}
					<div class="mp-bottom-dock">
						<label class="mp-bottom-pill">
							<Icon icon={Search} size={16} />
							<input
								bind:value={query}
								type="search"
								enterkeyhint="search"
								placeholder={m.projects_search()}
								aria-label={m.projects_search()}
								class="outline-none"
							/>
							{#if query}
								<button type="button" class="mp-clear" aria-label="Clear search" onclick={() => (query = '')}>
									<Icon icon={X} size={14} />
								</button>
							{/if}
						</label>
					</div>
				{/if}
			</div>
		{/if}
		{@render phoneSheets()}
	</ChatWorkspaceShell>
{:else}
<div class="flex h-full">
	<div class="min-w-0 flex-1 overflow-y-auto">
		<div class="flex flex-col gap-6 px-4 pt-8 pb-6 lg:px-8">
			<ProjectPageHeader />
			{#if !orgId}
				<ProjectEmpty
					icon={Building2}
					title={m.projects_no_workspace_title()}
					body={m.projects_no_workspace_body()}
					action={{ label: m.projects_choose_workspace(), onclick: () => goto('/settings/workspaces') }}
				/>
			{:else}
				<ProjectComposer bind:value={description} bind:kind={newKind} domain={data.list?.base_domain ?? ''} onbuild={build} />
				{#if retrying}
					<ul class="flex flex-wrap gap-4">
						{#each { length: 4 }, index (index)}<li><ProjectCardLoading /></li>{/each}
					</ul>
				{:else if !data.list}
					<LoadError reason={m.projects_load_failed_reason({ status: data.failure?.status ?? 503, time: failedAt })} onretry={retry} />
				{:else if cards.length}
					<ProjectToolbar {counts} bind:filter bind:query bind:sort />
					{#if shown.length}
						<ul class="flex flex-wrap gap-4">
							{#each shown as card (card.id)}
								<li data-project={card.id}>
									<ProjectCard
										kind={card.kind}
										name={card.name}
										description={card.description}
										tone={card.tone}
										status={card.status}
										statusLabel={card.statusLabel}
										meta={card.meta}
										detail={card.detail}
										url={card.url}
										footer={card.footer}
										href={card.href}
										questions={card.questions}
										onaction={action(card)}
										renaming={renamingId === card.id}
										onrename={(name) => void rename(card, name)}
										oncancelrename={() => (renamingId = null)}
										selected={card.id === selectedId}
										onselect={() => select(card)}
										actions={cardActions(card)}
									/>
								</li>
							{/each}
						</ul>
					{:else if query.trim()}
						<ProjectEmpty
							icon={SearchX}
							title={m.projects_no_match_title({ query: query.trim() })}
							body={m.projects_no_match_body({ workspace: workspaceName })}
							action={{ label: m.projects_clear_search(), onclick: () => (query = '') }}
						/>
					{:else}
						<ProjectEmpty icon={FolderSearch} title={TAB_EMPTY[filter].title()} body={TAB_EMPTY[filter].body()} />
					{/if}
				{:else}
					<FirstProject {starters} />
				{/if}
			{/if}
		</div>
	</div>
	{@render detailPanel()}
</div>
{/if}

{#snippet phoneDetail(card: ProjectCardData)}
	{@const read = about[card.id]}
	{@const broke = card.status === 'failed' || card.status === 'down' || card.status === 'attention'}
	{@const run = action(card)}
	{@const parts = panelParts(card, read)}
	{@const partRows = [
		{ label: m.projects_part_code(), value: parts.code },
		{ label: m.projects_part_url(), value: parts.url },
		{ label: m.projects_part_data(), value: parts.data },
		{ label: m.projects_part_deploys(), value: parts.deploys },
		{ label: m.projects_part_members(), value: parts.members },
	]}
	{@const chats = projectChats(data.chats, card, now)}
	<section class="mp-root" aria-label={card.name}>
		<header class="mp-head">
			<button type="button" class="mp-glass" aria-label={m.nav_projects()} onclick={closePanel}>
				<Icon icon={ArrowLeft} size={18} />
			</button>
			<div class="mp-det-pill">
				<h1 class="mp-det-name">{card.name}</h1>
				<span class="mp-det-sub">{detailLine(card, read, now)}</span>
			</div>
			<button
				type="button"
				class="mp-glass"
				aria-label={`${card.name} actions`}
				onclick={() => (phoneSheet = { kind: 'card', card })}
			>
				<Icon icon={Ellipsis} size={18} />
			</button>
		</header>

		<div class="mp-scroll mp-scroll-det" data-nv-scroll>
			{#if broke && card.status === 'attention'}
				<div class="mp-attn-banner" role="status">
					<div class="mp-attn-copy">
						<p class="mp-attn-title">
							{card.statusLabel ?? (card.questions === 1 ? m.projects_status_question() : m.projects_status_questions({ count: card.questions ?? 0 }))}
						</p>
						{#if card.detail}
							<p class="mp-attn-detail">{card.detail}</p>
						{/if}
					</div>
					{#if run}
						<V4Button variant="primary" size="sm" onclick={run}>{m.projects_action_answer()}</V4Button>
					{/if}
				</div>
			{:else if broke}
				<StateBanner
					kind="error"
					title={card.statusLabel ?? (card.status === 'failed' ? alertTitle(card, read) : m.projects_status_down())}
					detail={card.detail ?? ''}
					actionLabel={run ? (card.status === 'failed' ? m.projects_action_fix() : m.projects_action_check()) : undefined}
					onAction={run}
				/>
			{/if}

			<div class="mp-det-actions">
				<V4Button variant="primary" href={card.href}>
					<span>{m.projects_menu_open()}</span>
					<Icon icon={ArrowUpRight} size={15} />
				</V4Button>
				{#if card.liveUrl}
					<V4Button variant="secondary" href={`https://${card.liveUrl}`}>
						<Icon icon={ExternalLink} size={14} />
						<span>Visit live</span>
					</V4Button>
				{/if}
			</div>

			<section class="mp-det-sec">
				<h2 class="mp-det-head">{m.projects_detail_parts()}</h2>
				<div class="mp-det-card">
					{#each partRows as part (part.label)}
						<div class="mp-det-row">
							<span class="mp-det-k">{part.label}</span>
							<span class="mp-det-v">{part.value}</span>
						</div>
					{/each}
				</div>
			</section>

			{#if chats.length > 0}
				<section class="mp-det-sec">
					<h2 class="mp-det-head">Chats</h2>
					<div class="mp-det-card">
						{#each chats as item (item.href)}
							<a href={item.href} class="mp-det-chat">
								<span class="mp-det-chat-title">{item.title}</span>
								<span class="mp-det-chat-when">{item.age}</span>
							</a>
						{/each}
					</div>
				</section>
			{/if}
		</div>

		<form
			class="mp-bottom-dock"
			onsubmit={(event) => {
				event.preventDefault();
				const text = question.trim();
				if (!text) return;
				question = '';
				void sendAsk(card, text);
			}}
		>
			<div class="mp-bottom-pill">
				<input
					bind:value={question}
					type="text"
					enterkeyhint="send"
					placeholder={m.projects_phone_ask()}
					aria-label={m.projects_phone_ask()}
					class="outline-none"
				/>
				<button type="submit" class="mp-ask-send" aria-label={m.composer_send()} disabled={!question.trim()}>
					<Icon icon={Send} size={15} />
				</button>
			</div>
		</form>
	</section>
{/snippet}

{#snippet phoneSheets()}
{#if phoneSheet?.kind === 'card'}
	{@const card = phoneSheet.card}
	{@const acts = cardActions(card)}
	<V4Dialog open title={card.name} subtitle={detailLine(card, about[card.id], now)} onclose={sheetClosed('card')}>
		<div class="mp-sheet-list">
			<button
				type="button"
				class="mp-sheet-row"
				onclick={() => {
					const fn = acts.onopen;
					phoneSheet = null;
					fn?.();
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={ArrowUpRight} size={18} /></span>
				<span class="mp-sheet-label">{m.projects_action_open()}</span>
			</button>
			{#if acts.onvisit}
				<button
					type="button"
					class="mp-sheet-row"
					onclick={() => {
						const fn = acts.onvisit;
						phoneSheet = null;
						fn?.();
					}}
				>
					<span class="mp-sheet-ic"><Icon icon={ExternalLink} size={18} /></span>
					<span class="mp-sheet-label">Visit live site</span>
				</button>
			{/if}
			<button
				type="button"
				class="mp-sheet-row"
				onclick={() => {
					const chosen = card;
					renameDraft = chosen.name;
					phoneSheet = { kind: 'rename', card: chosen };
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={Pencil} size={18} /></span>
				<span class="mp-sheet-label">Rename</span>
			</button>
			<button
				type="button"
				class="mp-sheet-row"
				onclick={() => {
					const fn = acts.onduplicate;
					phoneSheet = null;
					fn?.();
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={Copy} size={18} /></span>
				<span class="mp-sheet-label">Duplicate</span>
			</button>
			{#if acts.onmove}
				<button
					type="button"
					class="mp-sheet-row"
					onclick={() => {
						const fn = acts.onmove;
						phoneSheet = null;
						fn?.();
					}}
				>
					<span class="mp-sheet-ic"><Icon icon={FolderInput} size={18} /></span>
					<span class="mp-sheet-label">Move workspace</span>
				</button>
			{/if}
			{#if acts.onshare}
				<button
					type="button"
					class="mp-sheet-row"
					onclick={() => {
						const fn = acts.onshare;
						phoneSheet = null;
						fn?.();
					}}
				>
					<span class="mp-sheet-ic"><Icon icon={Share2} size={18} /></span>
					<span class="mp-sheet-label">Share</span>
				</button>
			{/if}
			<button
				type="button"
				class="mp-sheet-row"
				onclick={() => {
					const fn = acts.onexport;
					phoneSheet = null;
					fn?.();
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={Download} size={18} /></span>
				<span class="mp-sheet-label">{m.projects_menu_export()}</span>
			</button>
			<button
				type="button"
				class="mp-sheet-row"
				onclick={() => {
					const fn = acts.onsettings;
					phoneSheet = null;
					fn?.();
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={Settings} size={18} /></span>
				<span class="mp-sheet-label">Settings</span>
			</button>
			<span class="mp-sheet-div" role="separator"></span>
			<button
				type="button"
				class="mp-sheet-row mp-sheet-danger"
				onclick={() => {
					const fn = acts.ondelete;
					phoneSheet = null;
					fn?.();
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={Trash2} size={18} /></span>
				<span class="mp-sheet-label">{m.projects_delete()}</span>
			</button>
		</div>
	</V4Dialog>
{/if}

{#if phoneSheet?.kind === 'rename'}
	{@const targetCard = phoneSheet.card}
	<V4Dialog open title="Rename app" size="sm" onclose={sheetClosed('rename')}>
		<form
			class="mp-form"
			onsubmit={(event) => {
				event.preventDefault();
				const chosen = targetCard;
				const next = renameDraft.trim();
				phoneSheet = null;
				if (next) void rename(chosen, next);
			}}
		>
			<input bind:value={renameDraft} type="text" required class="mp-input outline-none" />
			<div class="mp-two-btns">
				<V4Button variant="secondary" onclick={() => (phoneSheet = null)}>{m.action_cancel()}</V4Button>
				<V4Button type="submit" variant="primary" disabled={!renameDraft.trim()}>Save</V4Button>
			</div>
		</form>
	</V4Dialog>
{/if}

<V4Dialog open={phoneSheet?.kind === 'new'} title={m.projects_phone_new_title()} subtitle={m.projects_phone_new_body()} onclose={sheetClosed('new')}>
	<form
		class="mp-form"
		onsubmit={(event) => {
			event.preventDefault();
			const text = description.trim();
			if (!text) return;
			phoneSheet = null;
			void build(text);
		}}
	>
		<div class="mp-kind-row" role="radiogroup" aria-label="App type">
			<button type="button" role="radio" aria-checked={newKind === 'web'} class="mp-kind-pill" data-active={newKind === 'web'} onclick={() => (newKind = 'web')}>
				<Icon icon={Globe} size={14} />
				<span>Web app</span>
			</button>
			<button type="button" role="radio" aria-checked={newKind === 'presentation'} class="mp-kind-pill" data-active={newKind === 'presentation'} onclick={() => (newKind = 'presentation')}>
				<Icon icon={Presentation} size={14} />
				<span>Deck</span>
			</button>
			<button type="button" role="radio" aria-checked={newKind === 'video'} class="mp-kind-pill" data-active={newKind === 'video'} onclick={() => (newKind = 'video')}>
				<Icon icon={Clapperboard} size={14} />
				<span>Video</span>
			</button>
		</div>
		<textarea
			bind:value={description}
			rows="4"
			aria-label="Describe an app to build"
			placeholder="Describe what you want your crew to build…"
			class="mp-textarea outline-none"
		></textarea>
		<V4Button type="submit" variant="primary" loading={starting} disabled={!description.trim() || starting}>
			Start building
		</V4Button>
	</form>
</V4Dialog>

<V4Dialog open={phoneSheet?.kind === 'sort'} title={m.projects_phone_sort_title()} size="sm" onclose={sheetClosed('sort')}>
	<div class="mp-sheet-list">
		{#each PHONE_SORTS as option (option.value)}
			<button
				type="button"
				class="mp-sheet-row"
				aria-pressed={option.value === sort}
				data-chosen={option.value === sort ? 'true' : undefined}
				onclick={() => {
					sort = option.value;
					phoneSheet = null;
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={SORT_ICON[option.value]} size={18} /></span>
				<span class="mp-sheet-label">{option.label()}</span>
				{#if option.value === sort}
					<span class="mp-sheet-check"><Icon icon={Check} size={16} /></span>
				{/if}
			</button>
		{/each}
	</div>
</V4Dialog>

<V4Dialog open={phoneSheet?.kind === 'workspace'} title={m.projects_phone_workspaces()} subtitle={m.projects_phone_workspaces_body()} size="sm" onclose={sheetClosed('workspace')}>
	<div class="mp-sheet-list">
		{#each workspaces as ws (ws.id)}
			<button
				type="button"
				class="mp-sheet-row"
				data-chosen={ws.id === orgId ? 'true' : undefined}
				onclick={() => {
					const chosenId = ws.id;
					phoneSheet = null;
					if (chosenId !== orgId) void chooseWorkspace(chosenId);
				}}
			>
				<span class="mp-sheet-copy">
					<span class="mp-sheet-label">{ws.name}</span>
					{#if ws.meta}<span class="mp-sheet-sub">{ws.meta}</span>{/if}
				</span>
				{#if ws.id === orgId}
					<span class="mp-sheet-check"><Icon icon={Check} size={16} /></span>
				{/if}
			</button>
		{/each}
		<span class="mp-sheet-div" role="separator"></span>
		<button
			type="button"
			class="mp-sheet-row"
			onclick={() => {
				phoneSheet = null;
				void goto('/settings/workspaces');
			}}
		>
			<span class="mp-sheet-ic"><Icon icon={Plus} size={18} /></span>
			<span class="mp-sheet-label">{m.workspace_create()}</span>
		</button>
		{#if workspaceHref}
			<button
				type="button"
				class="mp-sheet-row"
				onclick={() => {
					const href = workspaceHref;
					phoneSheet = null;
					if (href) void goto(href);
				}}
			>
				<span class="mp-sheet-ic"><Icon icon={Settings} size={18} /></span>
				<span class="mp-sheet-label">{m.projects_phone_workspace_settings()}</span>
			</button>
		{/if}
	</div>
</V4Dialog>

<V4Dialog open={stopOpen} title={m.projects_stop_title({ name: stopCard?.name ?? '' })} size="sm" onclose={() => (stopOpen = false)}>
	<p class="mp-confirm-body">{m.projects_stop_body_plain()}</p>
	{#snippet footer()}
		<div class="mp-confirm-stack">
			{#if stopCard}
				<V4Button variant="secondary" onclick={() => { const c = stopCard; stopOpen = false; if (c) workspace(c, 'export')(); }}>
					{m.projects_stop_export_first()}
				</V4Button>
			{/if}
			<V4Button variant="danger" onclick={() => { const c = stopCard; stopOpen = false; if (c) void stop(c); }}>
				{m.projects_stop_building()}
			</V4Button>
			<V4Button variant="ghost" onclick={() => (stopOpen = false)}>
				{m.projects_keep_building()}
			</V4Button>
		</div>
	{/snippet}
</V4Dialog>

<V4Dialog open={deployOpen} title={`Publish ${deployCard?.name ?? ''}`} subtitle={data.list?.base_domain ? m.projects_deploy_new_url({ domain: data.list.base_domain }) : m.projects_deploy_new_url_plain()} size="sm" onclose={() => (deployOpen = false)}>
	<p class="mp-confirm-body">{deployData || 'Ready to publish to a live link.'}</p>
	{#snippet footer()}
		<div class="mp-two-btns">
			<V4Button variant="secondary" onclick={() => (deployOpen = false)}>{m.action_cancel()}</V4Button>
			<V4Button variant="primary" onclick={() => { const c = deployCard; deployOpen = false; if (c) void deploy(c); }}>
				Publish
			</V4Button>
		</div>
	{/snippet}
</V4Dialog>

<V4Dialog open={deleting !== null} title={m.projects_delete_title({ name: deleting?.name ?? '' })} size="sm" onclose={() => (deleting = null)}>
	<p class="mp-confirm-body">{m.projects_delete_body()}</p>
	{#if deleting}
		<label class="mp-confirm-field">
			<span class="mp-confirm-label">Type <strong>{deleting.name}</strong> to confirm</span>
			<input
				bind:value={deleteConfirm}
				type="text"
				autocomplete="off"
				aria-label={`Type ${deleting.name} to confirm`}
				placeholder={deleting.name}
				class="mp-input outline-none"
			/>
		</label>
	{/if}
	{#snippet footer()}
		<div class="mp-confirm-stack">
			{#if deleting}
				<V4Button variant="secondary" onclick={() => { const c = deleting; deleting = null; if (c) workspace(c, 'export')(); }}>
					Export first
				</V4Button>
			{/if}
			<V4Button
				variant="danger"
				loading={busy}
				disabled={!deleting || deleteConfirm.trim() !== deleting.name}
				onclick={remove}
			>
				{m.projects_delete()}
			</V4Button>
			<V4Button variant="ghost" onclick={() => (deleting = null)}>
				{m.action_cancel()}
			</V4Button>
		</div>
	{/snippet}
</V4Dialog>

<V4Dialog open={moveOpen} title={`Move ${moveCard?.name ?? ''}`} size="sm" onclose={() => (moveOpen = false)}>
	<div class="mp-sheet-list">
		{#each moveChoices as choice (choice.id)}
			<button
				type="button"
				class="mp-sheet-row"
				data-chosen={moveValue === choice.id ? 'true' : undefined}
				onclick={() => (moveValue = choice.id)}
			>
				<span class="mp-sheet-copy">
					<span class="mp-sheet-label">{choice.name}</span>
					{#if choice.meta}<span class="mp-sheet-sub">{choice.meta}</span>{/if}
				</span>
				{#if moveValue === choice.id}
					<span class="mp-sheet-check"><Icon icon={Check} size={16} /></span>
				{/if}
			</button>
		{/each}
	</div>
	{#snippet footer()}
		<div class="mp-two-btns">
			<V4Button variant="secondary" onclick={() => (moveOpen = false)}>{m.action_cancel()}</V4Button>
			<V4Button
				variant="primary"
				disabled={!moveValue}
				onclick={() => {
					const c = moveCard;
					const target = moveValue;
					moveOpen = false;
					if (c && target) void move(c, target);
				}}
			>
				Move app
			</V4Button>
		</div>
	{/snippet}
</V4Dialog>
{/snippet}

{#snippet detailPanel()}
{#if selected}
	{@const card = selected}
	{@const read = about[card.id]}
	<div class="fixed inset-y-0 right-0 z-30 flex w-full overflow-y-auto bg-bg shadow-float sm:w-95 xl:static xl:z-auto xl:shadow-none">
		<ProjectDetailPanel
			docked
			kind={card.kind}
			made={made?.id === card.id ? made.facts : { files: card.kind === 'web' ? undefined : m.projects_files_none() }}
			name={card.name}
			tone={card.tone}
			live={liveLine(card, read, now)}
			workspaceHref={card.href}
			url={card.liveUrl}
			parts={panelParts(card, read)}
			onexport={workspace(card, 'export')}
			chats={projectChats(data.chats, card, now)}
			onask={startAsking}
			ask={asking ? asker : undefined}
			onclose={closePanel}
		>
			{#snippet preview()}
				{#if card.kind !== 'web'}
					<div class="flex h-full items-center justify-center bg-crew-sora-bg text-crew-sora-ink"><Icon icon={card.kind === 'video' ? Clapperboard : Presentation} size={26} /></div>
				{:else}
					<div class="flex h-full items-center justify-center" style="background: var(--crew-{card.tone}-bg)">
						<span aria-hidden="true" class="font-app text-display font-semibold" style="color: var(--crew-{card.tone}-ink)">{card.name.charAt(0).toUpperCase()}</span>
					</div>
				{/if}
			{/snippet}
		</ProjectDetailPanel>
	</div>
{/if}
{/snippet}

{#snippet asker()}
	{#if selected}
		{@const card = selected}
		<div data-asking>
			<AskField project={card.name} bind:value={question} hint={m.projects_ask_hint_chat({ name: card.name })} onask={(text) => void sendAsk(card, text)} />
		</div>
	{/if}
{/snippet}

{#if !phone.current}
<StopDialog bind:open={stopOpen} name={stopCard?.name ?? ''} onstop={() => stopCard && void stop(stopCard)} />

<DeployDialog
	bind:open={deployOpen}
	name={deployCard?.name ?? ''}
	files={deployCard?.files ?? 0}
	url={data.list?.base_domain ? m.projects_deploy_new_url({ domain: data.list.base_domain }) : m.projects_deploy_new_url_plain()}
	data={deployData}
	ondeploy={() => deployCard && void deploy(deployCard)}
/>

<ProjectMoveDialog
	bind:open={moveOpen}
	bind:value={moveValue}
	name={moveCard?.name ?? ''}
	chats={moveCard ? data.chats.filter((chat) => chat.project === moveCard?.id).length : 0}
	workspaces={moveChoices}
	onmove={(target) => moveCard && void move(moveCard, target)}
/>

<ProjectDialog
	open={deleting !== null}
	title={m.projects_delete_title({ name: deleting?.name ?? '' })}
	description={m.projects_delete_body()}
	width={420}
	onclose={() => (deleting = null)}
>
	{#snippet actions()}
		<Button variant="secondary" label={m.action_cancel()} onclick={() => (deleting = null)} />
		<Button variant="danger" label={m.projects_delete()} loading={busy} onclick={remove} />
	{/snippet}
</ProjectDialog>
{/if}

<style>
	.mp-root {
		position: relative;
		display: flex;
		flex: 1;
		min-height: 0;
		flex-direction: column;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.mp-head {
		position: absolute;
		top: 0;
		inset-inline: 0;
		z-index: 20;
		display: grid;
		grid-template-columns: minmax(42px, 1fr) minmax(0, auto) minmax(42px, 1fr);
		align-items: center;
		gap: 8px;
		padding: calc(10px + env(safe-area-inset-top, 0px)) 14px 14px;
		background: linear-gradient(
			to bottom,
			var(--nv-bg) 55%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
		pointer-events: none;
	}

	.mp-head > * {
		pointer-events: auto;
	}

	.mp-head > :first-child {
		justify-self: start;
	}

	.mp-head > :last-child {
		justify-self: end;
	}

	.mp-head-acts {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.mp-title {
		margin: 0;
		justify-self: center;
		font-size: 16px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mp-ws-pill {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 40px;
		max-width: 170px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 86%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		box-shadow: var(--nv-shadow-sm);
		cursor: pointer;
	}

	.mp-ws-dot {
		width: 7px;
		height: 7px;
		border-radius: 999px;
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.mp-ws-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mp-glass {
		position: relative;
		width: 42px;
		height: 42px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 84%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		box-shadow: var(--nv-shadow-sm);
		-webkit-tap-highlight-color: transparent;
		transition: transform var(--nv-dur-fast) ease;
	}

	.mp-glass:active {
		transform: scale(0.94);
	}

	.mp-glass-accent {
		background: var(--nv-accent);
		border-color: var(--nv-accent);
		color: var(--nv-accent-ink);
	}

	.mp-dot {
		position: absolute;
		top: 7px;
		right: 7px;
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		box-shadow: 0 0 0 2px var(--nv-surface);
	}

	.mp-scroll {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior-y: contain;
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: calc(70px + env(safe-area-inset-top, 0px)) 14px calc(28px + env(safe-area-inset-bottom, 0px));
	}

	.mp-scroll[data-has-search='true'],
	.mp-scroll-det {
		padding-bottom: calc(92px + env(safe-area-inset-bottom, 0px));
	}

	.mp-filters {
		display: flex;
		align-items: center;
		gap: 6px;
		overflow-x: auto;
		scroll-snap-type: x proximity;
		scrollbar-width: none;
	}

	.mp-filters::-webkit-scrollbar {
		display: none;
	}

	.mp-filter-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
		min-height: 34px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		scroll-snap-align: start;
		cursor: pointer;
	}

	.mp-filter-pill[data-active='true'] {
		background: var(--nv-surface-2);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
		font-weight: 600;
	}

	.mp-filter-count {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mp-cards {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mp-card {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 14px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mp-card-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.mp-card-h3 {
		margin: 0;
		flex: 1;
		min-width: 0;
		display: flex;
	}

	.mp-card-head-btn {
		display: flex;
		align-items: center;
		gap: 10px;
		min-width: 0;
		flex: 1;
		padding: 0;
		border: 0;
		background: transparent;
		text-align: left;
		cursor: pointer;
	}

	.mp-card-kind {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: 11px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.mp-card-title-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.mp-card-name {
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mp-card-meta {
		font-size: 12px;
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mp-card-more {
		width: 36px;
		height: 36px;
		border-radius: 999px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		cursor: pointer;
	}

	.mp-card-desc {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.45;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.mp-card-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		flex-wrap: wrap;
	}

	.mp-card-acts {
		display: inline-flex;
		align-items: center;
		gap: 6px;
	}

	.mp-empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		text-align: center;
		gap: 8px;
		padding: 48px 20px;
	}

	.mp-empty-title {
		margin: 4px 0 0;
		font-size: 16px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mp-empty-body {
		margin: 0 0 6px;
		max-width: 280px;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.mp-banner-wrap {
		padding-top: 8px;
	}

	.mp-skel-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mp-skel-card {
		height: 126px;
		border-radius: 18px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.mp-bottom-dock {
		position: absolute;
		bottom: 0;
		inset-inline: 0;
		z-index: 25;
		padding: 16px 14px calc(12px + env(safe-area-inset-bottom, 0px));
		background: linear-gradient(
			to top,
			var(--nv-bg) 62%,
			color-mix(in oklab, var(--nv-bg) 0%, transparent) 100%
		);
	}

	.mp-bottom-pill {
		display: flex;
		align-items: center;
		gap: 10px;
		height: 48px;
		padding: 0 10px 0 16px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		color: var(--nv-text-3);
		box-shadow: var(--nv-shadow-md);
	}

	.mp-bottom-pill input {
		flex: 1;
		min-width: 0;
		height: 100%;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 16px;
	}

	.mp-bottom-pill input::-webkit-search-cancel-button {
		-webkit-appearance: none;
		appearance: none;
	}

	.mp-clear {
		width: 28px;
		height: 28px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
	}

	.mp-ask-send {
		width: 34px;
		height: 34px;
		border-radius: 999px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
	}

	.mp-ask-send:disabled {
		opacity: 0.4;
		cursor: default;
	}

	.mp-det-pill {
		display: flex;
		flex-direction: column;
		align-items: center;
		min-width: 0;
		padding: 5px 14px;
		border-radius: 999px;
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 86%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		box-shadow: var(--nv-shadow-sm);
	}

	.mp-det-name {
		margin: 0;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 14px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mp-det-sub {
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.mp-det-actions {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
		gap: 8px;
	}

	.mp-det-actions :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mp-det-sec {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.mp-det-head {
		margin: 0;
		padding: 0 4px;
		font-size: 12px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.mp-det-card {
		display: flex;
		flex-direction: column;
		border-radius: 16px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		overflow: hidden;
	}

	.mp-det-row,
	.mp-det-chat {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 12px 14px;
		text-decoration: none;
		color: var(--nv-text);
	}

	.mp-det-row + .mp-det-row,
	.mp-det-chat + .mp-det-chat {
		border-top: 1px solid var(--nv-border);
	}

	.mp-det-k,
	.mp-det-chat-when {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.mp-det-v,
	.mp-det-chat-title {
		font-size: 13.5px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mp-sheet-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.mp-sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 48px;
		padding: 10px 12px;
		border: 0;
		border-radius: 12px;
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
	}

	.mp-sheet-row:active {
		background: var(--nv-surface-2);
	}

	.mp-sheet-danger .mp-sheet-ic,
	.mp-sheet-danger .mp-sheet-label {
		color: var(--nv-danger);
	}

	.mp-sheet-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.mp-sheet-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.mp-sheet-label {
		font-size: 15px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.mp-sheet-sub {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.mp-sheet-check {
		margin-inline-start: auto;
		display: inline-flex;
		color: var(--nv-accent-text);
	}

	.mp-sheet-div {
		height: 1px;
		margin: 6px 4px;
		background: var(--nv-border);
	}

	.mp-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.mp-form :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mp-kind-row {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 6px;
	}

	.mp-kind-pill {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		min-height: 38px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.mp-kind-pill[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.mp-input,
	.mp-textarea {
		width: 100%;
		padding: 11px 13px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 16px;
		font-family: inherit;
	}

	.mp-textarea {
		resize: none;
		line-height: 1.45;
	}

	.mp-confirm-body {
		margin: 0;
		font-size: 14px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.mp-confirm-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
		margin-top: 12px;
	}

	.mp-confirm-label {
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.mp-confirm-label strong {
		color: var(--nv-text);
		font-weight: 600;
	}

	.mp-attn-banner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 14px;
		border-radius: 14px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 28%, var(--nv-border));
		background: color-mix(in oklab, var(--nv-accent) 8%, var(--nv-surface));
	}

	.mp-attn-copy {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 0;
	}

	.mp-attn-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.mp-attn-detail {
		margin: 0;
		font-size: 12.5px;
		color: var(--nv-text-2);
	}

	.mp-two-btns {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		width: 100%;
	}

	.mp-two-btns :global(.nv-btn),
	.mp-confirm-stack :global(.nv-btn) {
		width: 100%;
		min-height: 44px;
	}

	.mp-confirm-stack {
		display: flex;
		flex-direction: column;
		gap: 8px;
		width: 100%;
	}

	@media (max-width: 359px) {
		.mp-glass {
			width: 38px;
			height: 38px;
		}
	}
</style>
