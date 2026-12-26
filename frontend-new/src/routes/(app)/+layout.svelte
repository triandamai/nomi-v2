<script lang="ts">
	import { stopBrowserPush } from '$lib/settings/browserPush';
	import { playIcons } from '$lib/ui/iconMotion';
	import { onMount } from 'svelte';
	import { Bell, CalendarClock, ChevronLeft, Download, Folder, House, Inbox, MessageCircle, MessageSquare, Plus, User } from '@lucide/svelte';
	import { goto, invalidate, onNavigate } from '$app/navigation';
	import { navigating, page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { resolveTimeZone, stamp } from '$lib/adapters/time';
	import { chatCrewRows } from '$lib/adapters/chat';
	import { ChatHeader, setChatHeader } from '$lib/chat/header.svelte';
	import { later } from '$lib/chat/later';
	import { setClock } from '$lib/clock';
	import { tabId } from '$lib/device';
	import { connectActivity } from '$lib/live/activity';
	import { signedOutTarget } from '$lib/live/leaving';
	import { settledRefresh } from '$lib/live/settle';
	import { SHORTCUT_KEYS, isTyping, shortcutFor } from '$lib/shortcuts';
	import { APP_VERSION, VERSION_LABEL } from '$lib/version';
	import { markSeen } from '$lib/releaseNotes';
	import { applyTheme, type Theme } from '$lib/theme';
	import { setAccountContext } from '$lib/accountContext';
	import AppShell from '$lib/ds/shells/AppShell.svelte';
	import { setPanelPlacement } from '$lib/ds/shells/panelPlacement';
	import { setMainLayout } from '$lib/ds/shells/mainLayout';
	import { setPhoneChrome } from '$lib/ds/shells/phoneChrome';
	import { PhoneScreen, setPhoneScreen } from '$lib/ds/shells/phoneScreen.svelte';
	import { phoneView } from '$lib/phone.svelte';
	import { LOADING_DELAY_MS, loadingPage, opensAnotherPage, type LoadingPage } from '$lib/navigation/loading';
	import { sectionOf } from '$lib/navigation/section';
	import PageLoading from './PageLoading.svelte';
	import ProjectOpening from './ProjectOpening.svelte';
	import { opening } from '$lib/projects/opening.svelte';
	import WorkspaceShell from './WorkspaceShell.svelte';
	import { ShellHost, setShellHost } from './shellHost.svelte';
	import SettingsPopup from './SettingsPopup.svelte';
	import Sidebar from '$lib/ds/chrome/Sidebar.svelte';
	import NavItem from '$lib/ds/navigation/NavItem.svelte';
	import NavGroupLabel from '$lib/ds/navigation/NavGroupLabel.svelte';
	import RecentsList from '$lib/ds/chrome/RecentsList.svelte';
	import UsageCard from '$lib/ds/chrome/UsageCard.svelte';
	import AccountMenu from '$lib/ds/chrome/AccountMenu.svelte';
	import ThemePickerButton from '$lib/ds/chrome/ThemePickerButton.svelte';
	import { setThemeContext } from '$lib/ds/chrome/themeContext';
	import WorkspaceSwitcher from '$lib/ds/chrome/WorkspaceSwitcher.svelte';
	import TopBar from '$lib/ds/chrome/TopBar.svelte';
	import QuickSearch, { type QuickSearchRow } from '$lib/ds/chrome/QuickSearch.svelte';
	import { searchGroups, type SearchGroup, type SearchHit } from '$lib/search';
	import ProjectTopBar, { type ProjectMember } from '$lib/ds/projects/ProjectTopBar.svelte';
	import ChatTopBar from '$lib/ds/thread/ChatTopBar.svelte';
	import SettingsNav from '$lib/ds/chrome/SettingsNav.svelte';
	import SettingsTopBar from '$lib/ds/chrome/SettingsTopBar.svelte';
	import AutosaveNote from '$lib/ds/settings/AutosaveNote.svelte';
	import CrewPanel from '$lib/ds/chrome/CrewPanel.svelte';
	import { ACCEPTED_DOCUMENTS, legalHref } from '$lib/legal/links';
	import SessionExpired from '$lib/ds/chat/SessionExpired.svelte';
	import MobileSignedOutDialog from '$lib/chat/MobileSignedOutDialog.svelte';
	import NeedsYouToast from '$lib/chat/NeedsYouToast.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import Modal from '$lib/ds/overlays/Modal.svelte';
	import ToastRegion from '$lib/ds/overlays/ToastRegion.svelte';
	import MobileToasts from '$lib/chat/MobileToasts.svelte';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';

	// The signed-in app around every page, as App / Home (Vr4nn) draws it: the sidebar (Vp4Ax) with
	// its counts, recents, usage and the person's account menu (LkJLt); the top bar (u8pcLQ); and
	// on Home, the crew column (EXxti) under the top bar. The person's live feed keeps the recents
	// and the inbox current, and signs this device out when another one says so. A chat (Flow / Chat
	// — Ask → think → answer, ENb07) takes the content edge to edge, puts its own name, Share and
	// menu in the top bar, and keeps the crew column beside it, full height. The Inbox (App / Inbox,
	// BFoiZ) also takes the content edge to edge, for its Coming up column, and puts Mark all read
	// and New reminder in the top bar. Settings (App / Settings / *) swap the sidebar for the
	// settings nav (Back to Nomi, or esc), name the page in the top bar, and lay out their own columns.
	// Left out on purpose (AGENTS.md §9): the LIFE › Money group (Money isn't part of v2 yet), the
	// top bar's search (the backend has no search to call: BACKEND_TODO.md), and the sidebar's
	// collapse button (the shell has no collapsed layout yet).
	let { data, children } = $props();
	// A sign-in that brought back an account closed less than 30 days before says so, once.
	let restoredShown = false;
	$effect(() => {
		if (!data.restored || restoredShown) return;
		restoredShown = true;
		toasts.show({ kind: 'success', title: m.account_restored_title(), detail: m.account_restored_detail(), duration: 10_000 });
	});

	const HOME = '/(app)';
	const CHAT = '/(app)/chat/[id]';
	const NEW_CHAT = '/(app)/chat/new';
	const INBOX = '/(app)/inbox';
	const PROJECTS = '/(app)/projects';
	const WORKSPACE = '/(app)/projects/[id]';
	const isHome = $derived(page.route.id === HOME);
	// A chat that couldn't open shows the error page, laid out as a page.
	const isChat = $derived(page.route.id === CHAT && !page.error);
	const inThread = $derived(isChat || page.route.id === NEW_CHAT);
	const isInbox = $derived(page.route.id === INBOX && !page.error);
	const isProjects = $derived(page.route.id === PROJECTS && !page.error);
	const isWorkspace = $derived(page.route.id === WORKSPACE && !page.error && page.data.kind !== 'presentation' && page.data.kind !== 'video');
	const isYou = $derived(page.route.id === '/(app)/settings' && !page.error);
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const isV4 = $derived(
		(page.data.v4 === true || (phone.current && (isProjects || isYou))) && !page.error,
	);
	const isStudio = $derived(page.route.id === WORKSPACE && !page.error && (page.data.kind === 'presentation' || page.data.kind === 'video'));
	const isSettings = $derived(!!page.route.id?.startsWith('/(app)/settings') && !page.error);
	// Settings pages that are their own phone screens (Flow / Mobile — You & Settings): they draw the
	// back bar to You and their title; the rest keep the settings top bar with its back link.
	const PHONE_SETTINGS = new Set(['/(app)/settings/general', '/(app)/settings/notifications', '/(app)/settings/profile', '/(app)/settings/plan', '/(app)/settings/crew', '/(app)/settings/models', '/(app)/settings/memory', '/(app)/settings/gen-ui', '/(app)/settings/skills', '/(app)/settings/workspaces', '/(app)/settings/workspaces/[id]', '/(app)/settings/connections']);
	// A settings page that couldn't load draws its own way back too (+error.svelte); a 404 keeps the shell's.
	const ownSettingsTop = $derived(PHONE_SETTINGS.has(page.route.id ?? '') && !(page.error && page.status === 404));
	const inSettingsPopup = $derived(!!page.route.id?.startsWith('/(app)/settings') && !phone.current);
	const path = $derived(page.url.pathname);

	// Another page on its way: its server load runs before anything changes, so after a moment its
	// place shows a shimmering placeholder saying which page is coming, instead of the old page
	// sitting still. A quick one just swaps.
	const going = $derived(opensAnotherPage(page.url.pathname, navigating.to?.url.pathname) ? (navigating.to?.url.pathname ?? null) : null);
	const SHELL_PAGES = new Set<string | null | undefined>([HOME, CHAT, NEW_CHAT, INBOX, PROJECTS, '/(app)/chats', '/(app)/schedule']);
	const inShell = $derived(
		(isV4 && (SHELL_PAGES.has(page.route.id) || (isYou && phone.current))) || (Boolean(page.error) && !(phone.current && ownSettingsTop)),
	);
	const arrivesInShell = $derived(Boolean(going) && SHELL_PAGES.has(navigating.to?.route.id));
	const shellHost = setShellHost(new ShellHost());
	let slow = $state(false);
	$effect(() => {
		if (!going) {
			slow = false;
			return;
		}
		const timer = setTimeout(() => (slow = true), LOADING_DELAY_MS);
		return () => clearTimeout(timer);
	});
	const LOADING_LABEL: Record<LoadingPage, () => string> = {
		home: () => m.app_loading_page({ page: m.nav_home().toLowerCase() }),
		chat: m.app_loading_chat,
		chats: () => m.app_loading_page({ page: m.nav_chats().toLowerCase() }),
		schedule: () => m.app_loading_page({ page: m.nav_schedule().toLowerCase() }),
		projects: () => m.app_loading_page({ page: m.nav_projects().toLowerCase() }),
		project: m.app_loading_project,
		inbox: () => m.app_loading_page({ page: m.nav_inbox().toLowerCase() }),
		settings: () => m.app_loading_page({ page: m.nav_settings().toLowerCase() }),
	};
	const loadingLabel = $derived.by(() => {
		const to = going && loadingPage(going);
		return to ? LOADING_LABEL[to]() : m.app_loading();
	});

	// Moving to another page cross-fades into it where the browser can (reduced motion: at once).
	onNavigate((navigation) => {
		const [from, to] = [navigation.from?.url.pathname, navigation.to?.url.pathname];
		if (inShell && SHELL_PAGES.has(navigation.to?.route.id) && from && to && sectionOf(from) !== sectionOf(to)) return;
		if (!document.startViewTransition || !opensAnotherPage(navigation.from?.url.pathname ?? '', navigation.to?.url.pathname)) return;
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		return new Promise((resolve) => {
			document.startViewTransition(async () => {
				resolve();
				await navigation.complete;
			});
		});
	});

	// Home and a chat have the crew column: Home runs its top bar across it, a chat stops beside it.
	setPanelPlacement({
		get underTopbar() {
			return isHome;
		},
	});
	setMainLayout({
		get bleed() {
			return inThread || isInbox || isSettings || isProjects || isStudio || (isChats && phone.current);
		},
	});
	// On a phone the top-level screens share the tab bar (Flow / Mobile Chat → Chats); a chat or a
	// new one is a screen inside Chats, with its own bar. Chats draws its own large title.
	const isChats = $derived(page.route.id === '/(app)/chats' && !page.error);
	const tabs = $derived([
		{ href: '/', label: m.nav_home(), icon: House, current: isHome },
		{ href: '/chats', label: m.nav_chats(), icon: MessageCircle, current: isChats },
		{ href: '/projects', label: m.nav_projects(), icon: Folder, current: isProjects || isStudio },
		{ href: '/inbox', label: m.nav_inbox(), icon: Inbox, current: isInbox },
		{ href: '/settings', label: m.nav_you(), icon: User, current: isSettings },
	]);
	let chatChanges = $state(0);
	const phoneScreenState = new PhoneScreen();
	setPhoneScreen(phoneScreenState);
	setPhoneChrome({
		get phone() {
			return phone.current;
		},
		get tabs() {
			return inThread || phoneScreenState.inside ? null : { label: m.nav_main(), tabs };
		},
		get ownTitle() {
			// Home, the Inbox and You draw their own large titles (Flow / Mobile — Home, Inbox & You);
			// You holds Settings' pages and Log out, so it needs no drawer: a settings page has a back link
			// to it instead.
			return isChats || isHome || inThread || isProjects || isInbox || isYou || ownSettingsTop || isStudio;
		},
	});
	// What the chat page says about itself as it changes (renamed, pinned, moved, deleted).
	const header = new ChatHeader();
	setChatHeader(header);

	// The clock: from the minute the page was loaded, ticking; the browser's zone when none is saved.
	const loadedAt = () => new Date(data.now);
	let now = $state(loadedAt());
	let browserZone = $state<string | undefined>();
	const timeZone = $derived(resolveTimeZone(data.timeZone, browserZone));
	setClock({
		get now() {
			return now;
		},
		get timeZone() {
			return timeZone;
		},
	});

	let theme = $derived<Theme>(data.theme);
	const unread = $derived(data.unread);
	let shortcutsOpen = $state(false);

	// This version's release notes (baked into the build for its own environment): they open
	// when the person clicks the version or What's new.
	let releaseNotesOpen = $state(false);
	const releaseDate = new Intl.DateTimeFormat(getLocale(), { day: 'numeric', month: 'short', year: 'numeric' });
	const releaseNotes = $derived(data.releaseNotes.map((release) => ({ version: release.version, url: release.url || undefined, html: release.html, date: release.publishedAt ? releaseDate.format(new Date(release.publishedAt)) : '' })));
	const storage = () => {
		try {
			return window.localStorage;
		} catch {
			return undefined;
		}
	};
	$effect(() => {
		// Seen once it's been opened, however it's closed.
		if (releaseNotesOpen) markSeen(APP_VERSION, storage());
	});
	let sessionOver = $state(false);
	let logout: HTMLFormElement | undefined = $state();
	async function signOut() {
		await stopBrowserPush().catch(() => {});
		logout?.requestSubmit();
	}

	// The consent gate (Legal / Acceptance gate, Welcome consent): over every app page while the person
	// owes an agreement to the Terms and Privacy Policy, until they agree or sign out. Agreeing is kept
	// here at once; the next shell load reads it from the backend.
	let legalAgreed = $state(false);
	let legalSaving = $state(false);
	let legalError = $state<string | undefined>();
	const legalLanguage = getLocale() === 'en' ? 'en' : 'id';
	const legalDocuments = $derived(
		(['terms', 'privacy'] as const).map((key) => ({
			key,
			version: data.legal?.documents.find((doc) => doc.document === key)?.current ?? '',
			href: legalHref(ACCEPTED_DOCUMENTS[key], legalLanguage),
		})),
	);
	async function agreeToLegal(marketing: boolean) {
		legalSaving = true;
		legalError = undefined;
		const response = await fetch('/legal-consent', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ marketing }) }).catch(() => null);
		legalSaving = false;
		if (response?.ok) legalAgreed = true;
		else legalError = m.legal_gate_failed();
	}

	const language = getLocale();
	const languages = [
		{ value: 'en', label: m.language_en() },
		{ value: 'id', label: m.language_id() },
	];
	const shortcuts = [
		{ label: m.search_shortcut(), keys: SHORTCUT_KEYS.search },
		{ label: m.nav_new_chat(), keys: SHORTCUT_KEYS['new-chat'] },
		{ label: m.nav_settings(), keys: SHORTCUT_KEYS.settings },
		{ label: m.workspace_settings(), keys: SHORTCUT_KEYS['workspace-settings'] },
		{ label: m.shortcut_show(), keys: SHORTCUT_KEYS.shortcuts },
		{ label: m.shortcut_close(), keys: 'esc' },
	];

	const pageTitle = $derived(page.data as { title?: string; meta?: string; autosave?: boolean; csv?: string; connect?: string; exportLink?: { href: string; label: string } });
	const leaving = $derived(new Set(header.leaving.map((id) => `/chat/${id}`)));
	const recentItems = $derived(
		data.recents
			.filter((recent) => !leaving.has(recent.href))
			.slice(0, 4)
			.map((recent) => ({ ...recent, active: recent.href === path })),
	);
	const chatData = $derived(page.data as { chat?: { id: string; pinned: boolean } });
	const projectsWorkspace = $derived(data.projectsWorkspace);
	const workspaceSettings = $derived(projectsWorkspace ? `/settings/workspaces/${projectsWorkspace.id}` : undefined);
	const signInAgain = $derived(`/sign-in?redirect_to=${encodeURIComponent(page.url.pathname + page.url.search)}`);

	/** Calls one of the shell's own endpoints; a redirect means the sign-in is gone, which isn't ok. */
	async function send(path: string, method: 'PUT' | 'POST', body: unknown): Promise<Response | null> {
		const response = await fetch(path, { method, headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }).catch(() => null);
		return response && !response.redirected ? response : null;
	}

	/** Applied at once; saved with the person's preferences; put back if that fails. */
	async function changeTheme(next: Theme) {
		const before = theme;
		theme = next;
		applyTheme(next);
		const response = await send('/preferences', 'PUT', { theme: next });
		if (response?.ok) return;
		theme = before;
		applyTheme(before);
		toasts.show({ kind: 'error', title: m.theme_failed() });
	}

	setThemeContext({
		get theme() {
			return theme;
		},
		changeTheme,
	});

	/** Saved with the person's preferences, then the page loads again in it. */
	async function changeLanguage(next: string) {
		const response = await send('/preferences', 'PUT', { language: next });
		if (response?.ok) location.reload();
		else toasts.show({ kind: 'error', title: m.language_failed() });
	}

	async function chooseWorkspace(id: string) {
		const name = data.workspaces.find((workspace) => workspace.id === id)?.name ?? '';
		const response = await send('/preferences/project-org', 'PUT', { org_id: id });
		if (!response?.ok) {
			toasts.show({ kind: 'error', title: m.workspace_choose_failed() });
			return;
		}
		await Promise.all([invalidate('app:shell'), invalidate('app:projects')]);
		toasts.show({ kind: 'success', title: m.workspace_chosen({ name }) });
	}

	setAccountContext({ chooseWorkspace, signOut });

	// Create workspace: a name, sent to the backend; its reason shown when it says no.
	let creating = $state(false);
	let newName = $state('');
	let nameError = $state<string | undefined>();
	let saving = $state(false);

	function startCreating() {
		newName = '';
		nameError = undefined;
		creating = true;
	}

	async function createWorkspace() {
		const name = newName.trim();
		if (!name) {
			nameError = m.workspace_name_required();
			return;
		}
		saving = true;
		const response = await send('/workspaces', 'POST', { name });
		saving = false;
		if (response?.status === 201) {
			creating = false;
			await invalidate('app:shell');
			toasts.show({ kind: 'success', title: m.workspace_created({ name }) });
			return;
		}
		const said = ((await response?.json().catch(() => null)) ?? {}) as { field?: string | null; message?: string | null };
		if (said.field === 'required') nameError = m.workspace_name_required();
		else if (said.field === 'long') nameError = m.workspace_name_long();
		else nameError = said.message ? `${m.workspace_create_failed()}: ${said.message}` : m.workspace_create_failed();
	}

	// The settings nav: its pages in their groups, narrowed by its search.
	let settingsQuery = $state('');
	const settingsGroups = $derived(
		[
			{
				label: m.settings_account(),
				items: [
					{ href: '/settings/profile', icon: 'user' as const, label: m.settings_profile() },
					{ href: '/settings/general', icon: 'settings-2' as const, label: m.settings_general() },
					{ href: '/settings/notifications', icon: 'bell' as const, label: m.settings_notifications() },
					{ href: '/settings/plan', icon: 'credit-card' as const, label: m.settings_plan(), count: data.usage?.card.plan },
				],
			},
			{
				label: m.settings_ai(),
				items: [
					{ href: '/settings/crew', icon: 'users' as const, label: m.settings_crew() },
					{ href: '/settings/models', icon: 'cpu' as const, label: m.settings_models() },
					{ href: '/settings/memory', icon: 'brain' as const, label: m.settings_memory() },
					{ href: '/settings/skills', icon: 'brain' as const, label: m.skill_title() },
				],
			},
			{
				label: m.settings_workspace(),
				items: [
					{ href: '/settings/workspaces', icon: 'building-2' as const, label: m.settings_workspace_settings() },
					{ href: '/settings/connections', icon: 'plug' as const, label: m.settings_connections() },
				],
			},
			{
				label: m.settings_legal_group(),
				items: [{ href: '/settings/legal', icon: 'scale' as const, label: m.settings_legal() }],
			},
		]
			.map((group) => ({ ...group, items: group.items.filter((item) => item.label.toLowerCase().includes(settingsQuery.trim().toLowerCase())) }))
			.filter((group) => group.items.length > 0),
	);

	// Who's in the workspace projects come from, as the Projects top bar's faces (up to six).
	const PROJECT_TONES: ProjectMember['tone'][] = ['teal', 'orange', 'plain'];
	const projectMembers = $derived(
		((page.data.members ?? []) as { name: string }[]).slice(0, 6).map((member, index) => ({
			name: member.name,
			initials: member.name.split(/\s+/).map((word) => word.charAt(0)).join('').slice(0, 2).toUpperCase(),
			tone: PROJECT_TONES[index % PROJECT_TONES.length],
		})),
	);

	// The page's own item, or its parent's (a workspace's page lights Workspaces).
	const settingsActive = $derived(
		settingsGroups.flatMap((group) => group.items).find((item) => path === item.href || path.startsWith(`${item.href}/`))?.href ?? path,
	);

	function onkeydown(event: KeyboardEvent) {
		const { key, code, metaKey, ctrlKey, shiftKey, altKey } = event;
		const shortcut = shortcutFor({ key, code, metaKey, ctrlKey, shiftKey, altKey, typing: isTyping(event.target) });
		if (!shortcut) return;
		event.preventDefault();
		if (shortcut === 'search') {
			// The field is in Home's top bar (and the app's list pages'); from anywhere else, Home.
			if (searchField) searchField.focus();
			else if (!inShell && (!isV4 || isWorkspace)) void goto('/', { state: { search: true } });
		} else if (shortcut === 'new-chat') void goto('/chat/new');
		else if (shortcut === 'settings') void goto('/settings');
		else if (shortcut === 'workspace-settings' && workspaceSettings) void goto(workspaceSettings);
		else if (shortcut === 'shortcuts') shortcutsOpen = true;
	}

	// Search (App / Home's top bar, ⌘K): what's typed is looked up after a pause, and a later answer
	// for what's no longer typed is let go; a row opens where it lives.
	let query = $state('');
	let found = $state<SearchGroup[] | null>(null);
	let searching = $state(false);
	let searchFailed = $state(false);
	let searchField = $state<HTMLInputElement | null>(null);
	let searchTimer: ReturnType<typeof setTimeout> | undefined;
	function lookUp(value: string) {
		clearTimeout(searchTimer);
		const wanted = value.trim();
		found = null;
		searchFailed = false;
		searching = Boolean(wanted);
		if (!wanted) return;
		searchTimer = setTimeout(async () => {
			const response = await fetch(`/search?q=${encodeURIComponent(wanted)}`).catch(() => null);
			if (query.trim() !== wanted) return;
			searching = false;
			if (!response?.ok) return void (searchFailed = true);
			found = searchGroups(((await response.json()) as { results: SearchHit[] }).results, new Date());
		}, 250);
	}
	function openFound(row: QuickSearchRow) {
		query = '';
		found = null;
		void goto(row.href);
	}

	onMount(() => {
		const syncClock = () => {
			if (document.visibilityState === 'hidden') return;
			browserZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
			now = new Date();
		};
		syncClock();
		const tick = setInterval(() => {
			if (document.visibilityState !== 'hidden') now = new Date();
		}, 15_000);
		document.addEventListener('visibilitychange', syncClock);
		window.addEventListener('focus', syncClock);
		// A chat deleted with time to undo goes at once when the app is left.
		const away = () => later.flush();
		window.addEventListener('pagehide', away);

		// Bursts of chat events (a turn finishing in several chats) reload the shell once, after any
		// navigation under way (a new chat's own event would otherwise keep Home from opening it).
		const shell = settledRefresh(() => void invalidate('app:shell'), () => !!navigating.to);
		const refresh = shell.schedule;
		const stop = connectActivity({
			deviceId: data.deviceId,
			tab: tabId(),
			handlers: {
				chatsChanged: () => {
					refresh();
					chatChanges += 1;
				},
				resumed: refresh,
				notification(notification) {
					refresh();
					const link = notification.link;
					toasts.show({
						kind: 'info',
						icon: Bell,
						title: notification.title,
						...(link && { action: { label: m.notification_open(), onclick: () => void goto(link) } }),
					});
				},
				async signedOutHere() {
					await fetch('/sign-out', { method: 'POST' }).catch(() => null);
					location.assign(signedOutTarget());
				},
				lost(code) {
					if (code === 4401) sessionOver = true;
				},
			},
		});
		return () => {
			clearInterval(tick);
			document.removeEventListener('visibilitychange', syncClock);
			window.removeEventListener('focus', syncClock);
			window.removeEventListener('pagehide', away);
			shell.cancel();
			stop();
		};
	});

	$effect(() => playIcons(document));
</script>

<svelte:window {onkeydown} />

{#snippet sidebar()}
	{#if isSettings}
		<SettingsNav
			backHref="/"
			groups={settingsGroups}
			active={settingsActive}
			user={{ name: data.person.name, detail: data.usage?.account, avatar: data.person.avatar ?? undefined }}
			version={VERSION_LABEL}
			bind:query={settingsQuery}
			onwhatsnew={releaseNotes.length > 0 ? () => (releaseNotesOpen = true) : undefined}
			onlogout={signOut}
		/>
	{:else}
		<Sidebar newChatHref="/chat/new" newChatShortcut={SHORTCUT_KEYS['new-chat']}>
			<NavItem href="/" icon={House} label={m.nav_home()} active={path === '/'} />
			<NavItem href="/inbox" icon={Inbox} label={m.nav_inbox()} count={unread > 0 ? unread : undefined} active={path.startsWith('/inbox')} />
			<NavGroupLabel label={m.nav_talk()} />
			<NavItem href="/chats" icon={MessageSquare} label={m.nav_chats()} count={data.chats} active={path.startsWith('/chats')} />
			<NavItem href="/schedule" icon={CalendarClock} label={m.nav_schedule()} active={path.startsWith('/schedule')} />
			{#if projectsWorkspace}
				<NavGroupLabel label={m.nav_build()}>
					<WorkspaceSwitcher current={projectsWorkspace.name} workspaces={data.workspaces} settingsHref={workspaceSettings} onchoose={chooseWorkspace} oncreate={startCreating} />
				</NavGroupLabel>
			{:else}
				<NavGroupLabel label={m.nav_build()} />
			{/if}
			<NavItem href="/projects" icon={Folder} label={m.nav_projects()} count={projectsWorkspace?.projects} active={path.startsWith('/projects')} />
			<!-- LIFE › Money: left out until Money is part of v2 (AGENTS.md §9). -->
			{#snippet recents()}<RecentsList allHref="/chats" items={recentItems} />{/snippet}
			{#snippet footer()}
				{#if data.usage}<UsageCard plan={data.usage.card.plan} used={data.usage.card.used} caption={data.usage.card.caption} href="/settings/plan" />{/if}
				<AccountMenu
					name={data.person.name}
					avatar={data.person.avatar ?? undefined}
					plan={data.usage?.account}
					upgradeHref={data.usage?.canUpgrade ? '/settings/plan' : undefined}
					settingsHref="/settings"
					profileHref="/settings/profile"
					planHref="/settings/plan"
					{theme}
					ontheme={changeTheme}
					{language}
					{languages}
					onlanguage={changeLanguage}
					version={VERSION_LABEL}
					onshortcuts={() => (shortcutsOpen = true)}
					legalHref="/settings/legal"
					onwhatsnew={releaseNotes.length > 0 ? () => (releaseNotesOpen = true) : undefined}
					onlogout={signOut}
				/>
			{/snippet}
		</Sidebar>
	{/if}
{/snippet}

{#snippet search()}
	<!-- On a phone the bar keeps its room for the page's name; ⌘K isn't a phone's. -->
	<span class="max-sm:hidden">
		<QuickSearch
			bind:value={query}
			bind:field={searchField}
			groups={found}
			{searching}
			failed={searchFailed}
			shortcut={SHORTCUT_KEYS.search}
			labels={{ field: m.search_field(), groups: { chat: m.search_group_chat(), memory: m.search_group_memory(), file: m.search_group_file() }, empty: m.search_empty({ query: query.trim() }), searching: m.search_searching(), failed: m.search_failed() }}
			oninput={lookUp}
			onpick={openFound}
		/>
	</span>
{/snippet}

{#snippet themeButton()}
	<span class="lg:hidden">
		<ThemePickerButton {theme} ontheme={changeTheme} />
	</span>
{/snippet}

{#snippet topbar()}
	{#if isHome}
		<TopBar title={m.home_title()} meta={stamp(now, language, timeZone)}>
			{#snippet actions()}
				{@render search()}
				{@render themeButton()}
			{/snippet}
		</TopBar>
	{:else if isChat && chatData.chat}
		{@const id = chatData.chat.id}
		<ChatTopBar
			title={header.shown(id, 'title', pageTitle.title ?? '')}
			meta={header.shown(id, 'meta', pageTitle.meta) ?? undefined}
			pinned={header.shown(id, 'pinned', chatData.chat.pinned)}
			renaming={header.renaming}
			onrename={(name) => header.handlers?.rename(name)}
			oncancelrename={() => (header.renaming = false)}
			onpick={(action) => header.handlers?.pick(action)}
			onshare={() => header.handlers?.share()}
			project={header.sessionId === id ? header.project : null}
		/>
	{:else if isSettings}
		<!-- On a phone a settings page is a screen inside You: back to it, then where the person is. -->
		<div class="flex min-w-0 items-center gap-1">
		{#if phone.current}
			<a href="/settings" aria-label={m.phone_you_back()} class="-ml-2 inline-flex size-11 shrink-0 items-center justify-center rounded-full text-text outline-offset-1 focus-visible:outline-2 focus-visible:outline-focus"><Icon icon={ChevronLeft} size={22} /></a>
		{/if}
		<div class="min-w-0 flex-1"><SettingsTopBar section={m.settings_nav()} page={pageTitle.title ?? ''} meta={pageTitle.meta}>
			{#snippet actions()}
				{#if pageTitle.autosave}<AutosaveNote text={m.general_autosave()} />{/if}
				{#if pageTitle.csv}<Button label={m.plan_export()} variant="ghost" iconStart={Download} href={pageTitle.csv} data-sveltekit-reload />{/if}
				{#if pageTitle.exportLink}<Button label={pageTitle.exportLink.label} variant="secondary" iconEnd={Download} href={pageTitle.exportLink.href} data-sveltekit-reload />{/if}
				{#if pageTitle.connect}<Button label={m.models_connect()} variant="inverse" iconEnd={Plus} href={pageTitle.connect} data-sveltekit-noscroll />{/if}
				{@render themeButton()}
			{/snippet}
		</SettingsTopBar></div>
		</div>
	{:else if isStudio}
		<TopBar title={m.nav_projects()} meta={(page.data.title as string | undefined) ?? ''} />
	{:else if isProjects}
		<ProjectTopBar
			workspaces={data.workspaces}
			onchoose={chooseWorkspace}
			oncreate={startCreating}
			settingsHref={workspaceSettings}
			members={projectMembers}
			memberCount={(page.data.members as unknown[] | undefined)?.length}
			oninvite={workspaceSettings ? () => goto(workspaceSettings) : undefined}
		/>
	{:else if isChats}
		<TopBar title={pageTitle.title ?? ''} meta={pageTitle.meta}>
			{#snippet actions()}
				<Button label={m.nav_new_chat()} variant="inverse" iconEnd={Plus} href="/chat/new" />
				{@render themeButton()}
			{/snippet}
		</TopBar>
	{:else if page.error}
		<TopBar title={page.route.id === CHAT ? m.nav_chats() : m.error_title()}>
			{#snippet actions()}{@render themeButton()}{/snippet}
		</TopBar>
	{:else}
		<!-- Other pages name themselves in their load: { title, meta }. -->
		<TopBar title={pageTitle.title ?? ''} meta={pageTitle.meta}>
			{#snippet actions()}
				{@render search()}
				{@render themeButton()}
			{/snippet}
		</TopBar>
	{/if}
{/snippet}

{#snippet crew()}
	<CrewPanel summary={data.crew.summary} members={isChat ? chatCrewRows(data.crew.rows, header.crew) : data.crew.rows} />
{/snippet}

{#snippet content()}
	{#if going && slow}<PageLoading label={loadingLabel} to={inShell || arrivesInShell ? sectionOf(going) : null} />{:else}{@render children()}{/if}
{/snippet}

{#if !inSettingsPopup && (inShell || (slow && arrivesInShell))}
	<WorkspaceShell
		{theme}
		personName={data.person.name}
		recents={data.recents}
		unread={data.unread}
		usage={data.usage}
		crew={data.crew.rows}
		streaming={shellHost.streaming}
		onNewChat={shellHost.onNewChat}
		bind:drawerOpen={shellHost.drawerOpen}
		bind:searchOpen={shellHost.searchOpen}
		stage={content}
	/>
{:else if !inSettingsPopup && (isWorkspace || isV4)}
	{@render content()}
{:else if !inSettingsPopup}
	<AppShell {sidebar} {topbar} panel={isHome || inThread ? crew : undefined}>
		{@render content()}
	</AppShell>
{/if}

<SettingsPopup
	person={data.person}
	plan={data.usage?.card.plan}
	workspaces={data.workspaces}
	workspaceId={page.route.id === '/(app)/settings/workspaces/[id]' ? page.params.id : projectsWorkspace?.id}
	{theme}
	phone={phone.current}
	onSignOut={signOut}
	section={content}
/>

<form bind:this={logout} method="POST" action="/sign-out" hidden></form>

{#if shortcutsOpen}
	{#await import('$lib/ds/chrome/ShortcutsDialog.svelte') then { default: ShortcutsDialog }}
		<ShortcutsDialog bind:open={shortcutsOpen} {shortcuts} />
	{/await}
{/if}
{#if data.legal?.outdated && !legalAgreed}
	{#await import('$lib/legal/LegalGate.svelte') then { default: LegalGate }}
		<LegalGate welcome={data.legal.welcome} documents={legalDocuments} phone={phone.current} saving={legalSaving} error={legalError} onaccept={agreeToLegal} onsignout={signOut} />
	{/await}
{/if}
{#if releaseNotesOpen}
	{#await import('$lib/ds/chrome/ReleaseNotesDialog.svelte') then { default: ReleaseNotesDialog }}
		<ReleaseNotesDialog bind:open={releaseNotesOpen} releases={releaseNotes} />
	{/await}
{/if}

<Dialog bind:open={creating} title={m.workspace_create_title()} description={m.workspace_create_body()}>
	<form
		onsubmit={(event) => {
			event.preventDefault();
			void createWorkspace();
		}}
	>
		<TextField label={m.workspace_name()} bind:value={newName} error={nameError} required autocomplete="off" oninput={() => (nameError = undefined)} />
	</form>
	{#snippet actions()}
		<Button label={m.action_cancel()} variant="ghost" onclick={() => (creating = false)} />
		<Button label={m.workspace_create_action()} variant="inverse" loading={saving} onclick={createWorkspace} />
	{/snippet}
</Dialog>

{#if phone.current}
	<NeedsYouToast
		changes={chatChanges}
		openChat={path.startsWith('/chat/') ? path.split('/')[2] : null}
		titleOf={(sessionId) => data.recents.find((recent) => recent.href === `/chat/${sessionId}`)?.title ?? m.recents_untitled()}
		onopen={(sessionId) => void goto(`/chat/${sessionId}`)}
	/>
	<MobileSignedOutDialog open={sessionOver || header.signedOutDraft !== null} draft={header.signedOutDraft || undefined} signInHref={signInAgain} {theme} />
{:else}
<Modal open={sessionOver || header.signedOutDraft !== null} labelledby="session-over-title">
	<span id="session-over-title" hidden>{m.session_title()}</span>
	<SessionExpired draft={header.signedOutDraft || undefined} signInHref={signInAgain} />
</Modal>
{/if}

{#if opening.text !== null}<ProjectOpening text={opening.text} {theme} />{/if}
{#if !phone.current}<ToastRegion />{:else if !isWorkspace}<MobileToasts {theme} />{/if}
