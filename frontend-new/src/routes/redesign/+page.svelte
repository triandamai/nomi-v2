<script lang="ts">
	import { page } from '$app/state';
	import './redesign.css';
	import { NomiRedesignStore, type AppTool, type ThemeMode } from './store.svelte';
	import AppShellV4 from './components/AppShellV4.svelte';
	import HomeView from './views/HomeView.svelte';
	import CrewListView from './views/CrewListView.svelte';
	import ChatViewV4 from './views/ChatViewV4.svelte';
	import BuildWorkspaceView from './views/BuildWorkspaceView.svelte';
	import AppsListView from './views/AppsListView.svelte';
	import InboxView from './views/InboxView.svelte';
	import SettingsView from './views/SettingsView.svelte';
	import AuthFlowView from './views/AuthFlowView.svelte';
	import OnboardingView from './views/OnboardingView.svelte';

	const store = new NomiRedesignStore();

	const initialView = page.url.searchParams.get('view');
	const initialTheme = page.url.searchParams.get('theme');
	const initialTool = page.url.searchParams.get('tool') as AppTool | null;
	const initialPane = page.url.searchParams.get('pane');

	if (initialTheme === 'light' || initialTheme === 'dark') {
		store.theme = initialTheme as ThemeMode;
	}
	if (initialPane === 'preview' || initialPane === 'stage') store.mobileBuildPane = 'stage';
	else if (initialPane === 'chat') store.mobileBuildPane = 'chat';

	if (initialView === 'crew') store.openCrewList();
	else if (initialView === 'chat') store.openChat('crew-koda');
	else if (initialView === 'build') store.openApp('app-warung', initialTool ?? 'preview');
	else if (initialView === 'apps') store.openAppsList();
	else if (initialView === 'inbox') store.openInbox();
	else if (initialView === 'settings') store.openSettings();
	else if (initialView === 'auth') store.openAuth();
	else if (initialView === 'onboarding') store.openOnboarding();
</script>

<svelte:head>
	<title>Nomi</title>
	<meta name="robots" content="noindex, nofollow" />
</svelte:head>

<div data-nv-root data-theme={store.theme}>
	{#if store.mode !== 'app' && store.agentPage === 'auth'}
		<AuthFlowView {store} />
	{:else if store.mode !== 'app' && store.agentPage === 'onboarding'}
		<OnboardingView {store} />
	{:else}
		<AppShellV4 {store}>
			{#if store.mode === 'app'}
				<BuildWorkspaceView {store} />
			{:else if store.agentPage === 'home'}
				<HomeView {store} />
			{:else if store.agentPage === 'crew'}
				<CrewListView {store} />
			{:else if store.agentPage === 'chat'}
				<ChatViewV4 {store} />
			{:else if store.agentPage === 'apps'}
				<AppsListView {store} />
			{:else if store.agentPage === 'inbox'}
				<InboxView {store} />
			{:else}
				<SettingsView {store} />
			{/if}
		</AppShellV4>
	{/if}
</div>
