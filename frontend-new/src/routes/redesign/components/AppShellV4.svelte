<script lang="ts">
	import type { Snippet } from 'svelte';
	import {
		Activity,
		ArrowUpRight,
		Bot,
		ChevronDown,
		Code2,
		Database,
		Download,
		Eye,
		FolderKanban,
		FolderPlus,
		Globe,
		HelpCircle,
		History,
		House,
		Inbox,
		KeyRound,
		Layers,
		MessageCircle,
		MessageSquare,
		Moon,
		Palette,
		PanelLeft,
		Plus,
		Rocket,
		Search,
		Settings,
		SquareKanban,
		SquareTerminal,
		Sun,
		Users,
		X,
	} from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { m } from '$lib/paraglide/messages';
	import Button from '$lib/ui/primitives/Button.svelte';
	import type { AppTool, ChatThread, NomiRedesignStore, ProjectKind } from '../store.svelte';

	type Props = {
		store: NomiRedesignStore;
		onNewAgent?: () => void;
		onNewChat?: () => void;
		onNewApp?: () => void;
		children: Snippet;
	};
	let { store, onNewAgent, onNewChat, onNewApp, children }: Props = $props();

	let appSwitcherOpen = $state(false);
	let plusOpen = $state(false);
	let crewFilter = $state<'all' | 'unread'>('all');
	let railQuery = $state('');
	let searchQuery = $state('');
	let newAppName = $state('');
	let newAppKind = $state<ProjectKind>('web');
	let newAppPrompt = $state('');

	$effect(() => {
		if (typeof window !== 'undefined' && window.innerWidth < 1024) {
			store.railOpen = false;
		}
	});

	const BUILD_TOOLS: { id: AppTool; label: string; icon: typeof Eye }[] = [
		{ id: 'preview', label: 'Preview', icon: Eye },
		{ id: 'design', label: 'Design', icon: Palette },
		{ id: 'code', label: 'Code', icon: Code2 },
	];

	const OPS_TOOLS: { id: AppTool; label: string; icon: typeof Database }[] = [
		{ id: 'database', label: 'Database', icon: Database },
		{ id: 'deployments', label: 'Deployments', icon: History },
		{ id: 'issues', label: 'Issues', icon: SquareKanban },
		{ id: 'monitor', label: 'Monitor', icon: Activity },
	];

	const SHIP_TOOLS: { id: AppTool; label: string; icon: typeof Globe }[] = [
		{ id: 'domain', label: 'Domain', icon: Globe },
		{ id: 'team', label: 'Team & Access', icon: Users },
		{ id: 'secrets', label: 'Secrets', icon: KeyRound },
		{ id: 'settings', label: 'App Settings', icon: Settings },
	];

	const filteredRailChats = $derived(
		store.chats.filter((chat) => {
			if (crewFilter === 'unread' && chat.unread === 0 && !chat.needsYou) return false;
			if (railQuery.trim()) {
				const q = railQuery.toLowerCase();
				return (
					chat.title.toLowerCase().includes(q) ||
					chat.roleTag.toLowerCase().includes(q) ||
					chat.preview.toLowerCase().includes(q)
				);
			}
			return true;
		}),
	);

	const needsThreads = $derived(filteredRailChats.filter((c) => c.needsYou));
	const roomThreads = $derived(filteredRailChats.filter((c) => !c.needsYou && c.group === 'workspace'));
	const crewThreads = $derived(filteredRailChats.filter((c) => !c.needsYou && c.group !== 'workspace'));

	const filteredChats = $derived(
		searchQuery.trim()
			? store.chats.filter((c) => c.title.toLowerCase().includes(searchQuery.toLowerCase()))
			: store.chats,
	);
	const filteredApps = $derived(
		searchQuery.trim()
			? store.apps.filter((a) => a.name.toLowerCase().includes(searchQuery.toLowerCase()))
			: store.apps,
	);

	function moveThroughFound(event: KeyboardEvent & { currentTarget: HTMLElement }) {
		if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
		const rows = [...(event.currentTarget.closest('.search-modal')?.querySelectorAll<HTMLButtonElement>('.search-row') ?? [])];
		if (rows.length === 0) return;
		event.preventDefault();
		event.stopPropagation();
		const at = rows.indexOf(document.activeElement as HTMLButtonElement);
		const next = event.key === 'ArrowDown' ? Math.min(at + 1, rows.length - 1) : at - 1;
		if (next < 0) event.currentTarget.closest('.search-modal')?.querySelector<HTMLInputElement>('.search-input')?.focus();
		else rows[next].focus();
	}

	function onkeydown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			store.searchOpen = !store.searchOpen;
		} else if (event.key === 'Escape') {
			store.searchOpen = false;
			store.publishOpen = false;
			store.exportOpen = false;
			store.newAppOpen = false;
			appSwitcherOpen = false;
			plusOpen = false;
		}
	}

	function submitNewApp(event: SubmitEvent) {
		event.preventDefault();
		store.startNewApp(newAppName, newAppKind, newAppPrompt);
		newAppName = '';
		newAppPrompt = '';
	}
</script>

<svelte:window {onkeydown} />

{#snippet crewRow(chat: ChatThread)}
	<button
		type="button"
		class="crew-chat-row"
		data-active={store.agentPage === 'chat' && store.activeChatId === chat.id}
		data-needs={chat.needsYou ? 'true' : undefined}
		onclick={() => store.openChat(chat.id)}
	>
		<span class="crew-mascot-slot">
			{#if chat.members?.length && chat.group !== 'workspace'}
				<span class="group-stack" aria-hidden="true">
					{#each chat.members.slice(0, 3) as memberId, idx (idx)}
						<span class="group-stack-item">
							<Mascot agent={memberId} size={20} live />
						</span>
					{/each}
				</span>
			{:else if chat.members?.length}
				<span class="cluster-grid" aria-hidden="true">
					{#each chat.members.slice(0, 4) as memberId, idx (idx)}
						<Mascot agent={memberId} size={16} live={false} />
					{/each}
				</span>
			{:else}
				<Mascot agent={chat.agent} size={32} live />
			{/if}
			{#if chat.needsYou}
				<span class="needs-dot" aria-label="Needs decision">
					<Icon icon={HelpCircle} size={12} />
				</span>
			{:else if chat.unread > 0}
				<span class="unread-dot" aria-label="{chat.unread} unread">{chat.unread}</span>
			{/if}
		</span>

		<span class="crew-row-body">
			<span class="crew-row-top">
				<span class="crew-row-name">{chat.title}</span>
				<span class="crew-role-pill">{chat.roleTag}</span>
				<span class="crew-row-time">{chat.updated}</span>
			</span>
			<span class="crew-row-preview">{chat.preview}</span>
		</span>
	</button>
{/snippet}

<div class="shell-root">
	<a href="#nv-main" class="skip-link">Skip to main content</a>
	<aside class="spine" aria-label="Primary navigation">
		<div class="spine-top">
			<button
				type="button"
				class="brand-btn"
				aria-label="Nomi Home"
				title="Nomi Home"
				onclick={() => store.openHome()}
			>
				{#if store.streaming}
					<span class="brand-halo" aria-hidden="true"></span>
				{/if}
				<Mascot agent="nomi" size={32} live mood={store.streaming ? 'thinking' : 'idle'} />
			</button>

			<button
				type="button"
				class="spine-btn"
				data-active={store.mode === 'agent' && store.agentPage === 'home'}
				aria-label="Home"
				title="Home"
				onclick={() => store.openHome()}
			>
				<Icon icon={House} size={16} />
			</button>

			{#if !store.demo}
			<button
				type="button"
				class="spine-btn"
				data-active={store.mode === 'agent' && store.agentPage === 'chat'}
				aria-label="Crew chats"
				title="Crew chats"
				onclick={() => store.openChat(store.activeChatId)}
			>
				<Icon icon={MessageSquare} size={16} />
			</button>

			<button
				type="button"
				class="spine-btn"
				data-active={store.mode === 'app' || (store.mode === 'agent' && store.agentPage === 'apps')}
				aria-label="Apps & Build"
				title="Apps & Build"
				onclick={() => (store.mode === 'app' ? store.openAppsList() : store.openApp(store.activeAppId))}
			>
				<Icon icon={Layers} size={16} />
			</button>

			<button
				type="button"
				class="spine-btn"
				data-active={store.mode === 'agent' && store.agentPage === 'inbox'}
				aria-label="Inbox"
				title="Inbox"
				onclick={() => store.openInbox()}
			>
				<Icon icon={Inbox} size={16} />
				{#if store.unreadCount > 0}
					<span class="spine-badge" aria-label="{store.unreadCount} unread">{store.unreadCount}</span>
				{/if}
			</button>
			{/if}
		</div>

		<div class="spine-bottom">
			{#if !store.demo}
			<button
				type="button"
				class="spine-btn"
				aria-label="Search (Cmd+K)"
				title="Search (⌘K)"
				onclick={() => (store.searchOpen = true)}
			>
				<Icon icon={Search} size={16} />
			</button>

			<button
				type="button"
				class="spine-btn"
				aria-label={store.railOpen ? 'Collapse sidebar' : 'Expand sidebar'}
				title={store.railOpen ? 'Collapse sidebar' : 'Expand sidebar'}
				onclick={() => (store.railOpen = !store.railOpen)}
			>
				<Icon icon={PanelLeft} size={16} />
			</button>
			{/if}

			<button
				type="button"
				class="spine-btn"
				aria-label={store.theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'}
				title={store.theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'}
				onclick={() => store.toggleTheme()}
			>
				<Icon icon={store.theme === 'dark' ? Sun : Moon} size={16} />
			</button>

			{#if !store.demo}
			<button
				type="button"
				class="spine-btn"
				data-active={store.mode === 'agent' && store.agentPage === 'settings'}
				aria-label="Settings"
				title="Settings"
				onclick={() => store.openSettings()}
			>
				<Icon icon={Settings} size={16} />
			</button>

			<button
				type="button"
				class="avatar-btn"
				aria-label={`${store.person.name} · ${store.person.plan}`}
				title={`${store.person.name} · ${store.person.plan}`}
				onclick={() => store.openSettings()}
			>
				{store.person.initials}
			</button>
			{/if}
		</div>
	</aside>

	{#if store.railOpen && !store.demo}
		<div class="tablet-scrim" role="presentation" onpointerdown={() => (store.railOpen = false)}></div>
		<nav class="context-rail" data-mode={store.mode} aria-label="Workspace navigation">
			<div class="rail-header">
				<div class="mode-switch" role="tablist" aria-label="Workspace mode">
					<button
						type="button"
						role="tab"
						aria-selected={store.mode === 'agent'}
						class="mode-tab"
						onclick={() => (store.mode = 'agent')}
					>
						<Icon icon={MessageSquare} size={13} />
						<span>Crew</span>
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={store.mode === 'app'}
						class="mode-tab"
						onclick={() => store.openApp(store.activeAppId, store.activeAppTool)}
					>
						<Icon icon={Layers} size={13} />
						<span>App</span>
					</button>
				</div>
			</div>

			{#if store.mode === 'agent'}
				<div class="crew-search-bar">
					<label class="rail-search">
						<Icon icon={Search} size={14} />
						<input bind:value={railQuery} type="search" placeholder="Search" aria-label="Search chats" class="outline-none" />
					</label>
					<div class="rail-plus-anchor">
						<button
							type="button"
							class="rail-plus"
							aria-label="New"
							title="New crew, chat, or app"
							aria-haspopup="menu"
							aria-expanded={plusOpen}
							onclick={() => (plusOpen = !plusOpen)}
						>
							<Icon icon={Plus} size={16} />
						</button>
						{#if plusOpen}
							<div class="rail-plus-backdrop" role="presentation" onclick={() => (plusOpen = false)}></div>
							<div class="rail-plus-menu" role="menu" aria-label="Create new">
								<button
									type="button"
									role="menuitem"
									class="rail-plus-item"
									onclick={() => {
										plusOpen = false;
										if (onNewAgent) onNewAgent();
										else store.focusComposer();
									}}
								>
									<Icon icon={Bot} size={16} />
									<span>New crew</span>
								</button>
								<button
									type="button"
									role="menuitem"
									class="rail-plus-item"
									onclick={() => {
										plusOpen = false;
										if (onNewChat) onNewChat();
										else store.focusComposer();
									}}
								>
									<Icon icon={MessageCircle} size={16} />
									<span>{m.nav_new_chat()}</span>
								</button>
								<button
									type="button"
									role="menuitem"
									class="rail-plus-item"
									onclick={() => {
										plusOpen = false;
										if (onNewApp) onNewApp();
										else store.newAppOpen = true;
									}}
								>
									<Icon icon={FolderPlus} size={16} />
									<span>New app</span>
								</button>
							</div>
						{/if}
					</div>
				</div>

				<div class="crew-filter-tabs" role="tablist" aria-label="Crew chat filter">
					<button
						type="button"
						role="tab"
						aria-selected={crewFilter === 'all'}
						class="cf-tab"
						onclick={() => (crewFilter = 'all')}
					>
						All
					</button>
					<button
						type="button"
						role="tab"
						aria-selected={crewFilter === 'unread'}
						class="cf-tab"
						onclick={() => (crewFilter = 'unread')}
					>
						<span>Unread</span>
						{#if store.unreadCount > 0}
							<span class="cf-count">{store.unreadCount}</span>
						{/if}
					</button>
				</div>

				<div class="rail-body" data-nv-scroll>
					{#if filteredRailChats.length === 0}
						<div class="rail-empty">
							{#if railQuery.trim()}
								<p class="re-title">No chats match “{railQuery.trim()}”</p>
								<button type="button" class="re-action" onclick={() => (railQuery = '')}>Clear search</button>
							{:else if crewFilter === 'unread'}
								<p class="re-title">No unread chats</p>
								<p class="re-detail">You’ve read every reply from the crew.</p>
							{:else}
								<div class="re-art" aria-hidden="true">
									<span class="re-halo" data-nv-aura-halo></span>
									<span class="re-side re-start"><Mascot agent="koda" size={32} /></span>
									<span class="re-main"><span class="re-scale"><Mascot agent="nomi" size={96} /></span></span>
									<span class="re-side re-end"><Mascot agent="dana" size={32} /></span>
								</div>
								<p class="re-title">No chats yet</p>
								<p class="re-detail">Start one with the crew and it shows up here.</p>
								<Button variant="secondary" size="sm" onclick={() => store.focusComposer()}>
									<Icon icon={Plus} size={14} />
									<span>New chat</span>
								</Button>
							{/if}
						</div>
					{/if}
					{#if needsThreads.length > 0}
						<div class="rail-section">
							<div class="rail-label-row">
								<span class="rail-label">Needs you</span>
								<span class="needs-count">{needsThreads.length}</span>
							</div>
							<div class="rail-list">
								{#each needsThreads as chat (chat.id)}
									{@render crewRow(chat)}
								{/each}
							</div>
						</div>
					{/if}

					{#if roomThreads.length > 0}
						<div class="rail-section">
							<span class="rail-label">Project rooms</span>
							<div class="rail-list">
								{#each roomThreads as chat (chat.id)}
									{@render crewRow(chat)}
								{/each}
							</div>
						</div>
					{/if}

					{#if crewThreads.length > 0}
						<div class="rail-section">
							<span class="rail-label">Direct crew</span>
							<div class="rail-list">
								{#each crewThreads as chat (chat.id)}
									{@render crewRow(chat)}
								{/each}
							</div>
						</div>
					{/if}
				</div>

				{#if store.planCard}
				<div class="rail-footer">
					<button type="button" class="plan-card" onclick={() => store.openSettings()}>
						<div class="plan-row-top">
							<span class="plan-title">{store.planCard.title}</span>
							<span class="plan-action">
								<span>Manage</span>
								<Icon icon={ArrowUpRight} size={12} />
							</span>
						</div>
						<div class="plan-track" aria-hidden="true">
							<span class="plan-fill" style:width={`${Math.round(store.planCard.share * 100)}%`}></span>
						</div>
						<div class="plan-row-meta">
							<span class="plan-usage">{store.planCard.usage}</span>
							{#if store.planCard.reset}<span class="plan-reset">{store.planCard.reset}</span>{/if}
						</div>
					</button>
				</div>
				{/if}
			{:else}
				<div class="rail-body" data-nv-scroll>
					<button type="button" class="primary-rail-btn" onclick={() => (store.newAppOpen = true)}>
						<Icon icon={Plus} size={14} />
						<span>Create new app</span>
					</button>

					<div class="switcher-wrap">
						<button
							type="button"
							class="app-switcher"
							aria-expanded={appSwitcherOpen}
							onclick={() => (appSwitcherOpen = !appSwitcherOpen)}
						>
							<Mascot agent={store.activeApp.agent} size={20} live />
							<span class="switcher-copy">
								<span class="switcher-name">{store.activeApp.name}</span>
								<span class="switcher-sub">{store.activeApp.workspace} · {store.activeApp.version}</span>
							</span>
							<Icon icon={ChevronDown} size={14} />
						</button>

						{#if appSwitcherOpen}
							<div class="switcher-menu">
								{#each store.apps as app (app.id)}
									<button
										type="button"
										class="switcher-option"
										data-active={app.id === store.activeAppId}
										onclick={() => {
											store.openApp(app.id, 'preview');
											appSwitcherOpen = false;
										}}
									>
										<span class="status-dot" data-tone={app.status}></span>
										<span class="switcher-opt-name">{app.name}</span>
										<span class="switcher-opt-ver">{app.version}</span>
									</button>
								{/each}
								<button
									type="button"
									class="switcher-all"
									onclick={() => {
										appSwitcherOpen = false;
										store.openAppsList();
									}}
								>
									<Icon icon={FolderKanban} size={13} />
									<span>View all apps</span>
								</button>
							</div>
						{/if}
					</div>

					<div class="rail-section">
						<span class="rail-label">Build</span>
						<div class="rail-list">
							{#each BUILD_TOOLS as tool (tool.id)}
								<button
									type="button"
									class="tool-row"
									data-active={store.activeAppTool === tool.id}
									onclick={() => (store.activeAppTool = tool.id)}
								>
									<Icon icon={tool.icon} size={15} />
									<span>{tool.label}</span>
								</button>
							{/each}
							<button
								type="button"
								class="tool-row"
								aria-pressed={store.consoleOpen}
								onclick={() => (store.consoleOpen = !store.consoleOpen)}
							>
								<Icon icon={SquareTerminal} size={15} />
								<span>Console</span>
								<span class="tool-pill" data-open={store.consoleOpen}>
									{#if store.consoleOpen}<span class="pill-dot" aria-hidden="true"></span>{/if}
									<span>{store.activeApp.consoleLines.length}</span>
								</span>
							</button>
						</div>
					</div>

					<div class="rail-section">
						<span class="rail-label">Data & Ops</span>
						<div class="rail-list">
							{#each OPS_TOOLS as tool (tool.id)}
								<button
									type="button"
									class="tool-row"
									data-active={store.activeAppTool === tool.id}
									onclick={() => (store.activeAppTool = tool.id)}
								>
									<Icon icon={tool.icon} size={15} />
									<span>{tool.label}</span>
									{#if tool.id === 'database' && store.activeApp.tables.length}
										<span class="tool-pill">{store.activeApp.tables.length}</span>
									{:else if tool.id === 'issues' && store.activeApp.issues.length}
										<span class="tool-pill">{store.activeApp.issues.length}</span>
									{/if}
								</button>
							{/each}
						</div>
					</div>

					<div class="rail-section">
						<span class="rail-label">Publish & Ownership</span>
						<div class="rail-list">
							{#each SHIP_TOOLS as tool (tool.id)}
								<button
									type="button"
									class="tool-row"
									data-active={store.activeAppTool === tool.id}
									onclick={() => (store.activeAppTool = tool.id)}
								>
									<Icon icon={tool.icon} size={15} />
									<span>{tool.label}</span>
								</button>
							{/each}
						</div>
					</div>
				</div>

				<div class="rail-footer">
					<button type="button" class="export-rail-btn" onclick={() => (store.exportOpen = true)}>
						<Icon icon={Download} size={14} />
						<span>Export full repo</span>
						<Icon icon={ArrowUpRight} size={13} />
					</button>
				</div>
			{/if}
		</nav>
	{/if}

	<main id="nv-main" tabindex="-1" class="stage" data-rail={store.railOpen}>
		{@render children()}
	</main>

	{#if store.mode === 'agent' && store.agentPage !== 'chat' && !store.demo}
		<nav class="mobile-tabbar" aria-label="Mobile navigation">
			<button
				type="button"
				class="m-tab"
				data-active={store.agentPage === 'home'}
				aria-current={store.agentPage === 'home' ? 'page' : undefined}
				onclick={() => store.openHome()}
			>
				<Icon icon={House} size={18} />
				<span>Home</span>
			</button>
			<button
				type="button"
				class="m-tab"
				data-active={store.agentPage === 'crew'}
				aria-current={store.agentPage === 'crew' ? 'page' : undefined}
				onclick={() => store.openCrewList()}
			>
				<span class="m-tab-icon">
					<Icon icon={MessageSquare} size={18} />
					{#if store.crewUnreadCount > 0}
						<span class="m-tab-badge">{store.crewUnreadCount}</span>
					{/if}
				</span>
				<span>Crew</span>
			</button>
			<button
				type="button"
				class="m-tab"
				data-active={store.agentPage === 'apps'}
				aria-current={store.agentPage === 'apps' ? 'page' : undefined}
				onclick={() => store.openAppsList()}
			>
				<Icon icon={Layers} size={18} />
				<span>Apps</span>
			</button>
			<button
				type="button"
				class="m-tab"
				data-active={store.agentPage === 'inbox'}
				aria-current={store.agentPage === 'inbox' ? 'page' : undefined}
				onclick={() => store.openInbox()}
			>
				<span class="m-tab-icon">
					<Icon icon={Inbox} size={18} />
					{#if store.unreadCount > 0}
						<span class="m-tab-badge">{store.unreadCount}</span>
					{/if}
				</span>
				<span>Inbox</span>
			</button>
			<button
				type="button"
				class="m-tab"
				data-active={store.agentPage === 'settings'}
				aria-current={store.agentPage === 'settings' ? 'page' : undefined}
				onclick={() => store.openSettings()}
			>
				<Icon icon={Settings} size={18} />
				<span>Settings</span>
			</button>
		</nav>
	{/if}
</div>

{#if store.searchOpen}
	<div class="modal-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (store.searchOpen = false)}>
		<div class="modal-panel search-modal" role="dialog" aria-modal="true" aria-label="Quick search" tabindex="-1">
			<div class="search-head">
				<Icon icon={Search} size={16} />
				<input
					bind:value={searchQuery}
					type="search"
					placeholder={store.liveSearch ? m.search_field() : 'Jump to a crew member, app, or tool…'}
					aria-label={store.liveSearch ? m.search_field() : 'Quick search'}
					class="search-input"
					oninput={() => store.lookUp(searchQuery)}
					onkeydown={moveThroughFound}
					{@attach (input) => input.focus()}
				/>
				<button type="button" class="icon-x" aria-label="Close search" onclick={() => (store.searchOpen = false)}>
					<Icon icon={X} size={15} />
				</button>
			</div>
			<div class="search-body" data-nv-scroll onkeydown={moveThroughFound} role="presentation">
				{#if store.liveSearch && searchQuery.trim()}
					{#if store.searching}
						<p class="search-note" role="status">{m.search_searching()}</p>
					{:else if store.searchFailed}
						<p class="search-note" role="alert">{m.search_failed()}</p>
					{:else if store.found && store.found.length === 0}
						<p class="search-note" role="status">{m.search_empty({ query: searchQuery.trim() })}</p>
					{:else if store.found}
						{#each store.found as group (group.kind)}
							<span class="rail-label">{store.searchLabel(group.kind)}</span>
							{#each group.rows as row (row.id)}
								<button type="button" class="search-row" onclick={() => store.openFound(row.href)}>
									<span class="search-title">{row.title}{#if row.snippet}<span class="search-snippet"> · {row.snippet}</span>{/if}</span>
									<span class="search-meta">{row.meta}</span>
								</button>
							{/each}
						{/each}
					{/if}
				{:else}
				<span class="rail-label">Apps</span>
				{#each filteredApps as app (app.id)}
					<button
						type="button"
						class="search-row"
						onclick={() => {
							store.openApp(app.id);
							store.searchOpen = false;
						}}
					>
						<Mascot agent={app.agent} size={16} live={false} />
						<span class="search-title">{app.name}</span>
						<span class="search-meta">{app.url}</span>
					</button>
				{/each}
				<span class="rail-label">Crew</span>
				{#each filteredChats as chat (chat.id)}
					<button
						type="button"
						class="search-row"
						onclick={() => {
							store.openChat(chat.id);
							store.searchOpen = false;
						}}
					>
						<Mascot agent={chat.agent} size={16} live={false} />
						<span class="search-title">{chat.title}</span>
						<span class="search-meta">{chat.roleTag}</span>
					</button>
				{/each}
				{/if}
			</div>
		</div>
	</div>
{/if}

{#if store.publishOpen}
	<div class="modal-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (store.publishOpen = false)}>
		<div class="modal-panel" role="dialog" aria-modal="true" aria-label="Publish app" tabindex="-1">
			<div class="modal-head">
				<div class="modal-title-wrap">
					<Icon icon={Rocket} size={16} />
					<h3>Publish {store.activeApp.name}</h3>
				</div>
				<button type="button" class="icon-x" aria-label="Close" onclick={() => (store.publishOpen = false)}>
					<Icon icon={X} size={15} />
				</button>
			</div>
			{#if store.demo}
				<p class="modal-sub">Puts {store.activeApp.name} on a live link anyone can open. Demo links are deleted after {store.demo.keepDays} days.</p>
				<div class="fact-list">
					<div class="fact-row"><span>Hosting cost</span><span>Rp 0 · free in the demo</span></div>
				</div>
			{:else}
			<p class="modal-sub">Deploys {store.activeApp.version} to <strong>{store.activeApp.url}</strong>. Previous versions remain reversible in Deployments.</p>
			<div class="fact-list">
				<div class="fact-row"><span>Changes included</span><span>{store.activeApp.unpublishedChanges || 1} verified update</span></div>
				<div class="fact-row"><span>Database</span><span>PostgreSQL · {store.activeApp.tables.length} tables kept intact</span></div>
				<div class="fact-row"><span>Hosting cost</span><span>Rp 0 · included in Starter</span></div>
			</div>
			{/if}
			<div class="modal-actions">
				<button type="button" class="btn-ghost" onclick={() => (store.publishOpen = false)}>Cancel</button>
				<button type="button" class="btn-accent" onclick={() => store.publishActiveApp()}>
					<Icon icon={Rocket} size={14} />
					<span>Publish live</span>
				</button>
			</div>
		</div>
	</div>
{/if}

{#if store.exportOpen}
	<div class="modal-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (store.exportOpen = false)}>
		<div class="modal-panel" role="dialog" aria-modal="true" aria-label="Export repository" tabindex="-1">
			<div class="modal-head">
				<div class="modal-title-wrap">
					<Icon icon={Download} size={16} />
					<h3>Export {store.activeApp.name}</h3>
				</div>
				<button type="button" class="icon-x" aria-label="Close" onclick={() => (store.exportOpen = false)}>
					<Icon icon={X} size={15} />
				</button>
			</div>
			<p class="modal-sub">Your code and data belong to you. Export the complete SvelteKit repo, Dockerfile, and SQL schema to run anywhere.</p>
			<div class="fact-list">
				<div class="fact-row"><span>Source files</span><span>{store.activeApp.files.length} app routes + config</span></div>
				<div class="fact-row"><span>Database dump</span><span>PostgreSQL schema & seed SQL</span></div>
				<div class="fact-row"><span>Lock-in</span><span>None · standard Git / ZIP</span></div>
			</div>
			<div class="modal-actions">
				<button type="button" class="btn-ghost" onclick={() => (store.exportOpen = false)}>Close</button>
				<button
					type="button"
					class="btn-accent"
					onclick={() => {
						store.exportOpen = false;
						store.toast('Repository ZIP ready', `${store.activeApp.name.toLowerCase().replace(/\s+/g, '-')}.zip downloaded`);
					}}
				>
					<Icon icon={Download} size={14} />
					<span>Download ZIP</span>
				</button>
			</div>
		</div>
	</div>
{/if}

{#if store.newAppOpen}
	<div class="modal-backdrop" role="presentation" onpointerdown={(e) => e.target === e.currentTarget && (store.newAppOpen = false)}>
		<div class="modal-panel" role="dialog" aria-modal="true" aria-label="Create new app" tabindex="-1">
			<form class="modal-form" onsubmit={submitNewApp}>
				<div class="modal-head">
					<div class="modal-title-wrap">
						<Mascot agent="koda" size={20} live />
						<h3>Create a new project</h3>
					</div>
					<button type="button" class="icon-x" aria-label="Close" onclick={() => (store.newAppOpen = false)}>
						<Icon icon={X} size={15} />
					</button>
				</div>
				<div class="field-group">
					<label class="field-label" for="new-app-name">Project name</label>
					<input
						id="new-app-name"
						bind:value={newAppName}
						type="text"
						placeholder="e.g. Kasir Kedai Bakmi"
						class="field-input"
						required
					/>
				</div>
				<div class="field-group">
					<span class="field-label">Type</span>
					<div class="kind-row">
						{#each [{ id: 'web', label: 'Web app' }, { id: 'presentation', label: 'Presentation' }, { id: 'video', label: 'Video' }] as item (item.id)}
							<button
								type="button"
								class="kind-pill"
								data-active={newAppKind === item.id}
								onclick={() => (newAppKind = item.id as ProjectKind)}
							>
								{item.label}
							</button>
						{/each}
					</div>
				</div>
				<div class="field-group">
					<label class="field-label" for="new-app-prompt">What should Koda build first?</label>
					<textarea
						id="new-app-prompt"
						bind:value={newAppPrompt}
						rows="3"
						placeholder="Describe the pages, data, or checkout flow you want…"
						class="field-input"
					></textarea>
				</div>
				<div class="modal-actions">
					<button type="button" class="btn-ghost" onclick={() => (store.newAppOpen = false)}>Cancel</button>
					<button type="submit" class="btn-accent">
						<Icon icon={Plus} size={14} />
						<span>Start building</span>
					</button>
				</div>
			</form>
		</div>
	</div>
{/if}

<div class="toast-stack" role="status" aria-live="polite" aria-atomic="true">
	{#each store.toasts as item (item.id)}
		<div class="toast-card" data-tone={item.tone}>
			<span class="toast-dot" aria-hidden="true"></span>
			<div class="toast-copy">
				<span class="toast-title">{item.title}</span>
				{#if item.detail}<span class="toast-detail">{item.detail}</span>{/if}
			</div>
		</div>
	{/each}
</div>

<style>
	.shell-root {
		display: flex;
		height: 100dvh;
		width: 100%;
		overflow: hidden;
		background: var(--nv-rail);
		color: var(--nv-text);
	}

	.skip-link {
		position: fixed;
		top: 8px;
		left: 8px;
		z-index: 100;
		padding: 8px 14px;
		border-radius: 9px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		text-decoration: none;
		transform: translateY(-200%);
	}

	.skip-link:focus-visible {
		transform: translateY(0);
	}

	.spine {
		display: flex;
		width: 54px;
		flex-shrink: 0;
		flex-direction: column;
		align-items: center;
		justify-content: space-between;
		padding: 12px 0;
		background: transparent;
		border-inline-end: 1px solid var(--nv-border);
	}

	.spine-top,
	.spine-bottom {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
	}

	.brand-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		margin-bottom: 6px;
		border: 0;
		background: transparent;
		cursor: pointer;
		transition: transform 140ms ease;
	}

	.brand-btn:hover {
		transform: scale(1.06);
	}

	.brand-btn:active {
		transform: scale(0.95);
	}

	.brand-halo {
		position: absolute;
		inset: -6px;
		border-radius: 999px;
		background: conic-gradient(from 0deg in oklab, var(--nv-aura-1), var(--nv-aura-2), var(--nv-aura-4), var(--nv-aura-5), var(--nv-aura-3));
		filter: blur(11px);
		opacity: 0.9;
		pointer-events: none;
	}

	.spine-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		border-radius: 9px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
		transition: background 120ms ease, color 120ms ease, transform 120ms ease;
	}

	.spine-btn:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.spine-btn[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.spine-btn:active {
		transform: scale(0.94);
	}

	.spine-badge {
		position: absolute;
		top: 2px;
		right: 2px;
		min-width: 15px;
		height: 15px;
		padding: 0 4px;
		border-radius: 999px;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 10px;
		font-weight: 700;
		line-height: 15px;
		text-align: center;
		font-variant-numeric: tabular-nums;
	}

	.avatar-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		margin-top: 4px;
		border-radius: 999px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 11px;
		font-weight: 600;
		cursor: pointer;
	}

	.context-rail {
		display: flex;
		width: 256px;
		flex-shrink: 0;
		flex-direction: column;
		background: transparent;
		padding-block: var(--nv-shell-inset);
		padding-inline-end: 6px;
	}

	.rail-header {
		display: flex;
		height: var(--nv-topbar-h);
		flex-shrink: 0;
		align-items: center;
		padding: 0 10px;
	}

	.mode-switch {
		display: grid;
		width: 100%;
		grid-template-columns: 1fr 1fr;
		gap: 4px;
		padding: 3px;
		border-radius: 10px;
		background: var(--nv-bg);
		border: 1px solid var(--nv-border);
	}

	.mode-tab {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 28px;
		border-radius: 7px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.mode-tab:hover {
		color: var(--nv-text);
	}

	.mode-tab[aria-selected='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.crew-search-bar {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 12px 6px;
	}

	.rail-search {
		display: flex;
		flex: 1;
		min-width: 0;
		height: 34px;
		align-items: center;
		gap: 8px;
		padding: 0 12px;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-3);
	}

	.rail-search:focus-within {
		border-color: var(--nv-border-strong);
	}

	.rail-search input {
		width: 100%;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		outline: none;
	}

	.rail-search input::placeholder {
		color: var(--nv-text-3);
	}

	.rail-plus-anchor {
		position: relative;
		flex-shrink: 0;
	}

	.rail-plus-backdrop {
		position: fixed;
		inset: 0;
		z-index: 40;
	}

	.rail-plus-menu {
		position: absolute;
		top: calc(100% + 6px);
		right: 0;
		z-index: 50;
		width: 196px;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: 14px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		box-shadow: var(--nv-shadow-lg, 0 16px 40px rgba(0, 0, 0, 0.2));
	}

	.rail-plus-item {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 9px 11px;
		border-radius: 9px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13.5px;
		font-weight: 500;
		text-align: left;
		cursor: pointer;
		transition: background var(--nv-dur-fast, 120ms) ease;
	}

	.rail-plus-item:hover {
		background: var(--nv-surface-2);
	}

	.rail-plus {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		border-radius: 999px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
		cursor: pointer;
		transition: background 120ms ease, transform 120ms ease;
	}

	.rail-plus:hover {
		background: var(--nv-surface-hover);
	}

	.rail-plus:active {
		transform: scale(0.94);
	}

	.crew-filter-tabs {
		display: flex;
		align-items: center;
		gap: 14px;
		padding: 4px 14px 0;
		border-bottom: 1px solid var(--nv-border);
	}

	.cf-tab {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		padding: 7px 0 9px;
		border: 0;
		border-bottom: 2px solid transparent;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.cf-tab[aria-selected='true'] {
		color: var(--nv-text);
		border-bottom-color: var(--nv-text);
	}

	.cf-count {
		padding: 1px 6px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-2);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.rail-body {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 14px;
		overflow-y: auto;
		padding: 10px 10px 12px;
	}

	.primary-rail-btn {
		display: flex;
		align-items: center;
		gap: 8px;
		width: 100%;
		height: 36px;
		padding: 0 12px;
		border-radius: 10px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		box-shadow: var(--nv-specular);
	}

	.primary-rail-btn:hover {
		background: var(--nv-surface-hover);
	}

	.rail-section {
		display: flex;
		flex-direction: column;
		gap: 5px;
	}

	.rail-label-row {
		display: flex;
		align-items: center;
		gap: 6px;
	}

	.rail-label {
		padding: 0 6px;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.03em;
		color: var(--nv-text-3);
	}

	.needs-count {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 17px;
		height: 17px;
		padding: 0 5px;
		border-radius: 999px;
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
		font-size: 10.5px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.rail-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.crew-chat-row {
		display: flex;
		align-items: center;
		gap: 11px;
		width: 100%;
		padding: 9px 9px;
		border-radius: 11px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
		transition: background 90ms ease, border-color 90ms ease;
	}

	.crew-chat-row:hover {
		background: var(--nv-surface-hover);
	}

	.crew-chat-row[data-needs='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
	}

	.crew-chat-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border-strong);
		box-shadow: var(--nv-specular);
	}

	.crew-mascot-slot {
		position: relative;
		display: inline-flex;
		width: 34px;
		height: 34px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
	}

	.cluster-grid {
		display: grid;
		grid-template-columns: 16px 16px;
		gap: 2px;
	}

	.group-stack {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.group-stack-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.group-stack-item + .group-stack-item {
		margin-left: -8px;
	}

	.unread-dot,
	.needs-dot {
		position: absolute;
		right: -3px;
		bottom: -3px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-width: 17px;
		height: 17px;
		padding: 0 4px;
		border-radius: 999px;
		border: 2px solid var(--nv-rail);
		font-size: 10px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.unread-dot {
		background: var(--nv-violet);
		color: oklch(0.99 0.004 295);
	}

	.needs-dot {
		background: var(--nv-warn-badge-bg);
		color: var(--nv-warn-badge-ink);
		padding: 0;
	}

	.crew-row-body {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		gap: 3px;
	}

	.crew-row-top {
		display: flex;
		align-items: center;
		gap: 6px;
		min-width: 0;
	}

	.crew-row-name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
		white-space: nowrap;
	}

	.crew-role-pill {
		padding: 1px 6px;
		border-radius: 5px;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 10.5px;
		font-weight: 500;
		white-space: nowrap;
	}

	.crew-row-time {
		margin-inline-start: auto;
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
		flex-shrink: 0;
	}

	.crew-row-preview {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.tool-row {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		padding: 7px 9px;
		border-radius: 8px;
		border: 1px solid transparent;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		text-align: start;
		cursor: pointer;
	}

	.tool-row:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.tool-row[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		font-weight: 500;
		box-shadow: var(--nv-specular);
	}

	.status-dot {
		width: 7px;
		height: 7px;
		border-radius: 999px;
		flex-shrink: 0;
		background: var(--nv-text-3);
	}

	.status-dot[data-tone='live'] {
		background: var(--nv-accent);
	}

	.status-dot[data-tone='building'] {
		background: var(--nv-warn);
	}

	.tool-pill {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		margin-inline-start: auto;
		padding: 1px 7px;
		border-radius: 999px;
		background: var(--nv-surface-2);
		color: var(--nv-text-3);
		font-size: 11px;
		font-variant-numeric: tabular-nums;
	}

	.tool-pill[data-open='true'] {
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-weight: 600;
	}

	.pill-dot {
		width: 6px;
		height: 6px;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.switcher-wrap {
		position: relative;
	}

	.app-switcher {
		display: flex;
		align-items: center;
		gap: 9px;
		width: 100%;
		padding: 8px 10px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text);
		text-align: start;
		cursor: pointer;
	}

	.switcher-copy {
		display: flex;
		min-width: 0;
		flex: 1;
		flex-direction: column;
	}

	.switcher-name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 13px;
		font-weight: 600;
	}

	.switcher-sub {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.switcher-menu {
		position: absolute;
		top: calc(100% + 6px);
		left: 0;
		right: 0;
		z-index: 30;
		display: flex;
		flex-direction: column;
		gap: 2px;
		padding: 6px;
		border-radius: 11px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.switcher-option,
	.switcher-all {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 7px 8px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-2);
		font-size: 12.5px;
		cursor: pointer;
		text-align: start;
	}

	.switcher-option:hover,
	.switcher-all:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.switcher-option[data-active='true'] {
		background: var(--nv-surface-2);
		color: var(--nv-text);
		font-weight: 500;
	}

	.switcher-opt-name {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.switcher-opt-ver {
		font-size: 11px;
		color: var(--nv-text-3);
	}

	.switcher-all {
		margin-top: 4px;
		border-top: 1px solid var(--nv-border);
		padding-top: 9px;
	}

	.rail-footer {
		padding: 8px 10px 4px;
	}

	.search-snippet {
		font-weight: 400;
		color: var(--nv-text-3);
	}

	.search-note {
		margin: 0;
		padding: 12px 10px;
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.rail-empty {
		display: flex;
		flex: 1;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 6px;
		padding: 24px 16px 48px;
		text-align: center;
	}

	.re-art {
		position: relative;
		display: flex;
		align-items: flex-end;
		margin-bottom: 10px;
	}

	.re-halo {
		position: absolute;
		inset: -26px -34px;
		border-radius: 999px;
		filter: blur(18px);
		opacity: 0.55;
	}

	.re-main,
	.re-side {
		position: relative;
		display: inline-flex;
	}

	.re-main {
		width: 54px;
		height: 54px;
	}

	.re-scale {
		display: block;
		width: 96px;
		height: 96px;
		transform: scale(0.5625);
		transform-origin: 0 0;
	}

	.re-side {
		margin-bottom: 2px;
		opacity: 0.9;
	}

	.re-start {
		margin-inline-end: -8px;
	}

	.re-end {
		margin-inline-start: -8px;
	}

	.re-title {
		margin: 0;
		font-size: 13.5px;
		font-weight: 600;
		color: var(--nv-text);
		overflow-wrap: anywhere;
	}

	.re-detail {
		max-width: 26ch;
		margin: 0 0 8px;
		font-size: 12.5px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.re-action {
		margin-top: 4px;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--nv-accent-text);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.re-action:hover {
		text-decoration: underline;
		text-underline-offset: 3px;
	}

	.plan-card {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 8px;
		padding: 11px 12px;
		border-radius: 12px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		text-align: start;
		cursor: pointer;
		box-shadow: var(--nv-specular);
		transition: border-color 120ms ease, background 120ms ease;
	}

	.plan-card:hover {
		border-color: var(--nv-border-strong);
		background: var(--nv-surface-hover);
	}

	.plan-row-top,
	.plan-row-meta {
		display: flex;
		min-width: 0;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.plan-title {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 12.5px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.plan-action {
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		gap: 3px;
		font-size: 11.5px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.plan-track {
		width: 100%;
		height: 5px;
		overflow: hidden;
		border-radius: 999px;
		background: var(--nv-surface-2);
	}

	.plan-fill {
		display: block;
		height: 100%;
		border-radius: 999px;
		background: var(--nv-accent);
	}

	.plan-usage {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: 11.5px;
		font-weight: 500;
		color: var(--nv-accent-text);
		font-variant-numeric: tabular-nums;
	}

	.plan-reset {
		flex-shrink: 0;
		font-size: 11px;
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.export-rail-btn {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		width: 100%;
		height: 36px;
		padding: 0 11px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.export-rail-btn:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.stage {
		display: flex;
		min-height: 0;
		min-width: 0;
		flex: 1;
		flex-direction: column;
		overflow: hidden;
		margin-block: var(--nv-shell-inset);
		margin-inline-end: var(--nv-shell-inset);
		border-radius: 14px;
		border: 1px solid transparent;
		background: var(--nv-bg);
		box-shadow: var(--nv-panel-shadow);
	}

	.stage[data-rail='false'] {
		margin-inline-start: var(--nv-shell-inset);
	}

	.modal-backdrop {
		position: fixed;
		inset: 0;
		z-index: 60;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 20px;
		background: oklch(0 0 0 / 0.56);
		backdrop-filter: blur(6px);
	}

	.modal-panel {
		display: flex;
		width: 100%;
		max-width: 460px;
		flex-direction: column;
		gap: 16px;
		padding: 20px;
		border-radius: 16px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		color: var(--nv-text);
		box-shadow: var(--nv-shadow-float);
	}

	.modal-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.search-modal {
		padding: 0;
		gap: 0;
		max-width: 520px;
		overflow: hidden;
	}

	.search-head {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 12px 14px;
		border-bottom: 1px solid var(--nv-border);
		color: var(--nv-text-3);
	}

	.search-input {
		flex: 1;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 14px;
		outline: none;
	}

	.search-body {
		display: flex;
		max-height: 360px;
		flex-direction: column;
		gap: 4px;
		overflow-y: auto;
		padding: 10px;
	}

	.search-row {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 9px 10px;
		border-radius: 8px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 13px;
		cursor: pointer;
		text-align: start;
	}

	.search-row:hover {
		background: var(--nv-surface-hover);
	}

	.search-title {
		flex: 1;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.search-meta {
		font-size: 11.5px;
		color: var(--nv-text-3);
	}

	.modal-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.modal-title-wrap {
		display: flex;
		align-items: center;
		gap: 9px;
	}

	.modal-title-wrap h3 {
		margin: 0;
		font-size: 15px;
		font-weight: 600;
	}

	.icon-x {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 7px;
		border: 0;
		background: transparent;
		color: var(--nv-text-3);
		cursor: pointer;
	}

	.icon-x:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.modal-sub {
		margin: 0;
		font-size: 13.5px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	.fact-list {
		display: flex;
		flex-direction: column;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		overflow: hidden;
	}

	.fact-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 10px 12px;
		font-size: 12.5px;
		color: var(--nv-text-2);
		border-bottom: 1px solid var(--nv-border);
		font-variant-numeric: tabular-nums;
	}

	.fact-row:last-child {
		border-bottom: 0;
	}

	.fact-row span:last-child {
		color: var(--nv-text);
		font-weight: 500;
	}

	.field-group {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.field-label {
		font-size: 12px;
		font-weight: 500;
		color: var(--nv-text-2);
	}

	.field-input {
		width: 100%;
		padding: 9px 11px;
		border-radius: 9px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-bg);
		color: var(--nv-text);
		font-size: 13.5px;
		outline: none;
	}

	.field-input:focus {
		border-color: var(--nv-accent);
	}

	.kind-row {
		display: flex;
		gap: 6px;
	}

	.kind-pill {
		flex: 1;
		height: 34px;
		border-radius: 8px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-2);
		font-size: 12.5px;
		font-weight: 500;
		cursor: pointer;
	}

	.kind-pill[data-active='true'] {
		border-color: var(--nv-accent);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
	}

	.modal-actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
	}

	.btn-ghost {
		height: 34px;
		padding: 0 14px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: transparent;
		color: var(--nv-text-2);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
	}

	.btn-ghost:hover {
		background: var(--nv-surface-hover);
		color: var(--nv-text);
	}

	.btn-accent {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		height: 34px;
		padding: 0 14px;
		border-radius: 9px;
		border: 0;
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 13px;
		font-weight: 600;
		cursor: pointer;
	}

	.toast-stack {
		position: fixed;
		right: 18px;
		bottom: 18px;
		z-index: 70;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	.toast-card {
		display: flex;
		align-items: center;
		gap: 10px;
		padding: 10px 14px;
		border-radius: 12px;
		border: 1px solid var(--nv-border-strong);
		background: var(--nv-elevated);
		box-shadow: var(--nv-shadow-float);
	}

	.toast-dot {
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--nv-accent);
		flex-shrink: 0;
	}

	.toast-copy {
		display: flex;
		flex-direction: column;
		gap: 1px;
	}

	.toast-title {
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.toast-detail {
		font-size: 12px;
		color: var(--nv-text-2);
	}

	.mobile-tabbar,
	.tablet-scrim {
		display: none;
	}

	@media (max-width: 1023px) and (min-width: 769px) {
		.tablet-scrim {
			display: block;
			position: fixed;
			inset: 0 0 0 54px;
			z-index: 50;
			background: oklch(0 0 0 / 0.42);
			backdrop-filter: blur(3px);
		}

		.context-rail {
			position: fixed;
			top: 0;
			bottom: 0;
			left: 54px;
			z-index: 55;
			background: var(--nv-rail);
			border-inline-end: 1px solid var(--nv-border-strong);
			box-shadow: var(--nv-shadow-float);
		}

		.stage {
			margin-inline-start: var(--nv-shell-inset);
		}
	}

	@media (max-width: 768px) {
		.shell-root {
			flex-direction: column;
			background: var(--nv-bg);
		}

		.spine,
		.context-rail {
			display: none;
		}

		.stage,
		.stage[data-rail='false'] {
			margin: 0;
			border: 0;
			border-radius: 0;
			box-shadow: none;
		}

		.mobile-tabbar {
			display: grid;
			grid-template-columns: repeat(5, minmax(0, 1fr));
			flex-shrink: 0;
			padding: 6px 6px max(8px, env(safe-area-inset-bottom, 0px));
			border-top: 1px solid var(--nv-border);
			background: color-mix(in oklab, var(--nv-rail) 94%, transparent);
			backdrop-filter: blur(14px);
		}

		.m-tab {
			display: flex;
			flex-direction: column;
			align-items: center;
			justify-content: center;
			gap: 3px;
			min-height: 48px;
			border: 0;
			border-radius: 10px;
			background: transparent;
			color: var(--nv-text-3);
			font-size: 11px;
			font-weight: 500;
			cursor: pointer;
			-webkit-tap-highlight-color: transparent;
		}

		.search-input,
		.field-input {
			font-size: 16px;
		}

		.icon-x {
			width: 40px;
			height: 40px;
		}

		.m-tab[data-active='true'] {
			color: var(--nv-accent-text);
			font-weight: 600;
		}

		.m-tab-icon {
			position: relative;
			display: inline-flex;
			align-items: center;
			justify-content: center;
		}

		.m-tab-badge {
			position: absolute;
			top: -5px;
			right: -9px;
			min-width: 15px;
			height: 15px;
			padding: 0 4px;
			border-radius: 999px;
			background: var(--nv-accent);
			color: var(--nv-accent-ink);
			font-size: 9.5px;
			font-weight: 700;
			line-height: 15px;
			text-align: center;
			font-variant-numeric: tabular-nums;
		}

		.modal-backdrop {
			align-items: flex-end;
			padding: 0;
		}

		.modal-panel,
		.search-modal {
			max-width: 100%;
			border-radius: 20px 20px 0 0;
			border-bottom: 0;
			padding-bottom: max(20px, env(safe-area-inset-bottom, 0px));
		}

		.toast-stack {
			left: 12px;
			right: 12px;
			bottom: 72px;
		}
	}
</style>
