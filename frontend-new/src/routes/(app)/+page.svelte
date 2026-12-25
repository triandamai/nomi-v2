<script lang="ts">
	import { untrack } from 'svelte';
	import { browser } from '$app/environment';
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import type { Theme } from '$lib/theme';
	import { getThemeContext } from '$lib/themeContext';
	import ChatWorkspaceShell from './ChatWorkspaceShell.svelte';
	import HomeMain from './HomeMain.svelte';
	import { MemberStore, type MemberData, type ThemeMode } from './memberStore.svelte';
	import type { HomeStream } from './+page.server';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const themeCtx = getThemeContext();

	const resolve = (theme: Theme): ThemeMode =>
		theme === 'light' || theme === 'dark' ? theme : browser && matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';

	let streamed = $state<HomeStream>({ plans: false, projects: [], models: { groups: [], current: null }, showcase: { items: [], failed: false } });
	let streamLoading = $state(true);
	let drawerOpen = $state(false);

	const member = (from: typeof data, extra: HomeStream, loading: boolean): MemberData => ({
		person: from.person,
		usage: from.usage ? { plan: from.usage.card.plan, used: from.usage.card.used, ...from.usage.meter } : null,
		theme: resolve(themeCtx?.theme ?? from.theme),
		unread: from.unread,
		workspaces: from.workspaces,
		projectsWorkspace: from.projectsWorkspace,
		threads: from.threads,
		projects: extra.projects,
		plans: extra.plans,
		models: extra.models,
		showcase: extra.showcase,
		crew: from.crew.rows,
		chat: from.chat,
		streamLoading: loading,
	});

	const store = new MemberStore(untrack(() => member(data, streamed, streamLoading)));
	if (untrack(() => page.state.search)) store.searchOpen = true;
	const baseToggle = store.toggleTheme.bind(store);
	store.toggleTheme = () => {
		const next: ThemeMode = store.theme === 'dark' ? 'light' : 'dark';
		if (themeCtx) {
			store.theme = next;
			void themeCtx.changeTheme(next);
		} else {
			baseToggle();
		}
	};

	$effect(() => {
		if (themeCtx) store.theme = resolve(themeCtx.theme);
	});

	$effect(() => {
		let cancelled = false;
		streamLoading = true;
		void data.ready.then((resolved) => {
			if (!cancelled) {
				streamed = resolved;
				streamLoading = false;
			}
		});
		return () => {
			cancelled = true;
		};
	});

	$effect(() => {
		const next = member(data, streamed, streamLoading);
		untrack(() => store.sync(next));
	});

	$effect(() => {
		if (page.state.search) untrack(() => (store.searchOpen = true));
	});
</script>

<svelte:head><title>{m.app_name()}</title></svelte:head>

<ChatWorkspaceShell
	theme={data.theme}
	personName={data.person.name}
	recents={data.recents}
	unread={data.unread}
	usage={data.usage}
	crew={data.crew.rows}
	streaming={store.streaming}
	bind:searchOpen={store.searchOpen}
	bind:drawerOpen
	onNewChat={() => store.focusComposer()}
>
	<HomeMain {store} unread={data.unread} prompt={data.prompt} onOpenDrawer={() => (drawerOpen = true)} />
</ChatWorkspaceShell>
