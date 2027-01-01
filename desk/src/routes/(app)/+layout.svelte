<script lang="ts">
	import { onMount } from 'svelte';
	import { goto, invalidate } from '$app/navigation';
	import { page } from '$app/state';
	import {
		Archive,
		Bell,
		BookOpen,
		CalendarDays,
		ChartColumn,
		ChevronDown,
		ChevronRight,
		Clapperboard,
		Columns3,
		FolderKanban,
		GanttChart,
		GitBranch,
		GraduationCap,
		Inbox,
		LayoutDashboard,
		Library,
		Lightbulb,
		List,
		ListChecks,
		Lock,
		LogOut,
		Megaphone,
		Menu,
		MessageSquare,
		Moon,
		Palette,
		PanelLeftClose,
		PanelLeftOpen,
		Paperclip,
		Pencil,
		Plus,
		Rocket,
		Search,
		Settings,
		Sparkles,
		Star,
		Sun,
		Users,
		Wallet,
		X,
	} from '@lucide/svelte';
	import IconButton from '$ds/actions/IconButton.svelte';
	import { PROJECT_STATUS_META } from '$lib/domain/projects';
	import { learnHref, learnIdFromParam, learnTitle, learnTrail } from '$lib/domain/learn';
	import type { Project } from '$lib/domain/types';
	import AgentPanel from '$lib/ui/AgentPanel.svelte';
	import CommandPalette from '$lib/ui/CommandPalette.svelte';
	import IdeaPeek from '$lib/ui/IdeaPeek.svelte';
	import ItemPeek from '$lib/ui/ItemPeek.svelte';
	import Person from '$lib/ui/Person.svelte';
	import PostPeek from '$lib/ui/PostPeek.svelte';
	import ShortcutsModal from '$lib/ui/ShortcutsModal.svelte';
	import { api, initPortalPrefs, openIssue, openNewIssue, openPost, toggleSidebar, ui } from '$lib/ui/client.svelte';
	import EditProjectModal from '$lib/ui/pm/EditProjectModal.svelte';
	import IssueDrawer from '$lib/ui/pm/IssueDrawer.svelte';
	import NewIssueModal from '$lib/ui/pm/NewIssueModal.svelte';
	import NewProjectModal from '$lib/ui/pm/NewProjectModal.svelte';
	import ProjectIcon from '$lib/ui/pm/ProjectIcon.svelte';
	import TeamIcon from '$lib/ui/pm/TeamIcon.svelte';
	import TeamModal from '$lib/ui/pm/TeamModal.svelte';
	import ChatLightbox from '$lib/ui/chat/ChatLightbox.svelte';
	import ChatSidebarNav from '$lib/ui/chat/ChatSidebarNav.svelte';
	import ChatToast from '$lib/ui/chat/ChatToast.svelte';
	import MessageToIssueModal from '$lib/ui/chat/MessageToIssueModal.svelte';
	import NewChannelModal from '$lib/ui/chat/NewChannelModal.svelte';
	import NewDmModal from '$lib/ui/chat/NewDmModal.svelte';
	import { chatUi, getPreferredChatHref, initChatRealtime, syncChatOverview } from '$lib/ui/chat/chat.svelte';
	import { channelDisplayName } from '$lib/domain/chat';
	import { initTheme, themeState, toggleDeskTheme } from '$lib/ui/theme.svelte';
	import { memberName, timeAgo } from '$lib/ui/ws';

	let { data, children } = $props();

	const ws = $derived(data.ws);
	const pm = $derived(data.pm);
	const meId = $derived(data.user.memberId);
	const path = $derived(page.url.pathname);
	const searchParams = $derived(page.url.searchParams);

	const activeProjects = $derived(pm.projects.filter((p) => !p.archived));
	const unreadCount = $derived(pm.notifications.filter((n) => !n.readAt).length);
	const chatUnread = $derived(chatUi.overview.totalUnread);
	const chatMentions = $derived(chatUi.overview.totalMentions);
	const inChat = $derived(path.startsWith('/chat'));
	const myOpenIssues = $derived(pm.issues.filter((i) => !i.archived && i.assigneeId === meId && i.status !== 'done' && i.type !== 'epic').length);
	const ideasOpen = $derived(ws.ideas.filter((i) => i.status === 'open').length);

	const active = (href: string) => (href === '/' ? path === '/' : path === href || path.startsWith(href + '/'));
	const fullBleed = $derived(
		path.startsWith('/chat') ||
			path.startsWith('/projects/') ||
			path.startsWith('/issues') ||
			path.startsWith('/inbox') ||
			path.startsWith('/wiki') ||
			path.startsWith('/learn') ||
			path.startsWith('/brain') ||
			path.startsWith('/calendar'),
	);

	let sidebarMode = $state<'work' | 'chat'>('work');
	$effect(() => {
		if (data.chat) syncChatOverview(data.chat);
	});
	$effect(() => {
		sidebarMode = path.startsWith('/chat') ? 'chat' : 'work';
	});

	let expandedProjects = $state<Record<number, boolean>>({});
	let contentOpen = $state(true);
	let opsOpen = $state(true);
	let newMenuOpen = $state(false);
	let bellOpen = $state(false);
	let dragProjId = $state<number | null>(null);
	let projCtx = $state<null | { x: number; y: number; project: Project }>(null);
	let chordG = false;
	let chordTimer: ReturnType<typeof setTimeout> | undefined;

	$effect(() => {
		const m = path.match(/^\/projects\/([^/]+)/);
		if (m) {
			const cur = activeProjects.find((p) => p.key.toLowerCase() === m[1].toLowerCase());
			if (cur && expandedProjects[cur.id] === undefined) {
				expandedProjects = { ...expandedProjects, [cur.id]: true };
			}
		} else if (activeProjects[0] && Object.keys(expandedProjects).length === 0) {
			expandedProjects = { [activeProjects[0].id]: true };
		}
	});

	onMount(() => {
		initTheme();
		initPortalPrefs();
		const stopChat = initChatRealtime(meId);
		const refresh = () =>
			document.visibilityState === 'visible' &&
			!ui.peek &&
			!ui.idea &&
			!ui.item &&
			!ui.issueId &&
			!ui.newIssue &&
			!ui.newProject &&
			!ui.agent &&
			invalidate('desk:workspace');
		const t = setInterval(refresh, 30_000);
		document.addEventListener('visibilitychange', refresh);
		return () => {
			stopChat();
			clearInterval(t);
			document.removeEventListener('visibilitychange', refresh);
		};
	});

	$effect(() => {
		const postId = Number(searchParams.get('post'));
		if (postId && !ui.peek) {
			const p = ws.posts.find((x) => x.id === postId);
			if (p) openPost(p);
		}
		const issueKey = searchParams.get('issue');
		if (issueKey) {
			const iss = pm.issues.find((x) => x.key.toLowerCase() === issueKey.toLowerCase());
			if (iss && ui.issueId !== iss.id) openIssue(iss.id);
		}
	});

	$effect(() => {
		path;
		ui.navOpen = false;
		newMenuOpen = false;
		bellOpen = false;
	});

	const breadcrumbs = $derived.by(() => {
		if (path === '/') return [{ label: 'Home', href: '/' }];
		if (path.startsWith('/chat')) {
			const m = path.match(/^\/chat\/(\d+)/);
			if (m) {
				const ch = chatUi.overview.channels.find((c) => c.id === Number(m[1]));
				const chName = ch ? (ch.kind === 'public' || ch.kind === 'private' ? `#${ch.name}` : channelDisplayName(ch, ws.members, meId)) : 'Channel';
				return [
					{ label: 'Chat', href: getPreferredChatHref() },
					{ label: chName, href: null },
				];
			}
			const view = searchParams.get('view');
			if (view === 'threads') return [{ label: 'Chat', href: getPreferredChatHref() }, { label: 'Threads', href: null }];
			if (view === 'unreads') return [{ label: 'Chat', href: getPreferredChatHref() }, { label: 'Unreads', href: null }];
			if (view === 'saved') return [{ label: 'Chat', href: getPreferredChatHref() }, { label: 'Saved', href: null }];
			return [{ label: 'Chat', href: '/chat' }];
		}
		if (path.startsWith('/learn/')) {
			const trail = learnTrail(page.data.learnPages ?? [], learnIdFromParam(path.split('/')[2]) ?? 0);
			return [{ label: 'Learn', href: '/learn' }, ...trail.map((p) => ({ label: learnTitle(p), href: learnHref(p) }))];
		}
		if (path.startsWith('/teams/')) {
			const slug = path.split('/')[2];
			const tm = pm.teams.find((t) => t.slug.toLowerCase() === slug?.toLowerCase());
			return [
				{ label: 'Teams', href: '/team' },
				{ label: tm?.name ?? slug, href: null },
			];
		}
		if (path.startsWith('/projects/')) {
			const key = path.split('/')[2];
			const proj = pm.projects.find((p) => p.key.toLowerCase() === key?.toLowerCase());
			const tab = searchParams.get('tab') || 'board';
			const tabLabel = tab.charAt(0).toUpperCase() + tab.slice(1);
			return [
				{ label: 'Projects', href: '/projects' },
				{ label: proj ? `${proj.key} · ${proj.name}` : key, href: `/projects/${proj?.key ?? key}` },
				{ label: tabLabel, href: null },
			];
		}
		const map: [string, string][] = [
			['/projects', 'Projects'],
			['/issues', 'All Issues'],
			['/inbox', 'Inbox'],
			['/my-work', 'My Work'],
			['/week', 'My Work'],
			['/calendar', 'Calendar'],
			['/posts', 'Posts'],
			['/ideas', 'Ideas'],
			['/channels', 'Channels'],
			['/stats', 'Stats'],
			['/branches', 'Branches'],
			['/releases', 'Releases'],
			['/learn', 'Learn'],
			['/wiki', 'Team Wiki'],
			['/brain', 'Source Brain'],
			['/sora-labs', 'Sora Labs'],
			['/budget', 'Budget'],
			['/team', 'Team'],
			['/archive', 'Archive'],
			['/settings', 'Settings'],
		];
		const match = map.find(([p]) => path === p || path.startsWith(p + '/'));
		return [{ label: match?.[1] ?? 'Nomi Portal', href: match?.[0] ?? '/' }];
	});

	function currentProjectId(): number | undefined {
		const m = path.match(/^\/projects\/([^/]+)/);
		if (m) {
			const cur = activeProjects.find((p) => p.key.toLowerCase() === m[1].toLowerCase());
			if (cur) return cur.id;
		}
		return activeProjects[0]?.id;
	}

	async function onDropProject(targetId: number) {
		if (dragProjId == null || dragProjId === targetId) return;
		const ids = activeProjects.map((p) => p.id);
		const from = ids.indexOf(dragProjId);
		const to = ids.indexOf(targetId);
		if (from < 0 || to < 0) return;
		ids.splice(from, 1);
		ids.splice(to, 0, dragProjId);
		dragProjId = null;
		await api('POST', '/api/projects/reorder', { ids });
	}

	async function toggleFavProject(e: MouseEvent, p: Project) {
		e.preventDefault();
		e.stopPropagation();
		const isFav = meId != null && p.favoritedBy.includes(meId);
		await api('PATCH', `/api/projects/${p.id}`, { favorite: !isFav });
	}

	function onkey(e: KeyboardEvent) {
		if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
			e.preventDefault();
			ui.palette = !ui.palette;
			return;
		}
		if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'l') {
			e.preventDefault();
			toggleDeskTheme();
			return;
		}
		if ((e.metaKey || e.ctrlKey) && e.shiftKey && e.key.toLowerCase() === 'm') {
			e.preventDefault();
			if (inChat) goto('/');
			else goto(getPreferredChatHref());
			return;
		}
		const t = e.target as HTMLElement | null;
		if (t?.closest('input, textarea, select, [contenteditable]') || e.metaKey || e.ctrlKey || e.altKey) return;

		if (e.key === 'Escape') {
			newMenuOpen = false;
			bellOpen = false;
			return;
		}
		if (e.key === '[') {
			e.preventDefault();
			toggleSidebar();
			return;
		}
		if (e.key === '?') {
			e.preventDefault();
			ui.shortcuts = !ui.shortcuts;
			return;
		}
		if (chordG) {
			chordG = false;
			clearTimeout(chordTimer);
			const k = e.key.toLowerCase();
			const dest: Record<string, string> = {
				h: '/',
				i: '/inbox',
				t: '/my-work',
				p: '/projects',
				l: '/issues',
				c: '/calendar',
				w: '/wiki',
				b: '/brain',
				d: '/sora-labs',
				m: '/team',
				s: '/settings',
			};
			if (dest[k]) {
				e.preventDefault();
				goto(dest[k]);
			}
			return;
		}
		if (e.key.toLowerCase() === 'g') {
			chordG = true;
			clearTimeout(chordTimer);
			chordTimer = setTimeout(() => (chordG = false), 1100);
			return;
		}
		if (e.key.toLowerCase() === 'n' && !ui.newIssue && !ui.peek) {
			e.preventDefault();
			openNewIssue({ projectId: currentProjectId() });
			return;
		}
		if (e.key.toLowerCase() === 'p' && !ui.newProject) {
			e.preventDefault();
			ui.newProject = true;
		}
	}

	const PROJ_SUBVIEWS: { key: string; label: string; icon: any }[] = [
		{ key: 'board', label: 'Board', icon: Columns3 },
		{ key: 'list', label: 'List', icon: List },
		{ key: 'timeline', label: 'Timeline', icon: GanttChart },
		{ key: 'files', label: 'Files', icon: Paperclip },
	];

	const navRow = (isActive: boolean) =>
		[
			'group flex h-8 items-center gap-2.5 rounded-sm px-2.5 text-ui transition-colors',
			isActive ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2/60 hover:text-text',
		].join(' ');
</script>

<svelte:window onkeydown={onkey} onclick={() => (projCtx = null)} />

<div data-app-shell class="fixed inset-0 flex overflow-hidden bg-bg text-text">
	<!-- Collapsible Sidebar -->
	<aside
		class={[
			'fixed inset-y-0 left-0 z-30 flex h-full shrink-0 flex-col border-r border-border bg-surface/60 transition-[width,transform] duration-200 md:static md:translate-x-0',
			ui.sidebarCollapsed ? 'md:w-14' : 'w-62',
			ui.navOpen ? 'w-64 translate-x-0 bg-bg shadow-float' : '-translate-x-full',
		]}
		aria-label="Portal navigation"
	>
		<!-- Brand Header -->
		<div class={['flex h-11.5 shrink-0 items-center border-b border-border', ui.sidebarCollapsed ? 'justify-center px-2' : 'gap-2 px-3']}>
			<a href="/" class="flex items-center gap-2">
				<img src="/favicon.svg" alt="" class="size-5 shrink-0" />
				{#if !ui.sidebarCollapsed}
					<span class="text-ui font-semibold tracking-wordmark">nomi</span>
					<span class="text-ui text-text-3">portal</span>
				{/if}
			</a>
			{#if !ui.sidebarCollapsed}
				<span class="flex-1"></span>
				<button
					type="button"
					onclick={toggleSidebar}
					title="Collapse sidebar ([)"
					class="hidden size-7 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text md:inline-flex"
				>
					<PanelLeftClose size={15} strokeWidth={1.75} />
				</button>
				<span class="md:hidden"><IconButton icon={X} label="Close menu" variant="ghost" onclick={() => (ui.navOpen = false)} /></span>
			{/if}
		</div>

		<!-- 2-Tab Mode Switcher (Work | Chat) -->
		{#if !ui.sidebarCollapsed}
			<div class="shrink-0 border-b border-border px-2.5 py-2">
				<div role="tablist" aria-label="Workspace mode" class="grid grid-cols-2 gap-1 rounded-md border border-border bg-bg p-0.5">
					<button
						type="button"
						role="tab"
						aria-selected={sidebarMode === 'work'}
						onclick={() => {
							sidebarMode = 'work';
							if (inChat) goto('/');
						}}
						class={[
							'flex h-7 items-center justify-center gap-1.5 rounded-sm text-caption font-medium transition-all',
							sidebarMode === 'work' ? 'bg-surface text-text shadow-xs ring-1 ring-border' : 'text-text-3 hover:text-text',
						]}
					>
						<LayoutDashboard size={13} strokeWidth={1.85} />
						<span>Work</span>
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={sidebarMode === 'chat'}
						onclick={() => {
							sidebarMode = 'chat';
							if (!inChat) goto(getPreferredChatHref());
						}}
						class={[
							'relative flex h-7 items-center justify-center gap-1.5 rounded-sm text-caption font-medium transition-all',
							sidebarMode === 'chat' ? 'bg-surface text-text shadow-xs ring-1 ring-border' : 'text-text-3 hover:text-text',
						]}
					>
						<MessageSquare size={13} strokeWidth={1.85} />
						<span>Chat</span>
						{#if chatMentions > 0}
							<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{chatMentions}</span>
						{:else if chatUnread > 0}
							<span class="size-1.5 rounded-full bg-accent"></span>
						{/if}
					</button>
				</div>
			</div>
		{:else}
			<div class="hidden shrink-0 flex-col items-center gap-1 border-b border-border py-2 md:flex">
				<button
					type="button"
					onclick={() => {
						sidebarMode = 'work';
						if (inChat) goto('/');
					}}
					title="Work mode"
					class={['flex size-8 items-center justify-center rounded-sm transition-colors', sidebarMode === 'work' ? 'bg-surface-2 text-text ring-1 ring-border-strong' : 'text-text-3 hover:bg-surface-2 hover:text-text']}
				>
					<LayoutDashboard size={15} strokeWidth={1.85} />
				</button>
				<button
					type="button"
					onclick={() => {
						sidebarMode = 'chat';
						if (!inChat) goto(getPreferredChatHref());
					}}
					title="Chat mode (⌘⇧M)"
					class={['relative flex size-8 items-center justify-center rounded-sm transition-colors', sidebarMode === 'chat' ? 'bg-surface-2 text-text ring-1 ring-border-strong' : 'text-text-3 hover:bg-surface-2 hover:text-text']}
				>
					<MessageSquare size={15} strokeWidth={1.85} />
					{#if chatUnread > 0}
						<span class="absolute top-1 right-1 size-1.5 rounded-full bg-accent"></span>
					{/if}
				</button>
			</div>
		{/if}

		{#if ui.sidebarCollapsed}
			{#if sidebarMode === 'chat'}
				<ChatSidebarNav collapsed={true} members={ws.members} projects={activeProjects} teams={pm.teams} {meId} />
			{:else}
			<!-- Collapsed 56px Icon Rail -->
			<nav class="hidden min-h-0 flex-1 overflow-y-auto py-2.5 md:block">
				<div class="flex min-h-full flex-col items-center gap-1">
				<button
					type="button"
					onclick={toggleSidebar}
					title="Expand sidebar ([)"
					class="mb-1 flex size-8 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
				>
					<PanelLeftOpen size={16} strokeWidth={1.75} />
				</button>
				<a href="/" title="Home (G H)" class={['flex size-8 items-center justify-center rounded-sm', active('/') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<LayoutDashboard size={16} strokeWidth={1.75} />
				</a>
				<a href="/inbox" title="Inbox (G I)" class={['relative flex size-8 items-center justify-center rounded-sm', active('/inbox') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<Inbox size={16} strokeWidth={1.75} />
					{#if unreadCount}<span class="absolute top-1 right-1 size-1.5 rounded-full bg-accent"></span>{/if}
				</a>
				<a href="/my-work" title="My Work (G T)" class={['flex size-8 items-center justify-center rounded-sm', active('/my-work') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<ListChecks size={16} strokeWidth={1.75} />
				</a>
				<span class="my-1.5 h-px w-6 bg-border"></span>
				{#each activeProjects as p (p.id)}
					<a
						href="/projects/{p.key}"
						title="{p.key} · {p.name}"
						class={['flex size-8 items-center justify-center rounded-sm', path.startsWith(`/projects/${p.key}`) ? 'bg-surface-2 ring-1 ring-border-strong' : 'hover:bg-surface-2']}
					>
						<ProjectIcon icon={p.icon} color={p.color} size="xs" />
					</a>
				{/each}
				<button
					type="button"
					onclick={() => (ui.newProject = true)}
					title="New project (P)"
					class="flex size-8 items-center justify-center rounded-sm text-text-3 hover:bg-surface-2 hover:text-text"
				>
					<Plus size={15} strokeWidth={1.75} />
				</button>
				<span class="my-1.5 h-px w-6 bg-border"></span>
				<a href="/calendar" title="Calendar (G C)" class={['flex size-8 items-center justify-center rounded-sm', active('/calendar') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<CalendarDays size={16} strokeWidth={1.75} />
				</a>
				<a href="/posts" title="Content Posts" class={['flex size-8 items-center justify-center rounded-sm', active('/posts') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<Clapperboard size={16} strokeWidth={1.75} />
				</a>
				<a href="/releases" title="Releases" class={['flex size-8 items-center justify-center rounded-sm', active('/releases') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<Rocket size={16} strokeWidth={1.75} />
				</a>
				<a href="/learn" title="Learn" class={['flex size-8 items-center justify-center rounded-sm', active('/learn') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<GraduationCap size={16} strokeWidth={1.75} />
				</a>
				<a href="/wiki" title="Team Wiki (G W)" class={['flex size-8 items-center justify-center rounded-sm', active('/wiki') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<Library size={16} strokeWidth={1.75} />
				</a>
				<a href="/brain" title="Source Brain (G B)" class={['flex size-8 items-center justify-center rounded-sm', active('/brain') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<BookOpen size={16} strokeWidth={1.75} />
				</a>
				<a href="/sora-labs" title="Sora Labs (G D)" class={['flex size-8 items-center justify-center rounded-sm', active('/sora-labs') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<Palette size={16} strokeWidth={1.75} />
				</a>
				<a href="/team" title="Team (G M)" class={['flex size-8 items-center justify-center rounded-sm', active('/team') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
					<Users size={16} strokeWidth={1.75} />
				</a>
				<div class="mt-auto flex flex-col items-center gap-1 pt-2">
					<a href="/settings" title="Settings (G S)" class={['flex size-8 items-center justify-center rounded-sm', active('/settings') ? 'bg-surface-2 text-text' : 'text-text-2 hover:bg-surface-2 hover:text-text']}>
						<Settings size={16} strokeWidth={1.75} />
					</a>
					<Person name={data.user.name} hideName size="sm" />
				</div>
				</div>
			</nav>
			{/if}
		{:else}
			{#if sidebarMode === 'chat'}
				<ChatSidebarNav collapsed={false} members={ws.members} projects={activeProjects} teams={pm.teams} {meId} />
			{:else}
			<!-- Expanded Sidebar -->
			<nav class="min-h-0 flex-1 overflow-y-auto px-2 py-2.5">
				<div class="flex flex-col gap-0.5">
				<!-- Personal -->
				<a href="/" class={navRow(active('/'))}>
					<LayoutDashboard size={15} strokeWidth={1.75} class="shrink-0 text-text-3 group-hover:text-text-2" />
					<span class="min-w-0 flex-1 truncate">Home</span>
				</a>
				<a href="/inbox" class={navRow(active('/inbox'))}>
					<Inbox size={15} strokeWidth={1.75} class="shrink-0 text-text-3 group-hover:text-text-2" />
					<span class="min-w-0 flex-1 truncate">Inbox</span>
					{#if unreadCount}
						<span class="rounded-full bg-accent px-1.5 py-0.5 font-mono text-[10px] leading-none font-semibold text-accent-ink">{unreadCount}</span>
					{/if}
				</a>
				<a href="/my-work" class={navRow(active('/my-work') || active('/week'))}>
					<ListChecks size={15} strokeWidth={1.75} class="shrink-0 text-text-3 group-hover:text-text-2" />
					<span class="min-w-0 flex-1 truncate">My Work</span>
					{#if myOpenIssues}
						<span class="font-mono text-label text-text-3">{myOpenIssues}</span>
					{/if}
				</a>

				<!-- PROJECTS TREE (Gr8r-style Multi-Project with Board / List / Timeline / Files) -->
				<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
					<a href="/projects" class="font-mono text-label tracking-label text-text-3 uppercase hover:text-text">Projects</a>
					<button
						type="button"
						onclick={() => (ui.newProject = true)}
						title="New project (P)"
						class="inline-flex size-5 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
					>
						<Plus size={13} strokeWidth={1.75} />
					</button>
				</div>

				{#each activeProjects as proj (proj.id)}
					{@const isProjActive = path.startsWith(`/projects/${proj.key}`)}
					{@const currentTab = isProjActive ? (searchParams.get('tab') || 'board') : null}
					{@const isFav = meId != null && proj.favoritedBy.includes(meId)}
					{@const isExpanded = Boolean(expandedProjects[proj.id])}
					<div
						role="listitem"
						draggable="true"
						ondragstart={() => (dragProjId = proj.id)}
						ondragover={(e) => e.preventDefault()}
						ondrop={() => onDropProject(proj.id)}
						class="flex flex-col"
					>
						<div
							role="group"
							oncontextmenu={(e) => {
								e.preventDefault();
								projCtx = { x: Math.min(e.clientX, window.innerWidth - 200), y: Math.min(e.clientY, window.innerHeight - 160), project: proj };
							}}
							class={['group flex h-8 items-center gap-1.5 rounded-sm px-2 text-ui transition-colors', isProjActive ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2/60 hover:text-text']}
						>
							<button
								type="button"
								aria-label="Toggle {proj.name} views"
								onclick={() => (expandedProjects = { ...expandedProjects, [proj.id]: !isExpanded })}
								class="inline-flex size-4 shrink-0 items-center justify-center rounded-xs text-text-3 hover:text-text"
							>
								{#if isExpanded}<ChevronDown size={12} />{:else}<ChevronRight size={12} />{/if}
							</button>
							<a href="/projects/{proj.key}" class="flex min-w-0 flex-1 items-center gap-2">
								<ProjectIcon icon={proj.icon} color={proj.color} size="xs" />
								<span class="truncate">{proj.name}</span>
							</a>
							{#if proj.isPrivate}
								<Lock size={11} class="shrink-0 text-text-3" />
							{/if}
							<button
								type="button"
								onclick={(e) => {
									e.preventDefault();
									e.stopPropagation();
									ui.editProject = proj;
								}}
								title="Rename & edit {proj.name}"
								class="shrink-0 text-text-3 opacity-0 hover:text-text group-hover:opacity-100"
							>
								<Pencil size={11} />
							</button>
							<button
								type="button"
								onclick={(e) => toggleFavProject(e, proj)}
								title={isFav ? 'Unstar project' : 'Star project'}
								class={['shrink-0 text-text-3 hover:text-warning', isFav ? 'opacity-100 text-warning' : 'opacity-0 group-hover:opacity-100']}
							>
								<Star size={12} fill={isFav ? 'currentColor' : 'none'} />
							</button>
							<span class={['size-1.5 shrink-0 rounded-full', PROJECT_STATUS_META[proj.status].dot]} title={PROJECT_STATUS_META[proj.status].label}></span>
						</div>

						{#if isExpanded}
							<div class="ml-4.5 mt-0.5 flex flex-col gap-0.5 border-l border-border pl-2.5 pb-1">
								{#each PROJ_SUBVIEWS as sv (sv.key)}
									{@const Icon = sv.icon}
									<a
										href="/projects/{proj.key}?tab={sv.key}"
										class={[
											'flex h-7 items-center gap-2 rounded-sm px-2 text-caption transition-colors',
											isProjActive && currentTab === sv.key
												? 'bg-surface-2 font-medium text-text'
												: 'text-text-3 hover:bg-surface-2/50 hover:text-text',
										]}
									>
										<Icon size={13} strokeWidth={1.75} class="shrink-0" />
										<span>{sv.label}</span>
									</a>
								{/each}
							</div>
						{/if}
					</div>
				{/each}

				<a href="/issues" class={navRow(active('/issues'))}>
					<FolderKanban size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="min-w-0 flex-1 truncate">All Issues</span>
					<span class="font-mono text-label text-text-3">{pm.issues.filter((i) => !i.archived && i.type !== 'epic').length}</span>
				</a>
				<a href="/archive" class={navRow(active('/archive'))}>
					<Archive size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="min-w-0 flex-1 truncate">Archive</span>
				</a>

				<!-- TEAMS (matches Gr8r Teams sidebar menu) -->
				<div class="mt-4 mb-1 flex items-center justify-between px-2.5">
					<span class="font-mono text-label tracking-label text-text-3 uppercase">Teams</span>
					<button
						type="button"
						onclick={() => (ui.teamModal = { team: null })}
						title="New team"
						class="inline-flex size-5 items-center justify-center rounded-xs text-text-3 hover:bg-surface-2 hover:text-text"
					>
						<Plus size={13} strokeWidth={1.75} />
					</button>
				</div>
				{#each pm.teams as tm (tm.id)}
					<div class={['group flex h-8 items-center gap-2 rounded-sm px-2.5 text-ui transition-colors', path === `/teams/${tm.slug}` ? 'bg-surface-2 font-medium text-text' : 'text-text-2 hover:bg-surface-2/60 hover:text-text']}>
						<a href="/teams/{tm.slug}" class="flex min-w-0 flex-1 items-center gap-2.5">
							<span class="text-text-3 group-hover:text-text-2"><TeamIcon icon={tm.icon} size={15} /></span>
							<span class="truncate">{tm.name}</span>
						</a>
						<button
							type="button"
							onclick={() => (ui.teamModal = { team: tm })}
							title="Edit {tm.name}"
							class="shrink-0 text-text-3 opacity-0 hover:text-text group-hover:opacity-100"
						>
							<Pencil size={11} />
						</button>
					</div>
				{/each}

				<!-- SHIPPING -->
				<div class="mt-4 mb-1 px-2.5 font-mono text-label tracking-label text-text-3 uppercase">Shipping</div>
				<a href="/branches" class={navRow(active('/branches'))}>
					<GitBranch size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="truncate">Branches</span>
				</a>
				<a href="/releases" class={navRow(active('/releases'))}>
					<Rocket size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="truncate">Releases</span>
				</a>

				<!-- CONTENT (Collapsible) -->
				<button
					type="button"
					onclick={() => (contentOpen = !contentOpen)}
					class="mt-4 mb-1 flex items-center justify-between px-2.5 font-mono text-label tracking-label text-text-3 uppercase hover:text-text"
				>
					<span>Content</span>
					{#if contentOpen}<ChevronDown size={12} />{:else}<ChevronRight size={12} />{/if}
				</button>
				{#if contentOpen}
					<a href="/calendar" class={navRow(active('/calendar'))}>
						<CalendarDays size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Calendar</span>
					</a>
					<a href="/posts" class={navRow(active('/posts'))}>
						<Clapperboard size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Posts</span>
					</a>
					<a href="/ideas" class={navRow(active('/ideas'))}>
						<Lightbulb size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="min-w-0 flex-1 truncate">Ideas</span>
						{#if ideasOpen}<span class="font-mono text-label text-text-3">{ideasOpen}</span>{/if}
					</a>
					<a href="/channels" class={navRow(active('/channels'))}>
						<Megaphone size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Channels</span>
					</a>
					<a href="/stats" class={navRow(active('/stats'))}>
						<ChartColumn size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Stats</span>
					</a>
				{/if}

				<!-- KNOWLEDGE -->
				<div class="mt-4 mb-1 px-2.5 font-mono text-label tracking-label text-text-3 uppercase">Knowledge</div>
				<a href="/learn" class={navRow(active('/learn'))}>
					<GraduationCap size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="truncate">Learn</span>
				</a>
				<a href="/wiki" class={navRow(active('/wiki'))}>
					<Library size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="truncate">Team Wiki</span>
				</a>
				<a href="/brain" class={navRow(active('/brain'))}>
					<BookOpen size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="truncate">Source Brain</span>
				</a>
				<a href="/sora-labs" class={navRow(active('/sora-labs'))}>
					<Palette size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
					<span class="truncate">Sora Labs</span>
				</a>

				<!-- OPERATIONS (Collapsible) -->
				<button
					type="button"
					onclick={() => (opsOpen = !opsOpen)}
					class="mt-4 mb-1 flex items-center justify-between px-2.5 font-mono text-label tracking-label text-text-3 uppercase hover:text-text"
				>
					<span>Operations</span>
					{#if opsOpen}<ChevronDown size={12} />{:else}<ChevronRight size={12} />{/if}
				</button>
				{#if opsOpen}
					<a href="/budget" class={navRow(active('/budget'))}>
						<Wallet size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Budget</span>
					</a>
					<a href="/team" class={navRow(active('/team'))}>
						<Users size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Team</span>
					</a>
					<a href="/settings" class={navRow(active('/settings'))}>
						<Settings size={15} strokeWidth={1.75} class="shrink-0 text-text-3" />
						<span class="truncate">Settings</span>
					</a>
				{/if}
				</div>
			</nav>
			{/if}

			<!-- User Footer -->
			<div class="flex shrink-0 items-center gap-2 border-t border-border px-3 py-2.5">
				<Person name={data.user.name} hideName size="md" />
				<a href="/settings" class="flex min-w-0 flex-1 flex-col hover:opacity-85">
					<span class="truncate text-ui font-medium">{data.user.name}</span>
					<span class="truncate text-caption text-text-3">{data.user.email}</span>
				</a>
				<form method="POST" action="/logout"><IconButton type="submit" icon={LogOut} label="Sign out" variant="ghost" /></form>
			</div>
		{/if}
	</aside>

	{#if ui.navOpen}
		<button type="button" aria-label="Close menu" class="fixed inset-0 z-20 bg-overlay md:hidden" onclick={() => (ui.navOpen = false)}></button>
	{/if}

	<!-- Main Content Column -->
	<div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
		<!-- Unified 46px Top Bar -->
		<header class="flex h-11.5 shrink-0 items-center gap-2 border-b border-border bg-bg px-3 md:px-5">
			<span class="md:hidden">
				<IconButton icon={Menu} label="Open menu" variant="ghost" onclick={() => (ui.navOpen = true)} />
			</span>

			<!-- Breadcrumbs -->
			<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-caption">
				{#each breadcrumbs as crumb, idx (idx)}
					{#if idx > 0}<span class={['text-text-3', active('/learn') && 'max-md:hidden']}>/</span>{/if}
					{#if crumb.href && idx < breadcrumbs.length - 1}
						<a href={crumb.href} class={['truncate text-text-3 hover:text-text', active('/learn') && 'max-md:hidden']}>{crumb.label}</a>
					{:else}
						<span class="truncate font-medium text-text">{crumb.label}</span>
					{/if}
				{/each}
			</nav>

			<span class="flex-1"></span>

			<!-- Search / Command Palette Trigger -->
			<button
				type="button"
				onclick={() => (ui.palette = true)}
				class="flex h-7.5 items-center gap-2 rounded-sm border border-border bg-surface px-2.5 text-caption text-text-3 transition-colors hover:border-border-strong hover:text-text sm:w-56"
			>
				<Search size={13} strokeWidth={1.75} class="shrink-0" />
				<span class="hidden flex-1 truncate text-left sm:inline">Search or jump to…</span>
				<kbd class="hidden font-mono text-label text-text-3 sm:inline">⌘K</kbd>
			</button>

			<!-- Ask Nomi -->
			<button
				type="button"
				onclick={() => (ui.agent = true)}
				title="Ask Nomi AI"
				class="inline-flex h-7.5 items-center gap-1.5 rounded-sm border border-border bg-surface px-2 text-caption text-text-2 hover:border-border-strong hover:text-text"
			>
				<Sparkles size={13} strokeWidth={1.75} class="text-accent" />
				<span class="hidden lg:inline">Ask Nomi</span>
			</button>

			<!-- Notifications Bell Popover -->
			<div class="relative">
				<button
					type="button"
					onclick={() => {
						bellOpen = !bellOpen;
						newMenuOpen = false;
					}}
					aria-label="Notifications"
					class="relative inline-flex size-7.5 items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text"
				>
					<Bell size={15} strokeWidth={1.75} />
					{#if unreadCount}
						<span class="absolute top-1.5 right-1.5 size-1.5 rounded-full bg-accent"></span>
					{/if}
				</button>
				{#if bellOpen}
					<div class="absolute right-0 z-40 mt-1.5 w-80 overflow-hidden rounded-md border border-border-strong bg-surface shadow-float">
						<div class="flex items-center justify-between border-b border-border px-3 py-2">
							<span class="text-caption font-semibold">Inbox</span>
							<a href="/inbox" class="text-caption text-accent hover:underline">Open all →</a>
						</div>
						<div class="max-h-72 overflow-y-auto">
							{#each pm.notifications.slice(0, 6) as n (n.id)}
								<button
									type="button"
									onclick={async () => {
										bellOpen = false;
										if (!n.readAt) await api('PATCH', `/api/inbox/${n.id}`, { read: true });
										if (n.issueId) openIssue(n.issueId);
										else if (n.href) goto(n.href);
									}}
									class={['flex w-full items-start gap-2.5 border-b border-border px-3 py-2.5 text-left last:border-0 hover:bg-surface-2', !n.readAt && 'bg-accent-bg/20']}
								>
									<span class={['mt-1.5 size-1.5 shrink-0 rounded-full', n.readAt ? 'bg-transparent' : 'bg-accent']}></span>
									<span class="min-w-0 flex-1">
										<span class="block truncate text-caption font-medium text-text">{n.title}</span>
										{#if n.body}<span class="block truncate text-label text-text-3">{n.body}</span>{/if}
									</span>
									<span class="shrink-0 text-label text-text-3">{timeAgo(n.createdAt)}</span>
								</button>
							{:else}
								<p class="px-4 py-6 text-center text-caption text-text-3">All caught up.</p>
							{/each}
						</div>
					</div>
				{/if}
			</div>

			<!-- + New Dropdown -->
			<div class="relative">
				<button
					type="button"
					onclick={() => {
						newMenuOpen = !newMenuOpen;
						bellOpen = false;
					}}
					class="inline-flex h-7.5 items-center gap-1 rounded-sm border border-border-strong bg-surface px-2.5 text-caption font-medium text-text hover:bg-surface-2"
				>
					<Plus size={14} strokeWidth={2} />
					<span class="hidden sm:inline">New</span>
					<ChevronDown size={12} />
				</button>
				{#if newMenuOpen}
					<div class="absolute right-0 z-40 mt-1.5 w-48 overflow-hidden rounded-md border border-border-strong bg-surface p-1 shadow-float">
						<button
							type="button"
							onclick={() => {
								newMenuOpen = false;
								openNewIssue({ projectId: currentProjectId() });
							}}
							class="flex w-full items-center justify-between rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
						>
							<span>New issue</span><kbd class="font-mono text-label text-text-3">N</kbd>
						</button>
						<button
							type="button"
							onclick={() => {
								newMenuOpen = false;
								ui.newProject = true;
							}}
							class="flex w-full items-center justify-between rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
						>
							<span>New project</span><kbd class="font-mono text-label text-text-3">P</kbd>
						</button>
						<button
							type="button"
							onclick={() => {
								newMenuOpen = false;
								chatUi.newChannelModal = true;
							}}
							class="flex w-full items-center justify-between rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
						>
							<span>New chat channel</span>
						</button>
						<button
							type="button"
							onclick={() => {
								newMenuOpen = false;
								chatUi.newDmModal = true;
							}}
							class="flex w-full items-center justify-between rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
						>
							<span>New direct message</span>
						</button>
						<button
							type="button"
							onclick={() => {
								newMenuOpen = false;
								openPost(null, { ownerId: meId });
							}}
							class="flex w-full items-center justify-between rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
						>
							<span>New social post</span>
						</button>
						{#if data.user.canEditWiki}
							<a
								href="/wiki?new=1"
								onclick={() => (newMenuOpen = false)}
								class="flex w-full items-center justify-between rounded-sm px-2.5 py-1.5 text-left text-caption text-text hover:bg-surface-2"
							>
								<span>New wiki chapter</span>
							</a>
						{/if}
					</div>
				{/if}
			</div>

			<!-- Theme Toggle -->
			<button
				type="button"
				onclick={toggleDeskTheme}
				title="Switch theme (⌘⇧L)"
				aria-label="Switch theme"
				class="inline-flex size-7.5 items-center justify-center rounded-sm text-text-2 hover:bg-surface-2 hover:text-text"
			>
				{#if themeState.current === 'dark'}<Sun size={15} strokeWidth={1.75} />{:else}<Moon size={15} strokeWidth={1.75} />{/if}
			</button>
		</header>

		<!-- Page Canvas -->
		<main class={['relative min-h-0 flex-1', fullBleed ? 'overflow-hidden' : 'overflow-y-auto pb-16 md:pb-0']}>
			{#if fullBleed}
				<div class="h-full min-h-0 w-full pb-14 md:pb-0">
					{@render children()}
				</div>
			{:else}
				<div class="mx-auto w-full max-w-[1320px] px-4 pt-6 pb-20 md:px-7 md:pt-7">
					{@render children()}
				</div>
			{/if}
		</main>

		<!-- Mobile Bottom Bar -->
		<nav aria-label="Mobile quick navigation" class="fixed inset-x-0 bottom-0 z-20 flex h-14 items-center justify-around border-t border-border bg-bg/95 backdrop-blur md:hidden">
			<a href="/" class={['flex flex-col items-center gap-0.5 text-[11px]', active('/') ? 'text-accent' : 'text-text-3']}>
				<LayoutDashboard size={18} strokeWidth={1.75} /><span>Home</span>
			</a>
			<a href={getPreferredChatHref()} class={['relative flex flex-col items-center gap-0.5 text-[11px]', inChat ? 'text-accent' : 'text-text-3']}>
				<MessageSquare size={18} strokeWidth={1.75} /><span>Chat</span>
				{#if chatUnread > 0}<span class="absolute top-0 right-0 size-1.5 rounded-full bg-accent"></span>{/if}
			</a>
			<a href="/projects" class={['flex flex-col items-center gap-0.5 text-[11px]', active('/projects') ? 'text-accent' : 'text-text-3']}>
				<FolderKanban size={18} strokeWidth={1.75} /><span>Projects</span>
			</a>
			<a href="/inbox" class={['relative flex flex-col items-center gap-0.5 text-[11px]', active('/inbox') ? 'text-accent' : 'text-text-3']}>
				<Inbox size={18} strokeWidth={1.75} /><span>Inbox</span>
				{#if unreadCount}<span class="absolute top-0 right-1 size-1.5 rounded-full bg-accent"></span>{/if}
			</a>
			<button type="button" onclick={() => (ui.navOpen = true)} class="flex flex-col items-center gap-0.5 text-[11px] text-text-3">
				<Menu size={18} strokeWidth={1.75} /><span>More</span>
			</button>
		</nav>
	</div>
</div>

<!-- Global Overlays -->
<IssueDrawer />
<NewIssueModal />
<NewProjectModal />
<EditProjectModal />
<TeamModal />
<NewChannelModal />
<NewDmModal />
<MessageToIssueModal />
<ChatLightbox />
<ChatToast />
<CommandPalette />

{#if projCtx}
	{@const p = projCtx.project}
	{@const isFav = meId != null && p.favoritedBy.includes(meId)}
	<div style="left: {projCtx.x}px; top: {projCtx.y}px" class="fixed z-50 w-48 overflow-hidden rounded-md border border-border-strong bg-surface p-1 text-caption shadow-float">
		<button type="button" onclick={() => (ui.editProject = p)} class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text hover:bg-surface-2">Rename & edit project</button>
		<button type="button" onclick={() => api('PATCH', `/api/projects/${p.id}`, { favorite: !isFav })} class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text hover:bg-surface-2">
			{isFav ? 'Remove from starred' : 'Star project'}
		</button>
		<button type="button" onclick={() => api('PATCH', `/api/projects/${p.id}`, { archived: true }, `Archived ${p.name}`)} class="flex w-full rounded-xs px-2.5 py-1.5 text-left text-text-2 hover:bg-surface-2">
			Archive project
		</button>
	</div>
{/if}
<ShortcutsModal />
<PostPeek />
<IdeaPeek />
<ItemPeek />
<AgentPanel />

{#if ui.toast}
	<div role="status" class="fixed bottom-16 left-1/2 z-50 -translate-x-1/2 rounded-sm bg-text px-3.5 py-2 text-ui text-bg shadow-float md:bottom-5">{ui.toast}</div>
{/if}
