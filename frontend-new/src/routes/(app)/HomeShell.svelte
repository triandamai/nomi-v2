<script lang="ts">
	import type { Snippet } from 'svelte';
	import { House, Inbox, Layers, MessageSquare, Moon, PanelLeft, Plus, Search, Settings, Sun } from '@lucide/svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import { m } from '$lib/paraglide/messages';
	import AppShell from '$lib/ui/shells/AppShell.svelte';
	import CommandPalette, { type CommandItem } from '$lib/ui/shells/CommandPalette.svelte';
	import MobileTabBar, { type MobileTabId } from '$lib/ui/shells/MobileTabBar.svelte';
	import CrewRow from '$lib/ui/blocks/CrewRow.svelte';
	import PlanCard from '$lib/ui/blocks/PlanCard.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import { track } from '$lib/analytics/track';
	import type { MemberStore } from './memberStore.svelte';

	type Props = {
		store: MemberStore;
		children: Snippet;
	};

	let { store, children }: Props = $props();

	let crewFilter = $state<'all' | 'unread'>('all');
	let railQuery = $state('');
	let searchQuery = $state('');
	let mobileTab = $state<MobileTabId>('home');

	$effect(() => {
		if (typeof window !== 'undefined' && window.innerWidth < 1024) {
			store.railOpen = false;
		}
	});

	const filteredThreads = $derived(
		store.threads.filter((thread) => {
			if (crewFilter === 'unread' && !thread.working) return false;
			const q = railQuery.trim().toLowerCase();
			if (!q) return true;
			return (
				thread.title.toLowerCase().includes(q) ||
				thread.roleTag.toLowerCase().includes(q) ||
				thread.preview.toLowerCase().includes(q)
			);
		}),
	);

	const activeThreads = $derived(filteredThreads.filter((thread) => thread.working));
	const roomThreads = $derived(filteredThreads.filter((thread) => !thread.working && thread.group === 'workspace'));
	const crewThreads = $derived(filteredThreads.filter((thread) => !thread.working && thread.group !== 'workspace'));

	const settingsDestinations = $derived<CommandItem[]>([
		{ id: 'set:models', href: '/settings/models', group: m.home_search_group_settings(), label: m.settings_models(), meta: m.settings_ai() },
		{ id: 'set:plan', href: '/settings/plan', group: m.home_search_group_settings(), label: m.settings_plan(), meta: store.person.plan || m.settings_account() },
		{ id: 'set:crew', href: '/settings/crew', group: m.home_search_group_settings(), label: m.settings_crew(), meta: m.settings_ai() },
		{ id: 'set:workspaces', href: '/settings/workspaces', group: m.home_search_group_settings(), label: m.settings_workspaces(), meta: m.settings_workspace() },
		{ id: 'set:general', href: '/settings/general', group: m.home_search_group_settings(), label: m.settings_general(), meta: m.settings_account() },
	]);

	const paletteItems = $derived.by<CommandItem[]>(() => {
		const q = searchQuery.trim().toLowerCase();
		if (q) {
			const live: CommandItem[] = (store.found ?? []).flatMap((group) =>
				group.rows.map((row, idx) => ({
					id: `live:${group.kind}:${row.id}:${idx}`,
					href: row.href,
					group: store.searchLabel(group.kind),
					label: row.title,
					snippet: row.snippet || undefined,
					meta: row.meta,
				})),
			);
			const liveHrefs = new Set((store.found ?? []).flatMap((group) => group.rows.map((row) => row.href)));
			const localApps: CommandItem[] = store.apps
				.filter((app) => !liveHrefs.has(`/projects/${app.id}`) && app.name.toLowerCase().includes(q))
				.map((app) => ({
					id: `app:${app.id}`,
					href: `/projects/${app.id}`,
					group: m.home_search_group_apps(),
					label: app.name,
					meta: app.url || app.updated,
				}));
			const localSettings = settingsDestinations.filter(
				(item) => item.label.toLowerCase().includes(q) || (item.meta ?? '').toLowerCase().includes(q),
			);
			return [...live, ...localApps, ...localSettings];
		}

		const recentApps: CommandItem[] = store.apps.slice(0, 5).map((app) => ({
			id: `app:${app.id}`,
			href: `/projects/${app.id}`,
			group: m.home_search_group_apps(),
			label: app.name,
			meta: app.url || app.updated,
		}));
		const recentCrew: CommandItem[] = store.threads.slice(0, 6).map((thread) => ({
			id: `thread:${thread.id}`,
			href: thread.href,
			group: m.home_search_group_crew(),
			label: thread.title,
			meta: thread.roleTag || thread.updated,
		}));
		return [...recentApps, ...recentCrew, ...settingsDestinations];
	});

	function selectPaletteItem(item: CommandItem) {
		const href = item.href ?? item.id;
		const group = item.id.startsWith('app:') ? 'apps' : item.id.startsWith('set:') ? 'settings' : item.id.startsWith('thread:') ? 'chats' : 'chats';
		track('home.palette_select', { group, zero_results: false });
		searchQuery = '';
		store.openFound(href);
	}

	function selectMobileTab(tab: MobileTabId) {
		if (tab === 'home') store.openHome();
		else if (tab === 'crew') store.openCrewList();
		else if (tab === 'apps') store.openAppsList();
		else if (tab === 'inbox') store.openInbox();
		else if (tab === 'settings') store.openSettings();
	}

	function onkeydown(event: KeyboardEvent) {
		if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			const opening = !store.searchOpen;
			store.searchOpen = opening;
			if (opening) track('home.palette_open', { trigger: 'shortcut' });
		}
	}
</script>

<svelte:window {onkeydown} />

<AppShell
	railOpen={store.railOpen}
	skipLabel={m.home_nav_skip()}
	spineLabel={m.home_nav_primary()}
	railLabel={m.home_nav_workspace()}
	onBackdropClick={() => (store.railOpen = false)}
>
	{#snippet spine()}
		<div class="hs-spine-group">
			<button
				type="button"
				class="hs-brand"
				aria-label={m.nav_home()}
				title={m.nav_home()}
				onclick={() => store.openHome()}
			>
				{#if store.streaming}
					<span class="hs-brand-halo" aria-hidden="true"></span>
				{/if}
				<Mascot agent="nomi" size={32} live mood={store.streaming ? 'thinking' : 'idle'} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				data-active="true"
				aria-current="page"
				aria-label={m.nav_home()}
				title={m.nav_home()}
				onclick={() => store.openHome()}
			>
				<Icon icon={House} size={16} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				aria-label={m.home_nav_crew_chats()}
				title={m.home_nav_crew_chats()}
				onclick={() => store.openCrewList()}
			>
				<Icon icon={MessageSquare} size={16} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				aria-label={m.home_nav_apps_build()}
				title={m.home_nav_apps_build()}
				onclick={() => store.openAppsList()}
			>
				<Icon icon={Layers} size={16} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				aria-label={m.nav_inbox()}
				title={m.nav_inbox()}
				onclick={() => store.openInbox()}
			>
				<Icon icon={Inbox} size={16} />
				{#if store.unreadCount > 0}
					<span class="hs-spine-badge" aria-label={`${store.unreadCount}`}>{store.unreadCount}</span>
				{/if}
			</button>
		</div>

		<div class="hs-spine-group">
			<button
				type="button"
				class="hs-spine-btn"
				aria-label={m.home_nav_search_shortcut()}
				title={m.home_nav_search_shortcut()}
				onclick={() => (store.searchOpen = true)}
			>
				<Icon icon={Search} size={16} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				aria-label={store.railOpen ? m.nav_collapse() : m.home_nav_expand_sidebar()}
				title={store.railOpen ? m.nav_collapse() : m.home_nav_expand_sidebar()}
				onclick={() => (store.railOpen = !store.railOpen)}
			>
				<Icon icon={PanelLeft} size={16} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				aria-label={store.theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				title={store.theme === 'dark' ? m.home_nav_theme_light() : m.home_nav_theme_dark()}
				onclick={() => store.toggleTheme()}
			>
				<Icon icon={store.theme === 'dark' ? Sun : Moon} size={16} />
			</button>

			<button
				type="button"
				class="hs-spine-btn"
				aria-label={m.nav_settings()}
				title={m.nav_settings()}
				onclick={() => store.openSettings()}
			>
				<Icon icon={Settings} size={16} />
			</button>

			<button
				type="button"
				class="hs-avatar"
				aria-label={store.person.plan ? `${store.person.name} · ${store.person.plan}` : store.person.name}
				title={store.person.plan ? `${store.person.name} · ${store.person.plan}` : store.person.name}
				onclick={() => store.openSettings('profile')}
			>
				{store.person.initials}
			</button>
		</div>
	{/snippet}

	{#snippet rail()}
		<div class="hs-rail-head">
			<div class="hs-mode-switch" role="tablist" aria-label={m.home_nav_workspace()}>
				<button type="button" role="tab" aria-selected="true" class="hs-mode-tab" data-active="true">
					<Icon icon={MessageSquare} size={13} />
					<span>{m.home_rail_crew()}</span>
				</button>
				<button type="button" role="tab" aria-selected="false" class="hs-mode-tab" onclick={() => store.openAppsList()}>
					<Icon icon={Layers} size={13} />
					<span>{m.home_rail_apps()}</span>
				</button>
			</div>
		</div>

		<div class="hs-search-row">
			<label class="hs-rail-search" data-nv-search-field>
				<Icon icon={Search} size={13} />
				<input bind:value={railQuery} type="search" placeholder={m.home_rail_search()} aria-label={m.home_rail_search()} />
			</label>
			<button type="button" class="hs-rail-plus" aria-label={m.nav_new_chat()} title={m.nav_new_chat()} onclick={() => store.focusComposer()}>
				<Icon icon={Plus} size={15} />
			</button>
		</div>

		<div class="hs-filter-tabs" role="tablist" aria-label={m.chats_filter_label()}>
			<button type="button" role="tab" aria-selected={crewFilter === 'all'} class="hs-filter-tab" onclick={() => (crewFilter = 'all')}>
				{m.home_rail_filter_all()}
			</button>
			<button type="button" role="tab" aria-selected={crewFilter === 'unread'} class="hs-filter-tab" onclick={() => (crewFilter = 'unread')}>
				<span>{m.home_rail_filter_unread()}</span>
				{#if store.workingThreadsCount > 0}
					<span class="hs-filter-count">{store.workingThreadsCount}</span>
				{/if}
			</button>
		</div>

		<div class="hs-rail-body" data-nv-scroll>
			{#if filteredThreads.length === 0}
				<div class="hs-rail-empty">
					{#if railQuery.trim()}
						<p class="hs-empty-title">{m.home_rail_no_match({ query: railQuery.trim() })}</p>
						<button type="button" class="hs-empty-link" onclick={() => (railQuery = '')}>{m.home_rail_clear_search()}</button>
					{:else if crewFilter === 'unread'}
						<p class="hs-empty-title">{m.home_rail_unread_empty_title()}</p>
						<p class="hs-empty-detail">{m.home_rail_unread_empty_body()}</p>
					{:else}
						<div class="hs-empty-art" aria-hidden="true">
							<span class="hs-empty-halo" data-nv-aura-halo></span>
							<span class="hs-empty-side hs-empty-start"><Mascot agent="koda" size={32} /></span>
							<span class="hs-empty-main"><span class="hs-empty-scale"><Mascot agent="nomi" size={96} /></span></span>
							<span class="hs-empty-side hs-empty-end"><Mascot agent="dana" size={32} /></span>
						</div>
						<p class="hs-empty-title">{m.home_rail_empty_title()}</p>
						<p class="hs-empty-detail">{m.home_rail_empty_body()}</p>
						<Button variant="secondary" size="sm" onclick={() => store.focusComposer()}>
							<Icon icon={Plus} size={14} />
							<span>{m.nav_new_chat()}</span>
						</Button>
					{/if}
				</div>
			{/if}

			{#if activeThreads.length > 0}
				<div class="hs-rail-section">
					<div class="hs-section-head">
						<span class="hs-section-label">{m.home_rail_needs_you()}</span>
						<span class="hs-section-count">{activeThreads.length}</span>
					</div>
					<div class="hs-section-list">
						{#each activeThreads as thread (thread.id)}
							<CrewRow
								title={thread.title}
								roleTag={thread.roleTag}
								preview={thread.preview}
								updated={thread.updated}
								agent={thread.agent}
								members={thread.members}
								working={thread.working}
								workingLabel={m.chats_working()}
								onclick={() => store.openChat(thread.href)}
							/>
						{/each}
					</div>
				</div>
			{/if}

			{#if roomThreads.length > 0}
				<div class="hs-rail-section">
					<span class="hs-section-label">{m.home_rail_rooms()}</span>
					<div class="hs-section-list">
						{#each roomThreads as thread (thread.id)}
							<CrewRow
								title={thread.title}
								roleTag={thread.roleTag}
								preview={thread.preview}
								updated={thread.updated}
								agent={thread.agent}
								members={thread.members}
								onclick={() => store.openChat(thread.href)}
							/>
						{/each}
					</div>
				</div>
			{/if}

			{#if crewThreads.length > 0}
				<div class="hs-rail-section">
					<span class="hs-section-label">{m.home_rail_direct()}</span>
					<div class="hs-section-list">
						{#each crewThreads as thread (thread.id)}
							<CrewRow
								title={thread.title}
								roleTag={thread.roleTag}
								preview={thread.preview}
								updated={thread.updated}
								agent={thread.agent}
								onclick={() => store.openChat(thread.href)}
							/>
						{/each}
					</div>
				</div>
			{/if}
		</div>

		{#if store.planCard}
			<div class="hs-rail-footer">
				<PlanCard
					plan={store.planCard.title}
					percent={Math.round(store.planCard.share * 100)}
					usageLabel={store.planCard.usage}
					resetDate={store.planCard.reset}
					manageLabel={m.home_plan_manage()}
					onclick={() => store.openSettings('plan')}
				/>
			</div>
		{/if}
	{/snippet}

	{#snippet bottomBar()}
		<MobileTabBar
			bind:active={mobileTab}
			ariaLabel={m.home_nav_mobile()}
			crewBadge={store.workingThreadsCount}
			inboxBadge={store.unreadCount}
			labels={{
				home: m.nav_home(),
				crew: m.home_rail_crew(),
				apps: m.home_rail_apps(),
				inbox: m.nav_inbox(),
				settings: m.nav_settings(),
			}}
			onselect={selectMobileTab}
		/>
	{/snippet}

	{@render children()}
</AppShell>

<CommandPalette
	bind:open={store.searchOpen}
	bind:query={searchQuery}
	items={paletteItems}
	filterLocally={false}
	dialogLabel={m.home_search_dialog()}
	inputLabel={m.search_field()}
	placeholder={m.search_field()}
	closeLabel={m.home_search_close()}
	loading={store.searching}
	loadingLabel={m.search_searching()}
	error={store.searchFailed ? m.search_failed() : null}
	retryLabel={m.home_retry()}
	emptyLabel={searchQuery.trim() ? m.search_empty({ query: searchQuery.trim() }) : m.home_rail_empty_title()}
	onquery={(value) => store.lookUp(value)}
	onretry={() => store.lookUp(searchQuery)}
	onselect={selectPaletteItem}
/>

<style>
	.hs-spine-group {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 6px;
	}

	.hs-brand {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 38px;
		height: 38px;
		margin-bottom: 6px;
		border: 0;
		border-radius: 10px;
		background: transparent;
		cursor: pointer;
	}

	.hs-brand-halo {
		position: absolute;
		inset: -4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		filter: blur(8px);
	}

	.hs-spine-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		border: 1px solid transparent;
		border-radius: 10px;
		background: transparent;
		color: var(--nv-text-2);
		cursor: pointer;
		transition: background var(--nv-dur-fast) ease, color var(--nv-dur-fast) ease;
	}

	@media (hover: hover) {
		.hs-spine-btn:hover {
			background: var(--nv-surface-hover);
			color: var(--nv-text);
		}
	}

	.hs-spine-btn[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		box-shadow: var(--nv-specular);
	}

	.hs-spine-badge {
		position: absolute;
		top: 2px;
		right: 2px;
		min-width: 15px;
		height: 15px;
		padding: 0 4px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent);
		color: var(--nv-accent-ink);
		font-size: 9.5px;
		font-weight: 700;
		line-height: 15px;
		text-align: center;
		font-variant-numeric: tabular-nums;
	}

	.hs-avatar {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 30px;
		height: 30px;
		margin-top: 4px;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-pill);
		background: var(--nv-surface);
		color: var(--nv-text);
		font-size: 11px;
		font-weight: 600;
		cursor: pointer;
	}

	.hs-rail-head {
		padding: 4px 10px 8px;
	}

	.hs-mode-switch {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 3px;
		padding: 3px;
		border-radius: 10px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
	}

	.hs-mode-tab {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		height: 28px;
		border: 1px solid transparent;
		border-radius: 7px;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.hs-mode-tab[data-active='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		font-weight: 600;
		box-shadow: var(--nv-specular);
	}

	.hs-search-row {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 0 10px 8px;
	}

	.hs-rail-search {
		display: flex;
		flex: 1;
		min-width: 0;
		align-items: center;
		gap: 7px;
		height: 32px;
		padding-inline: 9px;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-bg);
		color: var(--nv-text-3);
	}

	.hs-rail-search input {
		width: 100%;
		min-width: 0;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font-size: 12.5px;
	}

	.hs-rail-search input::placeholder {
		color: var(--nv-text-3);
	}

	.hs-rail-plus {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		border-radius: 9px;
		border: 1px solid var(--nv-border);
		background: var(--nv-surface);
		color: var(--nv-text-2);
		cursor: pointer;
	}

	@media (hover: hover) {
		.hs-rail-plus:hover {
			border-color: var(--nv-border-strong);
			color: var(--nv-text);
		}
	}

	.hs-filter-tabs {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 0 10px 8px;
	}

	.hs-filter-tab {
		display: inline-flex;
		align-items: center;
		gap: 5px;
		height: 26px;
		padding-inline: 9px;
		border: 1px solid transparent;
		border-radius: 7px;
		background: transparent;
		color: var(--nv-text-3);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
	}

	.hs-filter-tab[aria-selected='true'] {
		background: var(--nv-surface);
		border-color: var(--nv-border);
		color: var(--nv-text);
		font-weight: 600;
	}

	.hs-filter-count {
		padding: 0 5px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 10.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.hs-rail-body {
		display: flex;
		min-height: 0;
		flex: 1;
		flex-direction: column;
		gap: 14px;
		overflow-y: auto;
		padding: 4px 10px 12px;
	}

	.hs-rail-section {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.hs-section-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-inline: 8px;
	}

	.hs-section-label {
		padding-inline: 8px;
		font-size: 11px;
		font-weight: 600;
		color: var(--nv-text-3);
	}

	.hs-section-head .hs-section-label {
		padding-inline: 0;
	}

	.hs-section-count {
		padding: 0 6px;
		border-radius: var(--nv-r-pill);
		background: var(--nv-accent-soft);
		color: var(--nv-accent-text);
		font-size: 10.5px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.hs-section-list {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.hs-rail-empty {
		display: flex;
		flex: 1;
		margin-block: auto;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 24px 12px;
		text-align: center;
	}

	.hs-empty-art {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 112px;
		height: 58px;
		margin-bottom: 4px;
	}

	.hs-empty-halo {
		position: absolute;
		inset: 4px;
		border-radius: var(--nv-r-pill);
		opacity: 0.5;
	}

	.hs-empty-main {
		position: relative;
		z-index: 2;
		display: inline-flex;
		width: 52px;
		height: 52px;
		align-items: center;
		justify-content: center;
	}

	.hs-empty-scale {
		display: inline-flex;
		transform: scale(0.54);
	}

	.hs-empty-side {
		position: relative;
		z-index: 1;
		opacity: 0.9;
	}

	.hs-empty-start {
		transform: translateX(8px) rotate(-8deg);
	}

	.hs-empty-end {
		transform: translateX(-8px) rotate(8deg);
	}

	.hs-empty-title {
		margin: 0;
		font-size: 13px;
		font-weight: 600;
		color: var(--nv-text);
	}

	.hs-empty-detail {
		margin: 0 0 4px;
		font-size: 12px;
		line-height: 1.45;
		color: var(--nv-text-3);
	}

	.hs-empty-link {
		border: 0;
		background: transparent;
		color: var(--nv-accent-text);
		font-size: 12px;
		font-weight: 600;
		cursor: pointer;
	}

	.hs-rail-footer {
		padding: 8px 10px 4px;
	}
</style>
