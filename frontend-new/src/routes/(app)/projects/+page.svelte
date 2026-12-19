<script lang="ts">
	import {
		ArrowDownAZ,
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
		Clock,
		Copy,
		Database,
		Download,
		Ellipsis,
		ExternalLink,
		EyeOff,
		FileText,
		FolderInput,
		FolderSearch,
		GitBranch,
		Globe,
		Image,
		LayoutDashboard,
		NotebookText,
		Pencil,
		Plus,
		RectangleHorizontal,
		Search,
		SearchX,
		Settings,
		Share2,
		Store,
		Timer,
		Trash2,
		Upload,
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
	import { databaseName, detailLine, moveTargets, took } from '$lib/projects/about';
	import { filterCounts, projectCards, runningFor, visibleCards, type ProjectCardData } from '$lib/projects/list';
	import type { MoveChoices, ProjectAbout } from '$lib/server/projects';
	import { toasts } from '$lib/toasts';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';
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
	const newAppFormId = $props.id();
	const SORT_OPTIONS: ProjectSort[] = ['updated', 'name', 'status', 'created'];
	const SORT_ICON = { updated: Clock, status: CircleAlert, name: ArrowDownAZ, created: Calendar } as const;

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
	let railOpen = $state(typeof window !== 'undefined' ? window.innerWidth >= 1024 : !page.data.phone);
	let drawerOpen = $state(false);
	let newAppOpen = $state(false);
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
		{ value: 'attention' as ProjectFilter, label: m.projects_filter_attention(), count: counts.attention },
	]);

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
		if (openNew === '1') {
			if (cards.length > 0 || phone.current) {
				newAppOpen = true;
			} else {
				void tick().then(() => composerField?.focus());
			}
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
		} else if (result.ok && newAppOpen) {
			newAppOpen = false;
			description = '';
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
		const response = await fetch(`/projects/${card.id}/about`).catch(() => null);
		const read = response?.ok ? ((await response.json()) as ProjectAbout) : null;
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

	function cardPillTone(status: ProjectCardData['status']): 'accent' | 'warn' | 'danger' | 'neutral' {
		if (status === 'live') return 'accent';
		if (status === 'building' || status === 'importing' || status === 'attention') return 'warn';
		if (status === 'failed' || status === 'down') return 'danger';
		return 'neutral';
	}

	function cardPillText(card: ProjectCardData): string {
		const label = cardStatusText(card);
		if (card.status === 'live' && card.kind === 'web' && card.deploys > 0) {
			return `${label} · v${card.deploys}`;
		}
		return label;
	}

	function kindLabel(kind: ProjectCardData['kind']): string {
		if (kind === 'presentation') return m.project_type_presentation();
		if (kind === 'video') return m.project_type_video();
		return m.project_type_web();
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

	function cardActionTone(card: ProjectCardData): 'primary' | 'secondary' | 'ghost' {
		if (card.next === 'answer' || card.next === 'fix' || card.next === 'check') return 'primary';
		if (card.next === 'stop') return 'ghost';
		return 'secondary';
	}

	function openCardSheet(card: ProjectCardData) {
		phoneSheet = { kind: 'card', card };
	}

	const sheetClosed = (kind: PhoneSheet['kind']) => () => {
		if (phoneSheet?.kind === kind) phoneSheet = null;
	};

	function onkeydown(event: KeyboardEvent) {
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
	<div class="apps-shell">
		<div class="apps-pane" data-nv-scroll>
				<header class="apps-head">
					<div class="apps-head-copy">
						<h1>{m.nav_projects()}</h1>
						<p>
							{workspaceName
								? `Every web app, presentation, and backend in your ${workspaceName} workspace.`
								: 'Every web app, presentation, and backend built with your crew.'}
						</p>
					</div>
					{#if workspaces.length > 1 || (orgId && data.list && cards.length > 0)}
						<div class="apps-head-acts">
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
							{#if orgId && data.list && cards.length > 0}
								<button type="button" class="new-btn" onclick={() => (newAppOpen = true)}>
									<Icon icon={Plus} size={14} />
									<span>Create new app</span>
								</button>
							{/if}
						</div>
					{/if}
				</header>

				<div class="apps-body">
					{#if !orgId}
						{@render noWorkspaceState()}
					{:else if retrying}
						<div class="apps-grid" aria-busy="true" aria-label="Loading">
							{#each { length: 4 }, idx (idx)}
								<div class="pj-skel-card">
									<div class="pj-skel-head">
										<Skeleton shape="circle" width="20px" height="20px" />
										<div class="pj-skel-lines">
											<Skeleton shape="line" width="50%" height="14px" />
											<Skeleton shape="line" width="72%" height="11px" />
										</div>
									</div>
									<Skeleton shape="line" width="100%" height="36px" />
									<Skeleton shape="line" width="64%" height="12px" />
									<div class="pj-skel-foot">
										<Skeleton shape="line" width="78px" height="32px" />
										<Skeleton shape="line" width="124px" height="32px" />
									</div>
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
									{@render setupOptions()}
								{/if}
							</div>
						</form>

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
											<span class="sort-label">{sortLabel(sort)}</span>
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
									{@render projectCardItem(card, phone.current)}
								{/each}
							</ul>
						{:else}
							{@render emptyResultsState()}
						{/if}
					{/if}
				</div>
			</div>
		</div>

	{@render sharedDialogs()}
	{@render phoneSheets()}
</ChatWorkspaceShell>

{#snippet setupOptions()}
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
{/snippet}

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
			data-status={card.status}
			data-menu-open={isMenuOpen || undefined}
		>
			<div class="card-top">
				<div class="card-id">
					<span class="card-mascot" aria-hidden="true">
						<Mascot agent={bySora ? 'sora' : 'koda'} size={20} live={false} />
					</span>
					<div class="card-id-copy">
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
								<a href={card.href} class="pj-title-link">{card.name}</a>
							</h3>
							{#if card.url}
								<a href={`https://${card.url}`} target="_blank" rel="noopener noreferrer" class="card-url card-url-link">
									{card.url}
								</a>
							{:else}
								<span class="card-url">{card.liveUrl ?? (card.kind === 'web' ? 'Not published yet' : kindLabel(card.kind))}</span>
							{/if}
						{/if}
					</div>
				</div>

				<div class="card-top-end">
					<span class="st-pill" data-tone={cardPillTone(card.status)}>{cardPillText(card)}</span>
					<div class="pj-more-wrap">
						{#if isMobile}
							<button
								type="button"
								class="pj-more-btn"
								aria-label={m.projects_actions({ name: card.name })}
								onclick={() => openCardSheet(card)}
							>
								<Icon icon={Ellipsis} size={16} />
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
										<Icon icon={Ellipsis} size={16} />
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
			</div>

			<p class="card-desc">{card.description}</p>

			<div class="card-meta">
				{#each card.footer.split(' · ') as part, idx (idx)}
					<span>{part}</span>
				{/each}
			</div>

			<div class="card-actions">
				<a href={`${card.href}?open=export`} class="ghost-btn">
					<Icon icon={Download} size={13} />
					<span>{m.projects_detail_export()}</span>
				</a>
				{#if primaryRun}
					<button type="button" class="open-btn" data-tone={cardActionTone(card)} onclick={primaryRun}>
						<span>{cardActionLabel(card)}</span>
					</button>
				{:else}
					<a href={card.href} class="open-btn">
						<span>{m.projects_menu_open()}</span>
						<Icon icon={ArrowUpRight} size={13} />
					</a>
				{/if}
			</div>
		</article>
	</li>
{/snippet}

{#snippet sharedDialogs()}
	<Dialog
		open={newAppOpen}
		title="Create a new project"
		size="md"
		onclose={() => (newAppOpen = false)}
	>
		<form
			id={newAppFormId}
			class="new-dlg-form"
			onsubmit={(event) => {
				event.preventDefault();
				void build(description);
			}}
		>
			<div class="new-dlg-lead">
				<Mascot agent={newKind === 'web' ? 'koda' : 'sora'} size={20} live />
				<span class="new-dlg-sub">
					{newKind === 'presentation'
						? m.projects_composer_deck()
						: newKind === 'video'
							? m.projects_composer_video()
							: m.projects_phone_new_body()}
				</span>
			</div>

			<div class="new-dlg-field">
				<span class="new-dlg-label">{m.project_kind_label()}</span>
				<Segmented
					ariaLabel={m.project_kind_label()}
					size="md"
					options={kindOptions}
					value={newKind}
					onchange={(next) => (newKind = next === 'presentation' || next === 'video' ? next : 'web')}
				/>
			</div>

			<Textarea
				bind:value={description}
				rows={3}
				label={m.projects_composer_label()}
				placeholder={composerPlaceholder}
			/>

			{#if newKind === 'web'}
				<div class="new-dlg-seo">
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
					{#if seoOpen}
						{@render setupOptions()}
					{/if}
				</div>
			{/if}
		</form>
		{#snippet footer()}
			<div class="new-dlg-actions">
				<Button variant="ghost" onclick={() => (newAppOpen = false)}>{m.action_cancel()}</Button>
				<Button type="submit" form={newAppFormId} variant="primary" loading={starting}>
					<Icon icon={Plus} size={14} />
					<span>{createLabel}</span>
				</Button>
			</div>
		{/snippet}
	</Dialog>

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
		<Dialog open title={card.name} subtitle={detailLine(card, null, now)} onclose={sheetClosed('card')}>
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
		padding: 20px 32px 16px;
		border-bottom: 1px solid var(--nv-border);
		background: color-mix(in oklab, var(--nv-bg) 88%, transparent);
		backdrop-filter: blur(12px);
		-webkit-backdrop-filter: blur(12px);
	}

	.apps-head-copy {
		flex: 1 1 220px;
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
		margin: 4px 0 0;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.apps-head-acts {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 10px;
		flex-shrink: 0;
	}

	.new-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 7px;
		height: 36px;
		padding: 0 14px;
		border-radius: 10px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
		transition: opacity var(--nv-dur-fast) ease, transform var(--nv-dur-fast) ease;
	}

	.new-btn:hover {
		opacity: 0.92;
	}

	.new-btn:active {
		transform: scale(0.98);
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
		padding: 20px 32px 28px;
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

	.new-dlg-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.new-dlg-lead {
		display: flex;
		align-items: center;
		gap: 9px;
	}

	.new-dlg-sub {
		font-size: 13px;
		color: var(--nv-text-2);
		line-height: 1.4;
	}

	.new-dlg-field {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.new-dlg-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.new-dlg-seo {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 12px;
	}

	.new-dlg-seo .pc-options {
		width: 100%;
		border-radius: var(--nv-r-md);
		border: 1px solid var(--nv-border);
	}

	.new-dlg-actions {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		width: 100%;
	}

	@container (max-width: 440px) {
		.new-dlg-actions {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}

		.new-dlg-actions :global(.nv-btn) {
			width: 100%;
		}
	}

	.f-pill {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		flex-shrink: 0;
		height: 32px;
		padding: 0 12px;
		border-radius: var(--nv-r-pill);
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.f-pill:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.f-pill[data-active='true'] {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-2);
		color: var(--nv-text);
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
		padding: 0 11px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-3);
		transition: border-color var(--nv-dur-fast) ease;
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
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 310px), 1fr));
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
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-specular);
		transition: border-color var(--nv-dur-fast) ease, background var(--nv-dur-fast) ease;
	}

	.pj-card:hover {
		border-color: var(--nv-border-strong);
	}

	.pj-card[data-menu-open='true'] {
		z-index: 30;
	}

	.pj-card[data-menu-open='true'] .pj-more-wrap {
		z-index: 20;
	}

	.card-top {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 10px;
	}

	.card-id {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 10px;
	}

	.card-mascot {
		display: inline-flex;
		flex-shrink: 0;
	}

	.card-id-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 1px;
	}

	.pj-name {
		margin: 0;
		font-size: 14.5px;
		font-weight: 600;
		line-height: 1.3;
		color: var(--nv-text);
	}

	.pj-title-link {
		display: block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: inherit;
		text-decoration: none;
	}

	.pj-title-link:hover {
		color: var(--nv-accent-text);
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.card-url {
		display: block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-3);
	}

	.card-url-link {
		position: relative;
		z-index: 2;
		text-decoration: none;
	}

	.card-url-link:hover {
		color: var(--nv-accent-text);
		text-decoration: underline;
		text-underline-offset: 2px;
	}

	.card-top-end {
		display: inline-flex;
		align-items: center;
		gap: 4px;
		flex-shrink: 0;
	}

	.st-pill {
		display: inline-flex;
		align-items: center;
		padding: 2px 9px;
		border-radius: 999px;
		font-size: 11px;
		font-weight: 600;
		line-height: 1.5;
		white-space: nowrap;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
	}

	.st-pill[data-tone='accent'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.st-pill[data-tone='warn'] {
		background: var(--nv-warn-soft);
		color: var(--nv-warn);
	}

	.st-pill[data-tone='danger'] {
		background: var(--nv-danger-soft);
		color: var(--nv-danger);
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
		width: 28px;
		height: 28px;
		border: 0;
		border-radius: 7px;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.pj-more-btn:hover {
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.card-desc {
		margin: 0;
		flex: 1;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
		display: -webkit-box;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

	.card-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 6px 12px;
		font-size: 11.5px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.card-actions {
		position: relative;
		z-index: 2;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
	}

	.ghost-btn,
	.open-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 32px;
		padding: 0 11px;
		border-radius: 8px;
		font-size: 12.5px;
		font-weight: 500;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, border-color var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	.ghost-btn {
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
	}

	.ghost-btn:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
	}

	.open-btn {
		border: 0;
		background: var(--nv-surface-2);
		color: var(--nv-text);
	}

	.open-btn:hover {
		background: var(--nv-surface-hover);
	}

	.open-btn[data-tone='primary'] {
		height: 32px;
		padding: 0 12px;
		border: 1px solid color-mix(in oklab, var(--nv-accent) 28%, transparent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.open-btn[data-tone='primary']:hover {
		background: color-mix(in oklab, var(--nv-accent) 18%, transparent);
		border-color: color-mix(in oklab, var(--nv-accent) 42%, transparent);
	}

	.open-btn[data-tone='ghost'] {
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
	}

	.open-btn[data-tone='ghost']:hover {
		color: var(--nv-text);
		border-color: var(--nv-border-strong);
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

	.pj-skel-foot {
		display: flex;
		justify-content: space-between;
		gap: 8px;
		padding-top: 10px;
		border-top: 1px solid var(--nv-border);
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

	.mp-form {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	@container (max-width: 340px) {
		.card-top {
			flex-wrap: wrap;
		}

		.card-id {
			flex: 1 1 150px;
		}

		.card-top-end {
			margin-inline-start: auto;
		}

		.card-actions {
			display: grid;
			grid-template-columns: repeat(auto-fit, minmax(min(100%, 144px), 1fr));
			gap: 8px;
		}

		.ghost-btn,
		.open-btn {
			width: 100%;
			min-height: 36px;
		}
	}

	@container (max-width: 680px) {
		.pc-seo-grid {
			grid-template-columns: minmax(0, 1fr);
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
			padding: 14px 16px max(84px, calc(76px + env(safe-area-inset-bottom, 0px)));
			gap: 14px;
		}

		.filter-pills {
			max-width: 100%;
			flex-wrap: nowrap;
			overflow-x: auto;
			scrollbar-width: none;
		}

		.filter-pills::-webkit-scrollbar {
			display: none;
		}

		.toolbar-end {
			width: 100%;
			flex-wrap: nowrap;
		}

		.search-box {
			flex: 1;
			min-width: 0;
			width: auto;
			height: 40px;
		}

		.search-box input,
		.pc-input,
		.pj-rename-input,
		.new-dlg-form :global(.nv-ta) {
			font-size: 16px;
		}

		.sort-btn,
		.f-pill {
			height: 36px;
			flex-shrink: 0;
		}

		.apps-grid {
			grid-template-columns: minmax(0, 1fr);
		}

		.pj-more-btn {
			width: 36px;
			height: 36px;
		}
	}

	@media (max-width: 380px) {
		.sort-label {
			display: none;
		}
	}
</style>
