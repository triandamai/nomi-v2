<script lang="ts">
	import {
		ArrowDownAZ,
		ArrowLeft,
		ArrowRight,
		ArrowUp,
		ArrowUpDown,
		ArrowUpRight,
		Building2,
		Calendar,
		CalendarCheck,
		Check,
		ChevronDown,
		ChevronUp,
		CircleAlert,
		Clapperboard,
		Clock,
		Copy,
		Database,
		Download,
		Ellipsis,
		ExternalLink,
		EyeOff,
		FileText,
		FileVideo,
		Film,
		FolderInput,
		FolderSearch,
		GitBranch,
		Globe,
		History,
		Image,
		LayoutDashboard,
		NotebookText,
		PanelLeftOpen,
		Pencil,
		Plus,
		Presentation,
		RectangleHorizontal,
		Rocket,
		Search,
		SearchX,
		Send,
		Settings,
		Share2,
		Store,
		Timer,
		Trash2,
		Upload,
		Users,
		X,
	} from '@lucide/svelte';
	import { onMount, tick } from 'svelte';
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import type { ProjectSeoInput, DeployOverview } from '$lib/adapters/api';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { refreshInBackground } from '$lib/navigation/refresh';
	import { pageAction } from '$lib/pageAction';
	import { m } from '$lib/paraglide/messages';
	import { phoneView } from '$lib/phone.svelte';
	import { alertTitle, databaseName, detailLine, liveLine, moveTargets, panelParts, projectChats, took } from '$lib/projects/about';
	import { filterCounts, projectCards, runningFor, visibleCards, type ProjectCardData } from '$lib/projects/list';
	import { madeFacts, type MadeSummary } from '$lib/projects/made';
	import type { MoveChoices, ProjectAbout } from '$lib/server/projects';
	import { toasts } from '$lib/toasts';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Popover from '$lib/ui/primitives/Popover.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Skeleton from '$lib/ui/primitives/Skeleton.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ChatWorkspaceShell from '../ChatWorkspaceShell.svelte';

	type ProjectFilter = 'all' | 'live' | 'building' | 'attention';
	type ProjectSort = 'updated' | 'name' | 'status' | 'created';
	type WorkspaceRow = { id: string; name: string; meta: string; chosen: boolean };
	type MoveTarget = ReturnType<typeof moveTargets>[number];
	type PhoneSheet =
		| { kind: 'card'; card: ProjectCardData }
		| { kind: 'rename'; card: ProjectCardData }
		| { kind: 'new' }
		| { kind: 'sort' }
		| { kind: 'workspace' };

	type ProjectActions = {
		onopen: () => void;
		onvisit?: () => void;
		onrename: () => void;
		onduplicate: () => void;
		onmove?: () => void;
		onshare?: () => void;
		onexport: () => void;
		onsettings: () => void;
		ontakedown?: () => void;
		ondelete: () => void;
	};

	let { data } = $props();

	const PATH = '/projects';
	const SORT_OPTIONS: ProjectSort[] = ['updated', 'name', 'status', 'created'];
	const SORT_ICON = { updated: Clock, status: CircleAlert, name: ArrowDownAZ, created: Calendar } as const;
	const KIND_ICON = { web: GitBranch, presentation: Presentation, video: Film } as const;

	const TAB_EMPTY: Record<ProjectFilter, { title: () => string; body: () => string }> = {
		all: { title: m.projects_tab_empty_title, body: m.projects_tab_empty_body },
		live: { title: m.projects_live_empty_title, body: m.projects_live_empty_body },
		building: { title: m.projects_building_empty_title, body: m.projects_building_empty_body },
		attention: { title: m.projects_attention_empty_title, body: m.projects_attention_empty_body },
	};

	function sortLabel(value: ProjectSort, mobile = false): string {
		if (value === 'status') return mobile ? m.projects_phone_sort_status() : m.projects_sort_status();
		if (value === 'name') return mobile ? m.projects_phone_sort_name() : m.projects_sort_name();
		if (value === 'created') return m.projects_sort_created();
		return m.projects_sort_updated();
	}

	let now = $state(new Date());
	let deploying = $state<Record<string, string>>({});
	let filter = $state<ProjectFilter>('all');
	let query = $state('');
	let sort = $state<ProjectSort>('updated');
	let railOpen = $state(false);
	let drawerOpen = $state(false);
	let sortOpen = $state(false);
	let openMenuId = $state<string | null>(null);
	let workspaceDialogOpen = $state(false);

	let description = $state('');
	let starting = $state(false);
	let newKind = $state<'web' | 'presentation' | 'video'>('web');
	let seoOpen = $state(false);
	let includeAdmin = $state(false);
	let seoTitle = $state('');
	let seoDescription = $state('');
	let seoOgTitle = $state('');
	let seoOgDescription = $state('');
	let seoOgImageUrl = $state('');
	let seoTwitterCard = $state<'summary_large_image' | 'summary'>('summary_large_image');
	let seoBannerFile = $state<File | null>(null);
	let seoBannerPreview = $state<string | null>(null);
	let bannerInput = $state<HTMLInputElement>();
	let composerField = $state<HTMLTextAreaElement>();

	let retrying = $state(false);
	let selectedId = $state<string | null>(null);
	let made = $state<{ id: string; facts: ReturnType<typeof madeFacts> } | null>(null);
	let about = $state<Record<string, ProjectAbout | null>>({});
	let asking = $state(false);
	let question = $state('');

	let stopOpen = $state(false);
	let stopCard = $state<ProjectCardData | null>(null);
	let deployOpen = $state(false);
	let deployCard = $state<ProjectCardData | null>(null);
	let deployData = $state('');
	let deployStarted: Record<string, number> = {};

	let moveOpen = $state(false);
	let moveCard = $state<ProjectCardData | null>(null);
	let moveChoices = $state<MoveTarget[]>([]);
	let moveValue = $state<string>();

	let deleting = $state<ProjectCardData | null>(null);
	let busy = $state(false);

	let renamingId = $state<string | null>(null);
	let renameCardDraft = $state('');
	let renameField = $state<HTMLInputElement>();
	let phoneSheet = $state<PhoneSheet | null>(null);
	let renameDraft = $state('');

	let filterButtons: (HTMLButtonElement | undefined)[] = $state([]);
	let moveButtons: (HTMLButtonElement | undefined)[] = $state([]);

	const phone = phoneView(Boolean(page.data.phone));
	const active = $derived(new Set(data.chats.filter((chat) => chat.own && chat.active).map((chat) => chat.id)));
	const cards = $derived(projectCards(data.list?.projects ?? [], now, { active, deploying, publishing: data.publishing === true }));
	const shown = $derived(visibleCards(cards, filter, query, sort));
	const counts = $derived(filterCounts(cards, query));
	const selected = $derived(cards.find((card) => card.id === selectedId) ?? null);
	const workspaces = $derived((page.data.workspaces ?? []) as WorkspaceRow[]);
	const orgId = $derived(data.list?.org_id ?? workspaces.find((workspace) => workspace.chosen)?.id ?? null);
	const workspaceName = $derived(workspaces.find((workspace) => workspace.id === orgId)?.name ?? '');
	const workspaceHref = $derived(orgId ? `/settings/workspaces/${orgId}` : null);
	const canMove = $derived(workspaces.length > 1);
	const baseDomain = $derived(data.list?.base_domain ?? '');

	const hasSeo = $derived(
		Boolean(
			seoTitle.trim() ||
				seoDescription.trim() ||
				seoOgTitle.trim() ||
				seoOgDescription.trim() ||
				seoOgImageUrl.trim() ||
				seoBannerFile,
		),
	);
	const hasSetup = $derived(hasSeo || includeAdmin);
	const setupChipLabel = $derived(
		hasSeo && includeAdmin
			? m.projects_seo_admin_chip_ready()
			: includeAdmin
				? m.projects_admin_scaffold_chip()
				: hasSeo
					? m.seo_composer_configured()
					: m.seo_composer_chip(),
	);

	const kindOptions = $derived([
		{ value: 'web', label: m.project_kind_web() },
		{ value: 'presentation', label: m.project_kind_presentation() },
		{ value: 'video', label: m.project_kind_video() },
	]);
	const composerPlaceholder = $derived(
		newKind === 'presentation'
			? m.projects_composer_deck()
			: newKind === 'video'
				? m.projects_composer_video()
				: m.projects_composer_placeholder(),
	);
	const createLabel = $derived(
		newKind === 'presentation'
			? m.projects_make_deck()
			: newKind === 'video'
				? m.projects_make_video()
				: m.projects_start_building(),
	);
	const madeChips = $derived(
		newKind === 'presentation'
			? [
					{ icon: RectangleHorizontal, label: '16:9' },
					{ icon: NotebookText, label: m.projects_provision_notes() },
				]
			: newKind === 'video'
				? [
						{ icon: RectangleHorizontal, label: '16:9' },
						{ icon: Timer, label: m.projects_provision_length() },
					]
				: [],
	);

	const filterTabs = $derived([
		{ value: 'all' as ProjectFilter, label: m.projects_filter_all(), count: counts.all },
		{ value: 'live' as ProjectFilter, label: m.projects_filter_live(), count: counts.live },
		{ value: 'building' as ProjectFilter, label: m.projects_filter_building(), count: counts.building },
		{ value: 'attention' as ProjectFilter, label: phone.current ? m.projects_phone_needs_you() : m.projects_filter_attention(), count: counts.attention },
	]);

	const phoneFilterTabs = $derived(
		counts.attention > 0
			? [filterTabs[3], filterTabs[0], filterTabs[1], filterTabs[2]]
			: filterTabs,
	);

	const starters = [
		{ icon: CalendarCheck, label: m.projects_starter_booking(), meta: m.projects_starter_app_db() },
		{ icon: Store, label: m.projects_starter_warung(), meta: m.projects_starter_app_db() },
		{ icon: FileText, label: m.projects_starter_portfolio(), meta: m.projects_starter_site() },
	];

	const effectiveBanner = $derived(seoBannerPreview || seoOgImageUrl.trim());
	const effectiveSeoTitle = $derived(seoOgTitle.trim() || seoTitle.trim() || description.trim() || m.seo_title_placeholder());
	const effectiveSeoDesc = $derived(seoOgDescription.trim() || seoDescription.trim() || m.seo_description_placeholder());
	const previewHost = $derived(baseDomain ? `your-app.${baseDomain}` : 'your-app.nomi.app');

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

	$effect(() => {
		if (!renamingId) return;
		const current = cards.find((card) => card.id === renamingId);
		if (!current) return;
		renameCardDraft = current.name;
		void tick().then(() => renameField?.select());
	});

	onMount(() => {
		const deleted = page.url.searchParams.get('deleted');
		const moved = page.url.searchParams.get('moved');
		const openNew = page.url.searchParams.get('new');
		if (openNew === '1' && phone.current) {
			phoneSheet = { kind: 'new' };
			void goto(PATH, { replaceState: true, noScroll: true, keepFocus: true });
			return;
		}
		if (deleted || moved) {
			toasts.show({
				kind: 'success',
				title: deleted ? m.projects_deleted({ name: deleted }) : m.projects_moved({ name: moved ?? '' }),
			});
			void goto(PATH, { replaceState: true, noScroll: true, keepFocus: true });
		}
	});

	onMount(() => {
		if (!phone.current && window.matchMedia('(min-width: 80rem)').matches && shown[0]) {
			select(shown[0]);
		}
	});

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

	onMount(() => {
		return () => {
			if (seoBannerPreview) URL.revokeObjectURL(seoBannerPreview);
		};
	});

	function failed(message: string | undefined, title = m.action_failed()) {
		if (message === '') return;
		toasts.show({ kind: 'error', title, ...(message && message !== title && { detail: message }) });
	}

	async function build(text: string) {
		const trimmed = text.trim();
		if (!trimmed) {
			composerField?.focus();
			return;
		}
		if (starting) return;
		starting = true;
		const fields: Record<string, string | Blob> = { description: trimmed, org: orgId ?? '', kind: newKind };
		if (newKind === 'web') {
			if (includeAdmin) fields.include_admin = 'true';
			const seo: ProjectSeoInput = {
				title: seoTitle.trim() || undefined,
				description: seoDescription.trim() || undefined,
				og_title: seoOgTitle.trim() || undefined,
				og_description: seoOgDescription.trim() || undefined,
				og_image_url: seoOgImageUrl.trim() || undefined,
				...(hasSeo ? { twitter_card: seoTwitterCard } : {}),
			};
			if (seo.title) fields.seo_title = seo.title;
			if (seo.description) fields.seo_description = seo.description;
			if (seo.og_title) fields.seo_og_title = seo.og_title;
			if (seo.og_description) fields.seo_og_description = seo.og_description;
			if (seo.og_image_url) fields.seo_og_image_url = seo.og_image_url;
			if (seo.twitter_card) fields.seo_twitter_card = seo.twitter_card;
			if (seoBannerFile) fields.seo_banner = seoBannerFile;
		}
		const result = await pageAction(PATH, 'start', fields);
		starting = false;
		if (!result.ok && result.message) {
			toasts.show({ kind: 'error', title: m.projects_start_failed(), detail: result.message });
		}
	}

	function pickStarter(label: string) {
		description = label;
		composerField?.focus();
	}

	function pickBanner(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		input.value = '';
		if (!file) return;
		if (seoBannerPreview) URL.revokeObjectURL(seoBannerPreview);
		seoBannerPreview = URL.createObjectURL(file);
		seoBannerFile = file;
	}

	function removeBanner() {
		if (seoBannerPreview) {
			URL.revokeObjectURL(seoBannerPreview);
			seoBannerPreview = null;
		}
		seoBannerFile = null;
		seoOgImageUrl = '';
	}

	function composerKeydown(event: KeyboardEvent) {
		if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return;
		event.preventDefault();
		void build(description);
	}

	function growTextarea(element: HTMLTextAreaElement) {
		const fit = () => {
			element.style.height = 'auto';
			element.style.height = `${Math.min(element.scrollHeight, 112)}px`;
		};
		$effect(() => {
			void description;
			fit();
		});
	}

	async function retry() {
		retrying = true;
		await invalidate('app:projects');
		retrying = false;
	}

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

	function closePanel() {
		const id = selectedId;
		selectedId = null;
		asking = false;
		if (id) {
			void tick().then(() => document.querySelector<HTMLElement>(`[data-project="${id}"] h3 button`)?.focus());
		}
	}

	async function startAsking() {
		asking = true;
		await tick();
		document.querySelector<HTMLTextAreaElement>('[data-asking] textarea')?.focus();
	}

	async function sendAsk(card: ProjectCardData, text: string) {
		const trimmed = text.trim();
		if (!trimmed) return;
		asking = false;
		question = '';
		const result = await pageAction(PATH, 'ask', { session: card.sessionId, text: trimmed });
		if (!result.ok) return failed(result.message);
		await invalidate('app:projects');
	}

	async function stop(card: ProjectCardData) {
		const result = await pageAction(PATH, 'stop', { session: card.sessionId });
		if (!result.ok) return failed(result.message);
		toasts.show({
			kind: 'info',
			title: m.projects_stopped_toast({ name: card.name }),
			detail: m.projects_stopped_toast_detail(),
			action: { label: m.projects_action_resume(), onclick: () => void resume(card) },
		});
		await invalidate('app:projects');
	}

	async function resume(card: ProjectCardData) {
		const result = await pageAction(PATH, 'resume', { session: card.sessionId });
		if (!result.ok) return failed(result.message);
		await invalidate('app:projects');
	}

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
		deployStarted[card.id] = Date.now();
		deploying[card.id] = new Date().toISOString();
	}

	async function followDeploy(id: string) {
		const card = cards.find((one) => one.id === id);
		const response = await fetch(`/projects/${id}/deploy`).catch(() => null);
		if (!card || !response?.ok) return;
		const overview = (await response.json()) as DeployOverview;
		const since = (deployStarted[id] ?? 0) - 5000;
		const run = overview.publishes.find((one) => one.environment === 'production' && Date.parse(one.created_at) >= since);
		if (!run || run.status === 'running' || overview.backend_setup) {
			if (run) deploying[id] = run.created_at;
			return;
		}
		delete deploying[id];
		delete deployStarted[id];
		if (run.status === 'succeeded') {
			const host = (overview.url ?? run.url ?? '').replace(/^https?:\/\//, '').replace(/\/+$/, '');
			const time = run.finished_at
				? took(Math.max(0, Math.round((Date.parse(run.finished_at) - Date.parse(run.created_at)) / 1000)))
				: runningFor(run.created_at, new Date());
			toasts.show({
				kind: 'success',
				title: m.projects_live_toast({ name: card.name }),
				detail: m.projects_live_toast_detail({ url: host, time }),
				...(host && {
					action: {
						label: m.projects_copy_url(),
						onclick: () =>
							void navigator.clipboard
								?.writeText(`https://${host}`)
								.then(() => toasts.show({ kind: 'success', title: m.projects_url_copied() })),
					},
				}),
			});
		} else {
			failed(run.error ?? undefined, m.projects_deploy_failed_toast({ name: card.name }));
		}
		delete about[id];
		await invalidate('app:projects');
	}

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

	async function askKoda(card: ProjectCardData, what: 'fix' | 'check') {
		const result = await pageAction(PATH, what, { session: card.sessionId });
		if (!result.ok) return failed(result.message);
		toasts.show({
			kind: 'success',
			title: m.projects_asked_koda({ name: card.name }),
			action: { label: m.projects_action_open(), onclick: () => void goto(card.href) },
		});
		await invalidate('app:projects');
	}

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
		toasts.show({
			kind: 'success',
			title: m.projects_duplicated({ name: card.name }),
			...(copy && { action: { label: m.projects_duplicate_open(), onclick: () => void goto(`/projects/${copy}`) } }),
		});
		await invalidate('app:projects');
	}

	async function chooseWorkspace(id: string) {
		const name = workspaces.find((one) => one.id === id)?.name ?? '';
		const response = await fetch('/preferences/project-org', {
			method: 'PUT',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ org_id: id }),
		}).catch(() => null);
		if (!response?.ok) return void toasts.show({ kind: 'error', title: m.workspace_choose_failed() });
		await Promise.all([invalidate('app:shell'), invalidate('app:projects')]);
		toasts.show({ kind: 'success', title: m.workspace_chosen({ name }) });
	}

	function cardPrimaryAction(card: ProjectCardData): (() => void) | undefined {
		if (card.next === 'stop') {
			return () => {
				stopCard = card;
				stopOpen = true;
			};
		}
		if (card.next === 'resume') return () => void resume(card);
		if (card.next === 'deploy') return () => void askDeploy(card);
		if (card.next === 'answer') return () => void goto(card.href);
		if (card.next === 'fix' || card.next === 'check') {
			const what = card.next;
			return () => void askKoda(card, what);
		}
		return undefined;
	}

	const workspaceLink = (card: ProjectCardData, open: string) => () => void goto(`${card.href}?open=${open}`);

	function cardActions(card: ProjectCardData): ProjectActions {
		return {
			onopen: () => void goto(card.href),
			...(card.url && { onvisit: () => window.open(`https://${card.url}`, '_blank', 'noopener,noreferrer') }),
			onrename: () => (renamingId = card.id),
			onduplicate: () => void duplicate(card),
			...(canMove && { onmove: () => void askMove(card) }),
			...(card.liveUrl && { onshare: workspaceLink(card, 'share') }),
			onexport: workspaceLink(card, 'export'),
			onsettings: workspaceLink(card, 'settings'),
			...(card.url && { ontakedown: workspaceLink(card, 'takedown') }),
			ondelete: () => (deleting = card),
		};
	}

	function cardBadgeTone(status: ProjectCardData['status']): 'accent' | 'warn' | 'danger' | 'neutral' {
		if (status === 'live') return 'accent';
		if (status === 'building' || status === 'importing' || status === 'attention') return 'warn';
		if (status === 'failed' || status === 'down') return 'danger';
		return 'neutral';
	}

	function cardStatusText(card: ProjectCardData): string {
		if (card.statusLabel) return card.statusLabel;
		if (card.status === 'live') return m.projects_status_live();
		if (card.status === 'building') return m.projects_status_building();
		if (card.status === 'importing') return m.projects_status_importing();
		if (card.status === 'attention') {
			return card.questions === 1 ? m.projects_status_question() : m.projects_status_questions({ count: card.questions ?? 0 });
		}
		if (card.status === 'failed') return m.projects_status_failed();
		if (card.status === 'down') return m.projects_status_down();
		if (card.status === 'stopped') return m.projects_status_stopped();
		return m.projects_status_draft();
	}

	function cardActionLabel(card: ProjectCardData): string {
		if (card.next === 'stop') return m.projects_action_stop();
		if (card.next === 'resume') return m.projects_action_resume();
		if (card.next === 'deploy') return m.projects_action_deploy();
		if (card.next === 'answer') return m.projects_action_answer();
		if (card.next === 'fix') return m.projects_action_fix();
		if (card.next === 'check') return m.projects_action_check();
		return m.projects_menu_open();
	}

	function cardActionVariant(card: ProjectCardData): 'primary' | 'secondary' | 'ghost' | 'danger' {
		if (card.next === 'answer' || card.next === 'fix' || card.next === 'check') return 'primary';
		if (card.next === 'stop') return 'ghost';
		return 'secondary';
	}

	function openCardSheet(card: ProjectCardData) {
		phoneSheet = { kind: 'card', card };
		if (!(card.id in about)) void readAbout(card.id);
	}

	const sheetClosed = (kind: PhoneSheet['kind']) => () => {
		if (phoneSheet?.kind === kind) phoneSheet = null;
	};

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && selectedId && !event.defaultPrevented && !document.querySelector('[role="dialog"][aria-modal="true"], .nv-pop-panel')) {
			if (asking) asking = false;
			else closePanel();
			return;
		}
		if (renamingId || event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement) return;
		const cardEl = (document.activeElement as Element | null)?.closest('[data-project]');
		const pid = cardEl?.getAttribute('data-project');
		if (!pid) return;
		const card = cards.find((one) => one.id === pid);
		if (!card) return;
		const mod = event.metaKey || event.ctrlKey;
		if (event.key === 'F2') {
			event.preventDefault();
			renamingId = card.id;
		} else if (mod && event.key.toLowerCase() === 'd') {
			event.preventDefault();
			void duplicate(card);
		} else if (mod && event.key.toLowerCase() === 'e') {
			event.preventDefault();
			workspaceLink(card, 'export')();
		}
	}

	function filterKeydown(event: KeyboardEvent, tabs: { value: ProjectFilter }[]) {
		const step = event.key === 'ArrowRight' || event.key === 'ArrowDown' ? 1 : event.key === 'ArrowLeft' || event.key === 'ArrowUp' ? -1 : 0;
		if (!step) return;
		event.preventDefault();
		const at = tabs.findIndex((tab) => tab.value === filter);
		const nextIdx = (at + step + tabs.length) % tabs.length;
		filter = tabs[nextIdx].value;
		filterButtons[nextIdx]?.focus();
	}

	function menuKeydown(event: KeyboardEvent) {
		const menu = event.currentTarget as HTMLElement;
		const items = Array.from(menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"], [role="menuitemradio"]'));
		if (!items.length) return;
		const at = items.indexOf(document.activeElement as HTMLButtonElement);
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			items[(at + 1 + items.length) % items.length]?.focus();
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			items[(at - 1 + items.length) % items.length]?.focus();
		} else if (event.key === 'Home') {
			event.preventDefault();
			items[0]?.focus();
		} else if (event.key === 'End') {
			event.preventDefault();
			items[items.length - 1]?.focus();
		} else if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			openMenuId = null;
			sortOpen = false;
		}
	}

	function moveKeydown(event: KeyboardEvent) {
		const choosable = moveChoices.filter((choice) => !choice.current);
		const step = event.key === 'ArrowDown' || event.key === 'ArrowRight' ? 1 : event.key === 'ArrowUp' || event.key === 'ArrowLeft' ? -1 : 0;
		if (!step || !choosable.length) return;
		event.preventDefault();
		const at = choosable.findIndex((choice) => choice.id === moveValue);
		const next = choosable[(at + step + choosable.length) % choosable.length];
		moveValue = next.id;
		moveButtons[moveChoices.indexOf(next)]?.focus();
	}

	function renameKeydown(event: KeyboardEvent, card: ProjectCardData) {
		if (event.isComposing) return;
		if (event.key === 'Enter') {
			event.preventDefault();
			const next = renameCardDraft.trim();
			if (next && next !== card.name) void rename(card, next);
			else renamingId = null;
		} else if (event.key === 'Escape') {
			event.preventDefault();
			renamingId = null;
		}
	}

	function searchKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && query) {
			event.preventDefault();
			query = '';
		}
	}

	function askKeydown(event: KeyboardEvent, card: ProjectCardData) {
		if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			asking = false;
			return;
		}
		if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return;
		event.preventDefault();
		void sendAsk(card, question);
	}
</script>

<svelte:head><title>{m.nav_projects()} · {m.app_name()}</title></svelte:head>
<svelte:window {onkeydown} />

<ChatWorkspaceShell
	theme={data.theme}
	personName={data.person.name}
	recents={data.recents}
	unread={data.unread}
	usage={data.usage}
	crew={data.crew.rows}
	bind:railOpen
	bind:drawerOpen
>
	{#if phone.current}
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
						<div class="mp-filters" role="radiogroup" aria-label={m.projects_filter()} tabindex="-1" onkeydown={(event) => filterKeydown(event, phoneFilterTabs)}>
							{#each phoneFilterTabs as tab, index (tab.value)}
								<button
									bind:this={filterButtons[index]}
									type="button"
									role="radio"
									aria-checked={filter === tab.value}
									tabindex={filter === tab.value ? 0 : -1}
									class="f-pill"
									data-active={filter === tab.value}
									onclick={() => (filter = tab.value)}
								>
									<span>{tab.label}</span>
									{#if tab.count > 0}
										<span class="f-count">{tab.count}</span>
									{/if}
								</button>
							{/each}
						</div>
					{/if}

					{#if !orgId}
						{@render noWorkspaceState()}
					{:else if retrying}
						<div class="mp-skel-list" aria-busy="true" aria-label="Loading">
							{#each { length: 3 }, idx (idx)}
								<div class="pj-skel-card">
									<div class="pj-skel-head">
										<Skeleton shape="card" width="36px" height="36px" />
										<div class="pj-skel-lines">
											<Skeleton shape="line" width="54%" height="14px" />
											<Skeleton shape="line" width="78%" height="11px" />
										</div>
									</div>
									<Skeleton shape="line" width="100%" height="44px" />
									<Skeleton shape="line" width="100%" height="34px" />
								</div>
							{/each}
						</div>
					{:else if !data.list}
						<div class="mp-banner-wrap">
							<StateBanner
								kind="error"
								title={m.projects_load_error_title()}
								detail={m.projects_load_error_body()}
								actionLabel={m.action_retry()}
								onAction={retry}
							/>
						</div>
					{:else if cards.length === 0}
						<div class="pj-empty">
							<Mascot agent="koda" size={32} live />
							<p class="pj-empty-title">{m.projects_phone_first_title()}</p>
							<p class="pj-empty-body">{m.projects_phone_first_body()}</p>
							<Button variant="primary" onclick={() => (phoneSheet = { kind: 'new' })}>
								<Icon icon={Plus} size={15} />
								<span>{m.projects_phone_new_title()}</span>
							</Button>
						</div>
					{:else if shown.length === 0}
						{@render emptyResultsState()}
					{:else}
						<ul class="mp-cards">
							{#each shown as card (card.id)}
								{@render projectCardItem(card, true)}
							{/each}
						</ul>
					{/if}
				</div>

				{#if orgId && cards.length > 0}
					<div class="mp-bottom-dock">
						<label class="mp-bottom-pill" data-nv-search-field>
							<Icon icon={Search} size={16} />
							<input
								bind:value={query}
								type="search"
								enterkeyhint="search"
								placeholder={m.projects_search()}
								aria-label={m.projects_search()}
								onkeydown={searchKeydown}
								class="outline-none"
							/>
							{#if query}
								<button type="button" class="pj-clear" aria-label={m.projects_search_clear()} onclick={() => (query = '')}>
									<Icon icon={X} size={14} />
								</button>
							{/if}
						</label>
					</div>
				{/if}
			</div>
		{/if}
	{:else}
		<div class="apps-shell">
			<div class="apps-pane" data-nv-scroll>
				<header class="apps-head">
					<div class="apps-head-copy">
						<h1>{m.nav_projects()}</h1>
						<p>
							{workspaceName
								? `Web apps, decks, and videos in ${workspaceName}.`
								: 'Web apps, decks, and videos built with your crew.'}
						</p>
					</div>
					<div class="apps-head-acts">
						{#if orgId && data.list}
							<span class="apps-count">{cards.length === 1 ? m.projects_meta_one() : m.projects_meta({ count: cards.length })}</span>
						{/if}
						{#if workspaces.length > 1}
							<button
								type="button"
								class="ws-btn"
								onclick={() => (workspaceDialogOpen = true)}
							>
								<span class="ws-dot" aria-hidden="true"></span>
								<span class="ws-label">{workspaceName || m.workspace_switcher()}</span>
								<Icon icon={ChevronDown} size={13} />
							</button>
						{/if}
					</div>
				</header>

				<div class="apps-body">
					{#if !orgId}
						{@render noWorkspaceState()}
					{:else}
						<form
							aria-label={m.projects_composer_label()}
							data-nv-composer
							data-active={starting ? 'true' : undefined}
							onsubmit={(event) => {
								event.preventDefault();
								void build(description);
							}}
						>
							<div class="pc-inner" data-nv-composer-inner>
								<div class="pc-top">
									<span class="pc-mascot" aria-hidden="true">
										<Mascot agent={newKind === 'web' ? 'koda' : 'sora'} size={20} live />
									</span>
									<textarea
										bind:this={composerField}
										bind:value={description}
										use:growTextarea
										rows="1"
										aria-label={m.projects_composer_label()}
										placeholder={composerPlaceholder}
										onkeydown={composerKeydown}
										class="pc-input outline-none"
									></textarea>
									<div class="pc-kind">
										<Segmented
											ariaLabel={m.project_kind_label()}
											size="sm"
											options={kindOptions}
											value={newKind}
											onchange={(next) => (newKind = next === 'presentation' || next === 'video' ? next : 'web')}
										/>
									</div>
								</div>

								<div class="pc-foot">
									<ul class="pc-chips" aria-label={m.projects_provisions()}>
										{#each madeChips as chip (chip.label)}
											<li class="pc-chip">
												<Icon icon={chip.icon} size={12} />
												<span>{chip.label}</span>
											</li>
										{/each}
										{#if newKind === 'web'}
											<li class="pc-chip">
												<Icon icon={GitBranch} size={12} />
												<span>{m.projects_provision_repo()}</span>
											</li>
											{#if baseDomain}
												<li class="pc-chip">
													<Icon icon={Globe} size={12} />
													<span>*.{baseDomain}</span>
												</li>
											{/if}
											<li class="pc-chip">
												<Icon icon={Database} size={12} />
												<span>{m.projects_provision_database({ note: m.projects_provision_optional() })}</span>
											</li>
											<li>
												<button
													type="button"
													class="pc-chip pc-chip-btn"
													data-active={seoOpen || hasSetup}
													aria-expanded={seoOpen}
													onclick={() => (seoOpen = !seoOpen)}
												>
													<Icon icon={Search} size={12} />
													<span>{setupChipLabel}</span>
													<Icon icon={seoOpen ? ChevronUp : ChevronDown} size={12} />
												</button>
											</li>
										{/if}
									</ul>

									<Button type="submit" variant="primary" size="md" loading={starting}>
										<span>{createLabel}</span>
										<Icon icon={ArrowRight} size={14} />
									</Button>
								</div>

								{#if newKind === 'web' && seoOpen}
									<div class="pc-options">
										<div class="pc-opt-row">
											<span class="pc-opt-ic" data-on={includeAdmin}>
												<Icon icon={LayoutDashboard} size={15} />
											</span>
											<div class="pc-opt-copy">
												<span class="pc-opt-title">{m.projects_admin_scaffold_toggle()}</span>
												<span class="pc-opt-hint">{m.projects_admin_scaffold_hint()}</span>
											</div>
											<Switch bind:checked={includeAdmin} label={m.projects_admin_scaffold_toggle()} />
										</div>

										<div class="pc-seo">
											<div class="pc-seo-preview" data-large={seoTwitterCard === 'summary_large_image'}>
												<div class="pc-seo-img">
													{#if effectiveBanner}
														<img src={effectiveBanner} alt="" />
													{:else}
														<Icon icon={Image} size={18} />
													{/if}
												</div>
												<div class="pc-seo-copy">
													<span class="pc-seo-host">{previewHost}</span>
													<span class="pc-seo-t">{effectiveSeoTitle}</span>
													<span class="pc-seo-d">{effectiveSeoDesc}</span>
												</div>
											</div>

											<div class="pc-seo-grid">
												<Input
													label={m.seo_title_label()}
													bind:value={seoTitle}
													maxlength={120}
													placeholder={description.trim() || m.seo_title_placeholder()}
												/>
												<Input
													label={m.seo_og_title_label()}
													bind:value={seoOgTitle}
													maxlength={120}
													placeholder={m.seo_og_title_placeholder()}
												/>
											</div>
											<Textarea
												label={m.seo_description_label()}
												bind:value={seoDescription}
												rows={2}
												maxlength={320}
												placeholder={m.seo_description_placeholder()}
											/>
											<Textarea
												label={m.seo_og_description_label()}
												bind:value={seoOgDescription}
												rows={2}
												maxlength={320}
												placeholder={m.seo_og_description_placeholder()}
											/>

											<div class="pc-seo-banner-row">
												<input
													bind:this={bannerInput}
													type="file"
													accept="image/png,image/jpeg,image/webp,image/gif"
													class="sr-only"
													onchange={pickBanner}
												/>
												<Button variant="secondary" size="sm" onclick={() => bannerInput?.click()}>
													<Icon icon={Upload} size={13} />
													<span>{m.seo_banner_upload()}</span>
												</Button>
												{#if effectiveBanner}
													<Button variant="ghost" size="sm" onclick={removeBanner}>
														<Icon icon={Trash2} size={13} />
														<span>{m.seo_banner_remove()}</span>
													</Button>
												{/if}
												<Input
													bind:value={seoOgImageUrl}
													inputmode="url"
													size="sm"
													maxlength={2048}
													placeholder={m.seo_banner_url_placeholder()}
													class="pc-seo-url"
												/>
											</div>

											<div class="pc-seo-card-row">
												<span class="pc-opt-hint">{m.seo_card_label()}</span>
												<Segmented
													ariaLabel={m.seo_card_label()}
													size="sm"
													value={seoTwitterCard}
													options={[
														{ value: 'summary_large_image', label: m.seo_card_large() },
														{ value: 'summary', label: m.seo_card_summary() },
													]}
													onchange={(next) => (seoTwitterCard = next === 'summary' ? 'summary' : 'summary_large_image')}
												/>
											</div>
										</div>
									</div>
								{/if}
							</div>
						</form>

						{#if retrying}
							<div class="apps-grid" aria-busy="true" aria-label="Loading">
								{#each { length: 4 }, idx (idx)}
									<div class="pj-skel-card">
										<div class="pj-skel-head">
											<Skeleton shape="card" width="36px" height="36px" />
											<div class="pj-skel-lines">
												<Skeleton shape="line" width="54%" height="14px" />
												<Skeleton shape="line" width="80%" height="11px" />
											</div>
										</div>
										<Skeleton shape="line" width="100%" height="52px" />
										<Skeleton shape="line" width="100%" height="34px" />
									</div>
								{/each}
							</div>
						{:else if !data.list}
							<StateBanner
								kind="error"
								title={m.projects_load_error_title()}
								detail={m.projects_load_error_body()}
								actionLabel={m.action_retry()}
								onAction={retry}
							/>
						{:else if cards.length === 0}
							<section class="first-sec">
								<div class="first-head">
									<Mascot agent="koda" size={32} live />
									<div>
										<h2 class="first-title">{m.projects_first_title()}</h2>
										<p class="first-body">{m.projects_first_body()}</p>
									</div>
								</div>
								<p class="first-label">{m.projects_starters()}</p>
								<div class="starter-grid">
									{#each starters as starter (starter.label)}
										<button type="button" class="starter-card" onclick={() => pickStarter(starter.label)}>
											<span class="starter-ic" aria-hidden="true">
												<Icon icon={starter.icon} size={16} />
											</span>
											<span class="starter-copy">
												<span class="starter-name">{starter.label}</span>
												<span class="starter-meta">{starter.meta}</span>
											</span>
											<span class="starter-arrow" aria-hidden="true">
												<Icon icon={ArrowUp} size={14} />
											</span>
										</button>
									{/each}
								</div>
							</section>
						{:else}
							<div class="apps-toolbar">
								<div
									class="filter-pills"
									role="radiogroup"
									aria-label={m.projects_filter()}
									tabindex="-1"
									onkeydown={(event) => filterKeydown(event, filterTabs)}
								>
									{#each filterTabs as tab, index (tab.value)}
										<button
											bind:this={filterButtons[index]}
											type="button"
											role="radio"
											aria-checked={filter === tab.value}
											tabindex={filter === tab.value ? 0 : -1}
											class="f-pill"
											data-active={filter === tab.value}
											onclick={() => (filter = tab.value)}
										>
											<span>{tab.label}</span>
											<span class="f-count">{tab.count}</span>
										</button>
									{/each}
								</div>

								<div class="toolbar-end">
									<label class="search-box" data-nv-search-field>
										<Icon icon={Search} size={14} />
										<input
											bind:value={query}
											type="search"
											enterkeyhint="search"
											placeholder={m.projects_search()}
											aria-label={m.projects_search()}
											onkeydown={searchKeydown}
											class="outline-none"
										/>
										{#if query}
											<button
												type="button"
												class="pj-clear"
												aria-label={m.projects_search_clear()}
												onclick={() => (query = '')}
											>
												<Icon icon={X} size={13} />
											</button>
										{/if}
									</label>

									<Popover bind:open={sortOpen} align="end" ariaLabel={m.projects_sort_by()}>
										{#snippet trigger()}
											<button
												type="button"
												class="sort-btn"
												aria-label={m.projects_sort_button({ label: sortLabel(sort) })}
												aria-haspopup="menu"
												aria-expanded={sortOpen}
												onclick={() => (sortOpen = !sortOpen)}
											>
												<Icon icon={ArrowUpDown} size={14} />
												<span>{sortLabel(sort)}</span>
												<Icon icon={ChevronDown} size={12} />
											</button>
										{/snippet}
										{#snippet content()}
											<div role="menu" aria-label={m.projects_sort_by()} class="pj-menu" tabindex="-1" onkeydown={menuKeydown}>
												<p class="pj-menu-title" role="presentation">{m.projects_sort_by()}</p>
												{#each SORT_OPTIONS as opt (opt)}
													<button
														type="button"
														role="menuitemradio"
														aria-checked={opt === sort}
														class="pj-menu-item"
														data-chosen={opt === sort}
														onclick={() => {
															sort = opt;
															sortOpen = false;
														}}
													>
														<span class="pj-menu-ic"><Icon icon={SORT_ICON[opt]} size={14} /></span>
														<span class="pj-menu-label">{sortLabel(opt)}</span>
														{#if opt === sort}
															<span class="pj-menu-check"><Icon icon={Check} size={14} /></span>
														{/if}
													</button>
												{/each}
											</div>
										{/snippet}
									</Popover>
								</div>
							</div>

							{#if shown.length > 0}
								<ul class="apps-grid">
									{#each shown as card (card.id)}
										{@render projectCardItem(card, false)}
									{/each}
								</ul>
							{:else}
								{@render emptyResultsState()}
							{/if}
						{/if}
					{/if}
				</div>
			</div>

			{#if selected}
				{@render desktopDetail(selected)}
			{/if}
		</div>
	{/if}

	{@render sharedDialogs()}
	{@render phoneSheets()}
</ChatWorkspaceShell>

{#snippet noWorkspaceState()}
	<div class="pj-empty">
		<span class="pj-empty-ic" aria-hidden="true">
			<Icon icon={Building2} size={22} />
		</span>
		<p class="pj-empty-title">{m.projects_no_workspace_title()}</p>
		<p class="pj-empty-body">{m.projects_no_workspace_body()}</p>
		<Button variant="primary" href="/settings/workspaces">{m.projects_choose_workspace()}</Button>
	</div>
{/snippet}

{#snippet emptyResultsState()}
	<div class="pj-empty">
		<span class="pj-empty-ic" aria-hidden="true">
			<Icon icon={query.trim() ? SearchX : FolderSearch} size={22} />
		</span>
		<p class="pj-empty-title">
			{query.trim() ? m.projects_no_match_title({ query: query.trim() }) : TAB_EMPTY[filter].title()}
		</p>
		<p class="pj-empty-body">
			{query.trim() ? m.projects_no_match_body({ workspace: workspaceName }) : TAB_EMPTY[filter].body()}
		</p>
		{#if query.trim()}
			<Button variant="secondary" size="sm" onclick={() => (query = '')}>
				{m.projects_clear_search()}
			</Button>
		{/if}
	</div>
{/snippet}

{#snippet projectCardItem(card: ProjectCardData, isMobile: boolean)}
	{@const acts = cardActions(card)}
	{@const primaryRun = cardPrimaryAction(card)}
	{@const bySora = card.kind !== 'web'}
	{@const isLive = card.status === 'live' && !bySora}
	{@const isMenuOpen = openMenuId === card.id}
	<li data-project={card.id} class="pj-li">
		<article
			aria-label={card.name}
			class="pj-card"
			data-selected={card.id === selectedId || undefined}
			data-status={card.status}
			data-menu-open={isMenuOpen || undefined}
		>
			<div class="pj-top">
				{#if bySora}
					<span class="pj-tile pj-tile-sora" aria-hidden="true">
						<Icon icon={card.kind === 'video' ? Clapperboard : Presentation} size={18} />
					</span>
				{:else}
					<span
						class="pj-tile"
						aria-hidden="true"
						style="background: var(--crew-{card.tone}-bg); color: var(--crew-{card.tone}-ink)"
					>
						{card.name.charAt(0).toUpperCase()}
					</span>
				{/if}

				<div class="pj-copy">
					{#if renamingId === card.id}
						<div class="pj-rename-box">
							<input
								bind:this={renameField}
								bind:value={renameCardDraft}
								type="text"
								aria-label={m.projects_rename_label()}
								spellcheck="false"
								onkeydown={(event) => renameKeydown(event, card)}
								onblur={() => (renamingId = null)}
								class="pj-rename-input outline-none"
							/>
						</div>
						<span class="pj-rename-hint">{m.projects_rename_hint()}</span>
					{:else}
						<h3 class="pj-name">
							<button
								type="button"
								class="pj-title-btn"
								aria-pressed={card.id === selectedId}
								onclick={() => select(card)}
							>
								{card.name}
							</button>
						</h3>
						<p class="pj-desc">{card.description}</p>
					{/if}
				</div>

				<div class="pj-more-wrap">
					{#if isMobile}
						<button
							type="button"
							class="pj-more-btn"
							aria-label={m.projects_actions({ name: card.name })}
							onclick={() => openCardSheet(card)}
						>
							<Icon icon={Ellipsis} size={18} />
						</button>
					{:else}
						<Popover
							bind:open={() => openMenuId === card.id, (v) => (openMenuId = v ? card.id : null)}
							align="end"
							ariaLabel={m.projects_actions({ name: card.name })}
						>
							{#snippet trigger()}
								<button
									type="button"
									class="pj-more-btn"
									aria-label={m.projects_actions({ name: card.name })}
									aria-haspopup="menu"
									aria-expanded={isMenuOpen}
									onclick={() => (openMenuId = isMenuOpen ? null : card.id)}
								>
									<Icon icon={Ellipsis} size={18} />
								</button>
							{/snippet}
							{#snippet content()}
								<div role="menu" aria-label={card.name} class="pj-menu" tabindex="-1" onkeydown={menuKeydown}>
									<button
										type="button"
										role="menuitem"
										class="pj-menu-item"
										onclick={() => {
											openMenuId = null;
											acts.onopen();
										}}
									>
										<span class="pj-menu-ic"><Icon icon={ArrowRight} size={14} /></span>
										<span class="pj-menu-label">{m.projects_menu_open()}</span>
									</button>
									{#if acts.onvisit && isLive}
										<button
											type="button"
											role="menuitem"
											class="pj-menu-item"
											onclick={() => {
												openMenuId = null;
												acts.onvisit?.();
											}}
										>
											<span class="pj-menu-ic"><Icon icon={Globe} size={14} /></span>
											<span class="pj-menu-label">{m.projects_menu_visit()}</span>
										</button>
									{/if}
									<span class="pj-menu-div" role="separator"></span>
									<button
										type="button"
										role="menuitem"
										class="pj-menu-item"
										onclick={() => {
											openMenuId = null;
											acts.onrename();
										}}
									>
										<span class="pj-menu-ic"><Icon icon={Pencil} size={14} /></span>
										<span class="pj-menu-label">{m.projects_menu_rename()}</span>
										<span class="pj-menu-key">F2</span>
									</button>
									<button
										type="button"
										role="menuitem"
										class="pj-menu-item"
										onclick={() => {
											openMenuId = null;
											acts.onduplicate();
										}}
									>
										<span class="pj-menu-ic"><Icon icon={Copy} size={14} /></span>
										<span class="pj-menu-label">{m.projects_menu_duplicate()}</span>
										<span class="pj-menu-key">⌘D</span>
									</button>
									{#if acts.onmove}
										<button
											type="button"
											role="menuitem"
											class="pj-menu-item"
											onclick={() => {
												openMenuId = null;
												acts.onmove?.();
											}}
										>
											<span class="pj-menu-ic"><Icon icon={FolderInput} size={14} /></span>
											<span class="pj-menu-label">{m.projects_menu_move()}</span>
										</button>
									{/if}
									<span class="pj-menu-div" role="separator"></span>
									{#if acts.onshare}
										<button
											type="button"
											role="menuitem"
											class="pj-menu-item"
											onclick={() => {
												openMenuId = null;
												acts.onshare?.();
											}}
										>
											<span class="pj-menu-ic"><Icon icon={Share2} size={14} /></span>
											<span class="pj-menu-label">{m.projects_menu_share()}</span>
										</button>
									{/if}
									<button
										type="button"
										role="menuitem"
										class="pj-menu-item"
										onclick={() => {
											openMenuId = null;
											acts.onexport();
										}}
									>
										<span class="pj-menu-ic"><Icon icon={Download} size={14} /></span>
										<span class="pj-menu-label">{m.projects_menu_export()}</span>
										<span class="pj-menu-key">⌘E</span>
									</button>
									<button
										type="button"
										role="menuitem"
										class="pj-menu-item"
										onclick={() => {
											openMenuId = null;
											acts.onsettings();
										}}
									>
										<span class="pj-menu-ic"><Icon icon={Settings} size={14} /></span>
										<span class="pj-menu-label">{m.projects_menu_settings()}</span>
									</button>
									<span class="pj-menu-div" role="separator"></span>
									{#if acts.ontakedown && isLive}
										<button
											type="button"
											role="menuitem"
											class="pj-menu-item"
											onclick={() => {
												openMenuId = null;
												acts.ontakedown?.();
											}}
										>
											<span class="pj-menu-ic"><Icon icon={EyeOff} size={14} /></span>
											<span class="pj-menu-label">{m.projects_menu_take_down()}</span>
										</button>
									{/if}
									<button
										type="button"
										role="menuitem"
										class="pj-menu-item pj-menu-danger"
										onclick={() => {
											openMenuId = null;
											acts.ondelete();
										}}
									>
										<span class="pj-menu-ic"><Icon icon={Trash2} size={14} /></span>
										<span class="pj-menu-label">{m.projects_menu_delete()}</span>
									</button>
								</div>
							{/snippet}
						</Popover>
					{/if}
				</div>
			</div>

			<div class="pj-status" data-tone={card.status}>
				<div class="pj-status-top">
					{#if card.status === 'building' || card.status === 'importing'}
						<span class="pj-working">
							<Mascot agent={bySora ? 'sora' : 'koda'} size={16} live mood="thinking" />
							<span>{cardStatusText(card)}</span>
						</span>
					{:else}
						<Badge tone={cardBadgeTone(card.status)} dot>{cardStatusText(card)}</Badge>
					{/if}
					{#if card.meta}
						<span class="pj-status-meta">{card.meta}</span>
					{/if}
				</div>
				{#if card.url}
					<a href={`https://${card.url}`} target="_blank" rel="noopener noreferrer" class="pj-url">
						<span class="pj-url-text">{card.url}</span>
						<Icon icon={ArrowUpRight} size={12} />
					</a>
				{:else if card.detail}
					<p class="pj-detail">{card.detail}</p>
				{/if}
			</div>

			<div class="pj-foot">
				<span class="pj-foot-meta">{card.footer}</span>
				<div class="pj-acts">
					{#if primaryRun}
						<Button variant={cardActionVariant(card)} size="sm" onclick={primaryRun}>
							{cardActionLabel(card)}
						</Button>
					{:else}
						<Button variant="secondary" size="sm" href={card.href}>
							<span>{m.projects_menu_open()}</span>
							<Icon icon={ArrowUpRight} size={13} />
						</Button>
					{/if}
				</div>
			</div>
		</article>
	</li>
{/snippet}

{#snippet desktopDetail(card: ProjectCardData)}
	{@const read = about[card.id]}
	{@const bySora = card.kind !== 'web'}
	{@const parts = panelParts(card, read)}
	{@const live = liveLine(card, read, now)}
	{@const madeInfo = (made?.id === card.id ? made.facts : { files: bySora ? m.projects_files_none() : undefined }) as { size?: string; versions?: string; files?: string }}
	{@const rows = bySora
		? [
				{ icon: KIND_ICON[card.kind], key: card.kind === 'video' ? m.projects_part_scenes() : m.projects_part_slides(), value: madeInfo.size ?? '—', code: false },
				{ icon: History, key: m.projects_part_versions(), value: madeInfo.versions ?? '—', code: false },
				{ icon: card.kind === 'video' ? FileVideo : FileText, key: m.projects_part_files(), value: madeInfo.files ?? '—', code: false },
				{ icon: Users, key: m.projects_part_members(), value: parts.members, code: false },
			]
		: [
				{ icon: GitBranch, key: m.projects_part_code(), value: parts.code, code: true },
				{ icon: Globe, key: m.projects_part_url(), value: parts.url, code: false },
				{ icon: Database, key: m.projects_part_data(), value: parts.data, code: false },
				{ icon: Rocket, key: m.projects_part_deploys(), value: parts.deploys, code: false },
				{ icon: Users, key: m.projects_part_members(), value: parts.members, code: false },
			]}
	{@const chats = projectChats(data.chats, card, now)}

	<div class="dp-scrim" role="presentation" onclick={closePanel}></div>
	<aside aria-label={card.name} class="dp-panel" data-nv-scroll>
		<div class="dp-top">
			<div class="dp-id">
				{#if bySora}
					<span class="pj-tile pj-tile-sora" aria-hidden="true">
						<Icon icon={KIND_ICON[card.kind]} size={16} />
					</span>
				{:else}
					<span
						class="pj-tile"
						aria-hidden="true"
						style="background: var(--crew-{card.tone}-bg); color: var(--crew-{card.tone}-ink)"
					>
						{card.name.charAt(0).toUpperCase()}
					</span>
				{/if}
				<div class="dp-id-copy">
					<h2 class="dp-name">{card.name}</h2>
					{#if live}
						<p class="dp-live">
							<span class="dp-live-dot" aria-hidden="true"></span>
							<span>{live}</span>
						</p>
					{/if}
				</div>
				<Button variant="ghost" size="sm" iconOnly ariaLabel={m.action_close()} onclick={closePanel}>
					<Icon icon={X} size={16} />
				</Button>
			</div>

			<div
				class="dp-preview"
				role="img"
				aria-label={m.projects_detail_preview({ name: card.name })}
				style={bySora ? undefined : `background: var(--crew-${card.tone}-bg); color: var(--crew-${card.tone}-ink)`}
			>
				{#if bySora}
					<Icon icon={card.kind === 'video' ? Clapperboard : Presentation} size={26} />
				{:else}
					<span class="dp-preview-glyph" aria-hidden="true">{card.name.charAt(0).toUpperCase()}</span>
				{/if}
			</div>

			<div class="dp-actions">
				<Button variant="primary" width="full" href={card.href}>
					<span>{card.kind === 'presentation' ? m.projects_open_presentation() : card.kind === 'video' ? m.projects_open_video() : m.projects_menu_open()}</span>
					<Icon icon={ArrowRight} size={14} />
				</Button>
				{#if card.liveUrl}
					<Button variant="secondary" href={`https://${card.liveUrl}`} target="_blank">
						<span>{m.projects_detail_visit()}</span>
						<Icon icon={ArrowUpRight} size={14} />
					</Button>
				{/if}
			</div>
		</div>

		<section class="dp-sec">
			<h3 class="dp-sec-title">{m.projects_detail_parts()}</h3>
			<dl class="dp-dl">
				{#each rows as row (row.key)}
					<div class="dp-row">
						<span class="dp-row-ic" aria-hidden="true"><Icon icon={row.icon} size={14} /></span>
						<dt class="dp-dt">{row.key}</dt>
						<dd class="dp-dd">{row.value}</dd>
						{#if row.code}
							<button type="button" class="dp-inline-btn" onclick={workspaceLink(card, 'export')}>
								<Icon icon={Download} size={12} />
								<span>{m.projects_detail_export()}</span>
							</button>
						{/if}
					</div>
				{/each}
			</dl>
		</section>

		<section class="dp-sec">
			<div class="dp-sec-bar">
				<h3 class="dp-sec-title">{m.projects_detail_chats()}</h3>
				<span class="dp-sec-count">{chats.length}</span>
			</div>
			<div class="dp-chats">
				{#each chats as chat (chat.href)}
					<a href={chat.href} class="dp-chat-row">
						<Mascot agent={bySora ? 'sora' : 'koda'} size={20} live />
						<span class="dp-chat-title">{chat.title}</span>
						<span class="dp-chat-age">{chat.age}</span>
					</a>
				{/each}
			</div>

			{#if asking}
				<form
					class="dp-ask-box"
					data-asking
					aria-label={m.projects_ask_label({ name: card.name })}
					onsubmit={(event) => {
						event.preventDefault();
						void sendAsk(card, question);
					}}
				>
					<div class="dp-ask-top">
						<Mascot agent={bySora ? 'sora' : 'koda'} size={20} />
						<textarea
							bind:value={question}
							rows="2"
							aria-label={m.projects_ask_label({ name: card.name })}
							placeholder={m.projects_detail_ask()}
							onkeydown={(event) => askKeydown(event, card)}
							class="dp-ask-input outline-none"
						></textarea>
					</div>
					<div class="dp-ask-foot">
						<span class="dp-ask-hint">{m.projects_ask_hint_chat({ name: card.name })}</span>
						<Button type="submit" variant="primary" size="sm" iconOnly ariaLabel={m.composer_send()} disabled={!question.trim()}>
							<Icon icon={ArrowUp} size={14} />
						</Button>
					</div>
				</form>
			{:else}
				<button type="button" class="dp-ask-trigger" onclick={startAsking}>
					<Icon icon={Plus} size={14} />
					<span>{bySora ? m.projects_detail_ask_sora() : m.projects_detail_ask()}</span>
				</button>
			{/if}
		</section>
	</aside>
{/snippet}

{#snippet phoneDetail(card: ProjectCardData)}
	{@const read = about[card.id]}
	{@const broke = card.status === 'failed' || card.status === 'down' || card.status === 'attention'}
	{@const run = cardPrimaryAction(card)}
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
				aria-label={m.projects_actions({ name: card.name })}
				onclick={() => (phoneSheet = { kind: 'card', card })}
			>
				<Icon icon={Ellipsis} size={18} />
			</button>
		</header>

		<div class="mp-scroll mp-scroll-det" data-nv-scroll>
			{#if broke && card.status === 'attention'}
				<div class="mp-attn-banner" role="status">
					<div class="mp-attn-copy">
						<p class="mp-attn-title">{cardStatusText(card)}</p>
						{#if card.detail}
							<p class="mp-attn-detail">{card.detail}</p>
						{/if}
					</div>
					{#if run}
						<Button variant="primary" size="sm" onclick={run}>{m.projects_action_answer()}</Button>
					{/if}
				</div>
			{:else if broke}
				<StateBanner
					kind="error"
					title={card.statusLabel ?? (card.status === 'failed' ? alertTitle(card, read) : m.projects_status_down())}
					detail={card.detail ?? ''}
					actionLabel={run ? cardActionLabel(card) : undefined}
					onAction={run}
				/>
			{/if}

			<div class="mp-det-actions">
				<Button variant="primary" href={card.href}>
					<span>{m.projects_menu_open()}</span>
					<Icon icon={ArrowUpRight} size={15} />
				</Button>
				{#if card.liveUrl}
					<Button variant="secondary" href={`https://${card.liveUrl}`} target="_blank">
						<Icon icon={ExternalLink} size={14} />
						<span>{m.projects_detail_visit()}</span>
					</Button>
				{/if}
			</div>

			<section class="mp-det-sec">
				<h2 class="mp-det-head">{m.projects_detail_parts()}</h2>
				<dl class="mp-det-card">
					{#each partRows as part (part.label)}
						<div class="mp-det-row">
							<dt class="mp-det-k">{part.label}</dt>
							<dd class="mp-det-v">{part.value}</dd>
						</div>
					{/each}
				</dl>
			</section>

			{#if chats.length > 0}
				<section class="mp-det-sec">
					<h2 class="mp-det-head">{m.projects_detail_chats()}</h2>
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
				void sendAsk(card, question);
			}}
		>
			<div class="mp-bottom-pill" data-nv-search-field>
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

{#snippet sharedDialogs()}
	<Dialog
		open={stopOpen}
		title={m.projects_stop_title({ name: stopCard?.name ?? '' })}
		size="sm"
		onclose={() => (stopOpen = false)}
	>
		<p class="dlg-body">{m.projects_stop_body_plain()}</p>
		{#snippet footer()}
			<div class="dlg-acts">
				{#if stopCard}
					<Button
						variant="secondary"
						onclick={() => {
							const chosen = stopCard;
							stopOpen = false;
							if (chosen) workspaceLink(chosen, 'export')();
						}}
					>
						{m.projects_stop_export_first()}
					</Button>
				{/if}
				<Button variant="ghost" onclick={() => (stopOpen = false)}>
					{m.projects_keep_building()}
				</Button>
				<Button
					variant="danger"
					onclick={() => {
						const chosen = stopCard;
						stopOpen = false;
						if (chosen) void stop(chosen);
					}}
				>
					{m.projects_action_stop()}
				</Button>
			</div>
		{/snippet}
	</Dialog>

	<Dialog
		open={deployOpen}
		title={m.projects_deploy_title({ name: deployCard?.name ?? '' })}
		subtitle={m.projects_deploy_body({ files: deployCard?.files ?? 0 })}
		size="sm"
		onclose={() => (deployOpen = false)}
	>
		<dl class="dlg-facts">
			<div class="dlg-fact-row">
				<dt>{m.projects_fact_url()}</dt>
				<dd>{baseDomain ? m.projects_deploy_new_url({ domain: baseDomain }) : m.projects_deploy_new_url_plain()}</dd>
			</div>
			<div class="dlg-fact-row">
				<dt>{m.projects_fact_data()}</dt>
				<dd>{deployData || m.projects_data_none()}</dd>
			</div>
		</dl>
		{#snippet footer()}
			<div class="dlg-two">
				<Button variant="secondary" onclick={() => (deployOpen = false)}>{m.action_cancel()}</Button>
				<Button
					variant="primary"
					onclick={() => {
						const chosen = deployCard;
						deployOpen = false;
						if (chosen) void deploy(chosen);
					}}
				>
					{m.projects_action_deploy()}
				</Button>
			</div>
		{/snippet}
	</Dialog>

	<Dialog
		open={moveOpen}
		title={m.projects_move_title({ name: moveCard?.name ?? '' })}
		size="sm"
		onclose={() => (moveOpen = false)}
	>
		<div class="sheet-list" role="radiogroup" aria-label={m.workspace_switcher()} tabindex="-1" onkeydown={moveKeydown}>
			{#each moveChoices as choice, idx (choice.id)}
				{@const checked = moveValue === choice.id && !choice.current}
				<button
					bind:this={moveButtons[idx]}
					type="button"
					role="radio"
					aria-checked={checked}
					aria-disabled={choice.current || undefined}
					class="sheet-row"
					data-chosen={checked}
					data-disabled={choice.current || undefined}
					onclick={() => {
						if (!choice.current) moveValue = choice.id;
					}}
				>
					<span
						class="move-tile"
						aria-hidden="true"
						style={choice.tone === 'plain' ? undefined : `background: var(--crew-${choice.tone}-bg); color: var(--crew-${choice.tone}-ink)`}
					>
						{choice.name.charAt(0).toUpperCase()}
					</span>
					<span class="sheet-copy">
						<span class="sheet-label">{choice.name}</span>
						{#if choice.meta}
							<span class="sheet-sub">{choice.meta}</span>
						{/if}
					</span>
					{#if checked}
						<span class="sheet-check"><Icon icon={Check} size={16} /></span>
					{/if}
				</button>
			{/each}
		</div>
		{#if moveValue}
			{@const chosenTarget = moveChoices.find((one) => one.id === moveValue && !one.current)}
			{@const currentTarget = moveChoices.find((one) => one.current)}
			{#if chosenTarget}
				<div class="dlg-note" aria-live="polite">
					<p>{m.projects_move_members({ members: chosenTarget.members, workspace: chosenTarget.name, chats: moveCard ? data.chats.filter((c) => c.project === moveCard?.id).length : 0, current: currentTarget?.name ?? '' })}</p>
					<p>{chosenTarget.owner ? m.projects_move_new_owner({ owner: chosenTarget.owner, workspace: chosenTarget.name }) : m.projects_move_stays()}</p>
				</div>
			{/if}
		{/if}
		{#snippet footer()}
			<div class="dlg-two">
				<Button variant="secondary" onclick={() => (moveOpen = false)}>{m.action_cancel()}</Button>
				<Button
					variant="primary"
					disabled={!moveValue}
					onclick={() => {
						const chosen = moveCard;
						const target = moveValue;
						moveOpen = false;
						if (chosen && target) void move(chosen, target);
					}}
				>
					{m.projects_move_action()}
				</Button>
			</div>
		{/snippet}
	</Dialog>

	<Dialog
		open={deleting !== null}
		title={m.projects_delete_title({ name: deleting?.name ?? '' })}
		size="sm"
		onclose={() => (deleting = null)}
	>
		<p class="dlg-body">{m.projects_delete_body()}</p>
		{#snippet footer()}
			<div class="dlg-two">
				<Button variant="secondary" onclick={() => (deleting = null)}>{m.action_cancel()}</Button>
				<Button variant="danger" loading={busy} onclick={remove}>{m.projects_delete()}</Button>
			</div>
		{/snippet}
	</Dialog>

	<Dialog
		open={workspaceDialogOpen}
		title={m.projects_phone_workspaces()}
		subtitle={m.projects_phone_workspaces_body()}
		size="sm"
		onclose={() => (workspaceDialogOpen = false)}
	>
		{@render workspaceSheetContent(() => (workspaceDialogOpen = false))}
	</Dialog>
{/snippet}

{#snippet workspaceSheetContent(closeFn: () => void)}
	<div class="sheet-list">
		{#each workspaces as ws (ws.id)}
			<button
				type="button"
				class="sheet-row"
				data-chosen={ws.id === orgId}
				onclick={() => {
					const chosenId = ws.id;
					closeFn();
					if (chosenId !== orgId) void chooseWorkspace(chosenId);
				}}
			>
				<span class="sheet-copy">
					<span class="sheet-label">{ws.name}</span>
					{#if ws.meta}
						<span class="sheet-sub">{ws.meta}</span>
					{/if}
				</span>
				{#if ws.id === orgId}
					<span class="sheet-check"><Icon icon={Check} size={16} /></span>
				{/if}
			</button>
		{/each}
		<span class="sheet-div" role="separator"></span>
		<button
			type="button"
			class="sheet-row"
			onclick={() => {
				closeFn();
				void goto('/settings/workspaces');
			}}
		>
			<span class="sheet-ic"><Icon icon={Plus} size={18} /></span>
			<span class="sheet-label">{m.workspace_create()}</span>
		</button>
		{#if workspaceHref}
			<button
				type="button"
				class="sheet-row"
				onclick={() => {
					const href = workspaceHref;
					closeFn();
					if (href) void goto(href);
				}}
			>
				<span class="sheet-ic"><Icon icon={Settings} size={18} /></span>
				<span class="sheet-label">{m.projects_phone_workspace_settings()}</span>
			</button>
		{/if}
	</div>
{/snippet}

{#snippet phoneSheets()}
	{#if phoneSheet?.kind === 'card'}
		{@const card = phoneSheet.card}
		{@const acts = cardActions(card)}
		<Dialog open title={card.name} subtitle={detailLine(card, about[card.id], now)} onclose={sheetClosed('card')}>
			<div class="sheet-list">
				<button
					type="button"
					class="sheet-row"
					onclick={() => {
						phoneSheet = null;
						acts.onopen();
					}}
				>
					<span class="sheet-ic"><Icon icon={ArrowUpRight} size={18} /></span>
					<span class="sheet-label">{m.projects_menu_open()}</span>
				</button>
				{#if acts.onvisit}
					<button
						type="button"
						class="sheet-row"
						onclick={() => {
							phoneSheet = null;
							acts.onvisit?.();
						}}
					>
						<span class="sheet-ic"><Icon icon={ExternalLink} size={18} /></span>
						<span class="sheet-label">{m.projects_menu_visit()}</span>
					</button>
				{/if}
				<button
					type="button"
					class="sheet-row"
					onclick={() => {
						renameDraft = card.name;
						phoneSheet = { kind: 'rename', card };
					}}
				>
					<span class="sheet-ic"><Icon icon={Pencil} size={18} /></span>
					<span class="sheet-label">{m.projects_menu_rename()}</span>
				</button>
				<button
					type="button"
					class="sheet-row"
					onclick={() => {
						phoneSheet = null;
						acts.onduplicate();
					}}
				>
					<span class="sheet-ic"><Icon icon={Copy} size={18} /></span>
					<span class="sheet-label">{m.projects_menu_duplicate()}</span>
				</button>
				{#if acts.onmove}
					<button
						type="button"
						class="sheet-row"
						onclick={() => {
							phoneSheet = null;
							acts.onmove?.();
						}}
					>
						<span class="sheet-ic"><Icon icon={FolderInput} size={18} /></span>
						<span class="sheet-label">{m.projects_menu_move()}</span>
					</button>
				{/if}
				{#if acts.onshare}
					<button
						type="button"
						class="sheet-row"
						onclick={() => {
							phoneSheet = null;
							acts.onshare?.();
						}}
					>
						<span class="sheet-ic"><Icon icon={Share2} size={18} /></span>
						<span class="sheet-label">{m.projects_menu_share()}</span>
					</button>
				{/if}
				<button
					type="button"
					class="sheet-row"
					onclick={() => {
						phoneSheet = null;
						acts.onexport();
					}}
				>
					<span class="sheet-ic"><Icon icon={Download} size={18} /></span>
					<span class="sheet-label">{m.projects_menu_export()}</span>
				</button>
				<button
					type="button"
					class="sheet-row"
					onclick={() => {
						phoneSheet = null;
						acts.onsettings();
					}}
				>
					<span class="sheet-ic"><Icon icon={Settings} size={18} /></span>
					<span class="sheet-label">{m.projects_menu_settings()}</span>
				</button>
				<span class="sheet-div" role="separator"></span>
				<button
					type="button"
					class="sheet-row sheet-danger"
					onclick={() => {
						phoneSheet = null;
						acts.ondelete();
					}}
				>
					<span class="sheet-ic"><Icon icon={Trash2} size={18} /></span>
					<span class="sheet-label">{m.projects_delete()}</span>
				</button>
			</div>
		</Dialog>
	{/if}

	{#if phoneSheet?.kind === 'rename'}
		{@const targetCard = phoneSheet.card}
		<Dialog open title={m.projects_rename_title()} size="sm" onclose={sheetClosed('rename')}>
			<form
				class="mp-form"
				onsubmit={(event) => {
					event.preventDefault();
					const next = renameDraft.trim();
					phoneSheet = null;
					if (next) void rename(targetCard, next);
				}}
			>
				<Input bind:value={renameDraft} label={m.projects_rename_label()} required />
				<div class="dlg-two">
					<Button variant="secondary" onclick={() => (phoneSheet = null)}>{m.action_cancel()}</Button>
					<Button type="submit" variant="primary" disabled={!renameDraft.trim()}>{m.workspace_rename_save()}</Button>
				</div>
			</form>
		</Dialog>
	{/if}

	<Dialog
		open={phoneSheet?.kind === 'new'}
		title={m.projects_phone_new_title()}
		subtitle={m.projects_phone_new_body()}
		onclose={sheetClosed('new')}
	>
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
			<Segmented
				ariaLabel={m.project_kind_label()}
				options={kindOptions}
				value={newKind}
				onchange={(next) => (newKind = next === 'presentation' || next === 'video' ? next : 'web')}
			/>
			<Textarea
				bind:value={description}
				rows={4}
				label={m.projects_composer_label()}
				placeholder={composerPlaceholder}
			/>
			<Button type="submit" variant="primary" width="full" loading={starting} disabled={!description.trim() || starting}>
				{createLabel}
			</Button>
		</form>
	</Dialog>

	<Dialog open={phoneSheet?.kind === 'sort'} title={m.projects_phone_sort_title()} size="sm" onclose={sheetClosed('sort')}>
		<div class="sheet-list">
			{#each SORT_OPTIONS as opt (opt)}
				<button
					type="button"
					class="sheet-row"
					aria-pressed={opt === sort}
					data-chosen={opt === sort}
					onclick={() => {
						sort = opt;
						phoneSheet = null;
					}}
				>
					<span class="sheet-ic"><Icon icon={SORT_ICON[opt]} size={18} /></span>
					<span class="sheet-label">{sortLabel(opt, true)}</span>
					{#if opt === sort}
						<span class="sheet-check"><Icon icon={Check} size={16} /></span>
					{/if}
				</button>
			{/each}
		</div>
	</Dialog>

	<Dialog
		open={phoneSheet?.kind === 'workspace'}
		title={m.projects_phone_workspaces()}
		subtitle={m.projects_phone_workspaces_body()}
		size="sm"
		onclose={sheetClosed('workspace')}
	>
		{@render workspaceSheetContent(() => (phoneSheet = null))}
	</Dialog>
{/snippet}

<style>
	.apps-shell {
		position: relative;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		height: 100%;
		overflow: hidden;
		background: var(--nv-bg);
	}

	.apps-pane {
		container-type: inline-size;
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow-y: auto;
		scroll-padding-block-start: 84px;
	}

	.apps-head {
		position: sticky;
		top: 0;
		z-index: 20;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 18px 28px 14px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 88%, transparent);
		backdrop-filter: blur(12px);
		-webkit-backdrop-filter: blur(12px);
	}

	.apps-head-copy {
		min-width: 0;
	}

	.apps-head h1 {
		margin: 0;
		font-size: 22px;
		font-weight: 600;
		letter-spacing: -0.02em;
		color: var(--nv-text);
	}

	.apps-head p {
		margin: 3px 0 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.apps-head-acts {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.apps-count {
		font-size: 12.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.ws-btn {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		height: 34px;
		max-width: 220px;
		padding: 0 11px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.ws-btn:hover {
		background: var(--nv-surface-hover);
		border-color: var(--nv-border-strong);
	}

	.ws-dot {
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.ws-label {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.apps-body {
		display: flex;
		flex-direction: column;
		gap: 20px;
		padding: 20px 28px 28px;
	}

	.pc-inner {
		display: flex;
		flex-direction: column;
		overflow: hidden;
	}

	.pc-top {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 14px 16px;
		flex-wrap: wrap;
	}

	.pc-mascot {
		display: inline-flex;
		flex-shrink: 0;
	}

	.pc-input {
		flex: 1 1 220px;
		min-width: 0;
		padding: 4px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-family: inherit;
		font-size: 14.5px;
		line-height: 1.5;
		resize: none;
	}

	.pc-input::placeholder {
		color: var(--nv-text-3);
	}

	.pc-kind {
		flex-shrink: 0;
	}

	.pc-foot {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		padding: 10px 14px 12px 16px;
		border-top: 1px solid var(--nv-border);
	}

	.pc-chips {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
		margin: 0;
		padding: 0;
		list-style: none;
		min-width: 0;
	}

	.pc-chip {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 28px;
		padding: 0 9px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 12px;
		white-space: nowrap;
	}

	.pc-chip-btn {
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.pc-chip-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.pc-chip-btn[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.pc-options {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 14px 16px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
	}

	.pc-opt-row {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.pc-opt-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.pc-opt-ic[data-on='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.pc-opt-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.pc-opt-title {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.pc-opt-hint {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.pc-seo {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.pc-seo-preview {
		display: flex;
		overflow: hidden;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.pc-seo-preview[data-large='true'] {
		flex-direction: column;
	}

	.pc-seo-img {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 96px;
		min-height: 76px;
		flex-shrink: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		overflow: hidden;
	}

	.pc-seo-preview[data-large='true'] .pc-seo-img {
		width: 100%;
		height: 112px;
	}

	.pc-seo-img img {
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.pc-seo-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		justify-content: center;
		gap: 2px;
		padding: 10px 12px;
	}

	.pc-seo-host {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.pc-seo-t {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.pc-seo-d {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.pc-seo-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 10px;
	}

	.pc-seo-banner-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.pc-seo-banner-row :global(.pc-seo-url) {
		flex: 1 1 200px;
	}

	.pc-seo-card-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.apps-toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
	}

	.filter-pills {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}

	.f-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
		min-height: 34px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.f-pill:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.f-pill[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.f-count {
		font-size: 11.5px;
		opacity: 0.78;
		font-variant-numeric: tabular-nums;
	}

	.toolbar-end {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}

	.search-box {
		display: flex;
		height: 34px;
		width: 240px;
		max-width: 100%;
		align-items: center;
		gap: 8px;
		padding: 0 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-3);
		transition: border-color var(--nv-dur-fast) ease, box-shadow var(--nv-dur-fast) ease;
	}

	.search-box input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
	}

	.search-box input::placeholder {
		color: var(--nv-text-3);
	}

	.search-box input::-webkit-search-cancel-button {
		appearance: none;
	}

	.pj-clear {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		border: 0;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		cursor: pointer;
		flex-shrink: 0;
	}

	.sort-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 34px;
		padding: 0 11px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.sort-btn:hover {
		background: var(--nv-surface-hover);
		border-color: var(--nv-border-strong);
		color: var(--nv-text);
	}

	.apps-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
		gap: 14px;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.pj-li {
		display: flex;
		min-width: 0;
	}

	.pj-card {
		container-type: inline-size;
		position: relative;
		display: flex;
		min-width: 0;
		width: 100%;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.pj-card:hover {
		border-color: var(--nv-border-strong);
	}

	.pj-card[data-selected='true'] {
		border-color: var(--nv-accent);
		box-shadow: 0 0 0 1px var(--nv-accent), var(--nv-specular);
	}

	.pj-card[data-menu-open='true'] {
		z-index: 30;
	}

	.pj-top {
		display: flex;
		align-items: flex-start;
		gap: 11px;
	}

	.pj-tile {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border-radius: var(--nv-r-md);
		font-size: 15px;
		font-weight: 700;
		flex-shrink: 0;
	}

	.pj-tile-sora {
		background: var(--nv-violet-soft);
		color: var(--nv-violet);
	}

	.pj-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.pj-name {
		margin: 0;
		font-size: 14.5px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.pj-title-btn {
		display: block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		font: inherit;
		text-align: left;
		cursor: pointer;
	}

	.pj-title-btn::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: var(--nv-r-lg);
	}

	.pj-desc {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.4;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.pj-rename-box {
		position: relative;
		z-index: 2;
		display: flex;
		align-items: center;
		border-radius: var(--nv-r-xs);
		border: 1px solid var(--nv-accent);
		background: var(--nv-bg);
		padding: 2px 8px;
	}

	.pj-rename-input {
		width: 100%;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
		font-weight: 500;
	}

	.pj-rename-hint {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.pj-more-wrap {
		position: relative;
		z-index: 2;
		flex-shrink: 0;
	}

	.pj-more-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border: 0;
		border-radius: var(--nv-r-sm);
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.pj-more-btn:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.pj-status {
		display: flex;
		flex-direction: column;
		gap: 6px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.pj-status[data-tone='failed'],
	.pj-status[data-tone='down'] {
		border-color: color-mix(in oklab, var(--nv-danger) 28%, transparent);
		background: var(--nv-danger-soft);
	}

	.pj-status[data-tone='attention'] {
		border-color: color-mix(in oklab, var(--nv-warn) 32%, transparent);
		background: var(--nv-warn-soft);
	}

	.pj-status-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.pj-working {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		font-size: 12.5px;
		font-weight: 600;
		color: var(--nv-warn);
	}

	.pj-status-meta {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pj-url {
		position: relative;
		z-index: 2;
		display: inline-flex;
		align-items: center;
		gap: 5px;
		min-width: 0;
		max-width: 100%;
		font-size: 12px;
		color: var(--nv-text-2);
		text-decoration: none;
	}

	.pj-url:hover {
		color: var(--nv-accent-text);
	}

	.pj-url-text {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pj-detail {
		margin: 0;
		font-size: 12px;
		color: var(--nv-text-2);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pj-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
		margin-top: auto;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
	}

	.pj-foot-meta {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pj-acts {
		position: relative;
		z-index: 2;
		display: flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
	}

	.pj-menu {
		display: flex;
		flex-direction: column;
		gap: 2px;
		min-width: 210px;
	}

	.pj-menu-title {
		margin: 0;
		padding: 6px 10px 4px;
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-3);
		letter-spacing: 0.04em;
		text-transform: uppercase;
	}

	.pj-menu-item {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		min-height: 34px;
		padding: 0 10px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.pj-menu-item:hover,
	.pj-menu-item:focus-visible,
	.pj-menu-item[data-chosen='true'] {
		background: var(--nv-surface-2);
	}

	.pj-menu-danger {
		color: var(--nv-danger);
	}

	.pj-menu-ic {
		display: inline-flex;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.pj-menu-danger .pj-menu-ic {
		color: var(--nv-danger);
	}

	.pj-menu-label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.pj-menu-key {
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.pj-menu-check {
		display: inline-flex;
		color: var(--nv-accent-text);
	}

	.pj-menu-div {
		height: 1px;
		margin: 4px 6px;
		background: var(--nv-border);
	}

	.first-sec {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 20px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.first-head {
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.first-title {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.first-body {
		margin: 2px 0 0;
		font-size: 13px;
		color: var(--nv-text-2);
	}

	.first-label {
		margin: 4px 0 0;
		font-size: 11.5px;
		font-weight: 600;
		color: var(--nv-text-3);
		letter-spacing: 0.04em;
		text-transform: uppercase;
	}

	.starter-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 240px), 1fr));
		gap: 10px;
	}

	.starter-card {
		display: flex;
		align-items: center;
		gap: 11px;
		padding: 13px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease;
	}

	.starter-card:hover {
		background: var(--nv-surface-hover);
		border-color: var(--nv-border-strong);
	}

	.starter-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		flex-shrink: 0;
	}

	.starter-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.starter-name {
		font-size: 13px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.starter-meta {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.starter-arrow {
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.pj-empty {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
		gap: 8px;
		padding: 44px 20px;
		border-radius: var(--nv-r-lg);
		border: 1px dashed var(--nv-border-strong);
		background: var(--nv-surface);
	}

	.pj-empty-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		margin-bottom: 4px;
	}

	.pj-empty-title {
		margin: 0;
		font-size: 15.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.pj-empty-body {
		margin: 0 0 8px;
		max-width: 38ch;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.pj-skel-card {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
		border-radius: var(--nv-r-lg);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
	}

	.pj-skel-head {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.pj-skel-lines {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 6px;
	}

	.dp-scrim {
		display: none;
	}

	.dp-panel {
		display: flex;
		width: 344px;
		flex-shrink: 0;
		flex-direction: column;
		overflow-y: auto;
		border-inline-start: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.dp-top {
		display: flex;
		flex-direction: column;
		gap: 14px;
		padding: 18px 20px 16px;
		border-bottom: 1px solid var(--nv-border);
	}

	.dp-id {
		display: flex;
		align-items: center;
		gap: 10px;
	}

	.dp-id-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 2px;
	}

	.dp-name {
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 15px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.dp-live {
		margin: 0;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.dp-live-dot {
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.dp-preview {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 126px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-violet-soft);
		color: var(--nv-violet);
	}

	.dp-preview-glyph {
		font-size: 36px;
		font-weight: 700;
	}

	.dp-actions {
		display: flex;
		gap: 8px;
	}

	.dp-sec {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 16px 20px;
		border-bottom: 1px solid var(--nv-border);
	}

	.dp-sec:last-child {
		border-bottom: 0;
	}

	.dp-sec-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.dp-sec-title {
		margin: 0;
		font-size: 11.5px;
		font-weight: 600;
		letter-spacing: 0.04em;
		text-transform: uppercase;
		color: var(--nv-text-3);
	}

	.dp-sec-count {
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.dp-dl {
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.dp-row {
		display: flex;
		align-items: center;
		gap: 8px;
		font-size: 12.5px;
	}

	.dp-row-ic {
		display: inline-flex;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.dp-dt {
		width: 68px;
		flex-shrink: 0;
		color: var(--nv-text-2);
	}

	.dp-dd {
		margin: 0;
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--nv-text);
		font-weight: 500;
	}

	.dp-inline-btn {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		padding: 2px 6px;
		border: 0;
		border-radius: var(--nv-r-xs);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 11.5px;
		cursor: pointer;
	}

	.dp-inline-btn:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.dp-chats {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.dp-chat-row {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 8px 10px;
		border-radius: var(--nv-r-sm);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		text-decoration: none;
		transition: background var(--nv-dur-fast) ease;
	}

	.dp-chat-row:hover {
		background: var(--nv-surface-hover);
	}

	.dp-chat-title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
	}

	.dp-chat-age {
		font-size: 11.5px;
		color: var(--nv-text-3);
		flex-shrink: 0;
	}

	.dp-ask-trigger {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		align-self: flex-start;
		padding: 6px 0;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.dp-ask-trigger:hover {
		color: var(--nv-text);
	}

	.dp-ask-box {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-accent);
		background: var(--nv-surface);
	}

	.dp-ask-top {
		display: flex;
		gap: 8px;
		align-items: flex-start;
	}

	.dp-ask-input {
		flex: 1;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-family: inherit;
		font-size: 13px;
		line-height: 1.45;
		resize: none;
	}

	.dp-ask-foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.dp-ask-hint {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.dlg-body {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.dlg-acts {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	.dlg-two {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 8px;
		width: 100%;
	}

	.dlg-two :global(.nv-btn) {
		width: 100%;
	}

	.dlg-facts {
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 12px;
		border-radius: var(--nv-r-md);
		background: var(--nv-bg);
		border: 1px solid var(--nv-border);
	}

	.dlg-fact-row {
		display: flex;
		gap: 10px;
		font-size: 12.5px;
	}

	.dlg-fact-row dt {
		width: 56px;
		flex-shrink: 0;
		color: var(--nv-text-3);
	}

	.dlg-fact-row dd {
		margin: 0;
		flex: 1;
		min-width: 0;
		color: var(--nv-text);
		word-break: break-word;
	}

	.dlg-note {
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 10px 12px;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.dlg-note p {
		margin: 0;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-2);
	}

	.move-tile {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: var(--nv-r-sm);
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-size: 12.5px;
		font-weight: 600;
		flex-shrink: 0;
	}

	.sheet-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.sheet-row {
		display: flex;
		align-items: center;
		gap: 12px;
		width: 100%;
		min-height: 46px;
		padding: 8px 12px;
		border: 0;
		border-radius: var(--nv-r-md);
		background: transparent;
		color: var(--nv-text);
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease;
	}

	.sheet-row:hover,
	.sheet-row[data-chosen='true'] {
		background: var(--nv-surface-2);
	}

	.sheet-row[data-disabled='true'] {
		opacity: 0.55;
		cursor: default;
	}

	.sheet-danger .sheet-ic,
	.sheet-danger .sheet-label {
		color: var(--nv-danger);
	}

	.sheet-ic {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 22px;
		color: var(--nv-text-2);
		flex-shrink: 0;
	}

	.sheet-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.sheet-label {
		font-size: 14.5px;
		font-weight: 500;
		color: var(--nv-text);
	}

	.sheet-sub {
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.sheet-check {
		margin-inline-start: auto;
		display: inline-flex;
		color: var(--nv-accent-text);
	}

	.sheet-div {
		height: 1px;
		margin: 6px 4px;
		background: var(--nv-border);
	}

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
		border-radius: var(--nv-r-pill);
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 600;
		box-shadow: var(--nv-shadow-card);
		cursor: pointer;
	}

	.mp-ws-dot {
		width: 7px;
		height: 7px;
		border-radius: var(--nv-r-pill);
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
		border-radius: var(--nv-r-pill);
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 86%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		color: var(--nv-text);
		display: inline-flex;
		align-items: center;
		justify-content: center;
		cursor: pointer;
		box-shadow: var(--nv-shadow-card);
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
		border-radius: var(--nv-r-pill);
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

	.mp-cards {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mp-skel-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.mp-banner-wrap {
		padding-top: 8px;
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
		border-radius: var(--nv-r-pill);
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 82%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 90%, transparent);
		backdrop-filter: blur(16px);
		-webkit-backdrop-filter: blur(16px);
		color: var(--nv-text-3);
		box-shadow: var(--nv-shadow-float);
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
		appearance: none;
	}

	.mp-ask-send {
		width: 34px;
		height: 34px;
		border-radius: var(--nv-r-pill);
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
		border-radius: var(--nv-r-pill);
		border: 1px solid color-mix(in oklab, var(--nv-border-strong) 80%, transparent);
		background: color-mix(in oklab, var(--nv-surface) 88%, transparent);
		backdrop-filter: blur(14px);
		-webkit-backdrop-filter: blur(14px);
		box-shadow: var(--nv-shadow-card);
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
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 130px), 1fr));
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
		margin: 0;
		display: flex;
		flex-direction: column;
		border-radius: var(--nv-r-lg);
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
		flex-shrink: 0;
	}

	.mp-det-v,
	.mp-det-chat-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 500;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mp-attn-banner {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 14px;
		border-radius: var(--nv-r-lg);
		border: 1px solid color-mix(in oklab, var(--nv-warn) 34%, transparent);
		background: var(--nv-warn-soft);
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

	.mp-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	@container (max-width: 440px) {
		.pj-foot {
			flex-direction: column;
			align-items: stretch;
			gap: 8px;
		}

		.pj-acts {
			width: 100%;
			display: grid;
			grid-template-columns: minmax(0, 1fr);
		}

		.pj-acts :global(.nv-btn) {
			width: 100%;
			min-height: 40px;
		}
	}

	@container (max-width: 680px) {
		.pc-seo-grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (min-width: 1400px) {
		.dp-panel {
			width: 376px;
		}
	}

	@media (max-width: 1279px) {
		.dp-scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 35;
			background: oklch(0 0 0 / 0.36);
		}

		.dp-panel {
			position: fixed;
			inset-block: 0;
			inset-inline-end: 0;
			z-index: 40;
			width: min(100vw, 390px);
			box-shadow: var(--nv-shadow-float);
		}
	}

	@media (max-width: 768px) {
		.apps-head {
			padding: 14px 16px 12px;
		}

		.apps-head h1 {
			font-size: 20px;
		}

		.apps-body {
			padding: 14px 16px 24px;
			gap: 14px;
		}

		.toolbar-end {
			width: 100%;
		}

		.search-box {
			flex: 1;
			width: auto;
			height: 40px;
		}

		.search-box input,
		.pc-input,
		.dp-ask-input,
		.pj-rename-input {
			font-size: 16px;
		}

		.sort-btn,
		.f-pill {
			min-height: 38px;
		}

		.pj-more-btn {
			width: 40px;
			height: 40px;
		}
	}

	@media (max-width: 359px) {
		.mp-glass {
			width: 38px;
			height: 38px;
		}

		.mp-scroll {
			padding-inline: 10px;
		}
	}
</style>
