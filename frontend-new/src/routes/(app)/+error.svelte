<script lang="ts">
	import { page } from '$app/state';
	import { m } from '$lib/paraglide/messages';
	import ShellError from './ShellError.svelte';
	import { invalidateAll } from '$app/navigation';
	import { phoneView } from '$lib/phone.svelte';
	import PhoneBackBar from '$lib/ds/chrome/PhoneBackBar.svelte';
	import LargeTitle from '$lib/ds/chrome/LargeTitle.svelte';
	import PhoneLoadError from '$lib/ds/settings/PhoneLoadError.svelte';

	const missingChat = $derived(page.status === 404 && page.route.id === '/(app)/chat/[id]');
	// A workspace the person isn't in (or that isn't there) says so, and leads back to Workspaces.
	const missingWorkspace = $derived(page.status === 404 && page.route.id === '/(app)/settings/workspaces/[id]');
	// A project that isn't there (or not theirs) says so, and leads back to Projects.
	const missingProject = $derived(page.status === 404 && page.route.id === '/(app)/projects/[id]');

	// On a phone, a settings page that couldn't load (Flow / Mobile — You & Settings, step 23) keeps
	// its back bar to You and its title, says what happened, and offers Try again.
	const guess = () => (page.data as { phone?: boolean }).phone ?? false;
	const phone = phoneView(guess());
	const SETTINGS: Record<string, () => string> = {
		'/(app)/settings/general': m.settings_general,
		'/(app)/settings/preferences': m.settings_preferences,
		'/(app)/settings/notifications': m.settings_notifications,
		'/(app)/settings/profile': m.settings_profile,
		'/(app)/settings/plan': m.settings_plan,
		'/(app)/settings/crew': m.settings_crew,
		'/(app)/settings/models': m.settings_models,
		'/(app)/settings/memory': m.settings_memory,
		'/(app)/settings/skills': m.skill_title,
		'/(app)/settings/gen-ui': m.settings_gen_ui,
		'/(app)/settings/workspaces': m.settings_workspaces,
		'/(app)/settings/workspaces/[id]': m.settings_workspaces,
		'/(app)/settings/connections': m.settings_connections,
		'/(app)/settings/help': m.account_help,
		'/(app)/settings/legal': m.settings_legal,
	};
	const settingsTitle = $derived(page.status !== 404 ? SETTINGS[page.route.id ?? '']?.() : undefined);
	let retrying = $state(false);
	async function retry() {
		retrying = true;
		await invalidateAll();
		retrying = false;
	}
</script>

<svelte:head><title>{missingChat ? m.chat_missing_title() : missingWorkspace ? m.workspace_missing_title() : missingProject ? m.workspace_project_missing_title() : page.status === 404 ? m.error_404_title() : m.error_500_title()} · {m.app_name()}</title></svelte:head>

{#if phone.current && settingsTitle}
	<div class="-mx-4 -mt-6 flex flex-col">
		<PhoneBackBar label={m.nav_settings()} href="/settings" />
		<LargeTitle title={settingsTitle} />
		<PhoneLoadError title={page.error?.message || m.error_title()} body={m.phone_error_body({ status: page.status })} retry={m.error_retry()} busy={retrying} onretry={retry} />
	</div>
{:else if missingChat}
	<ShellError title={m.chat_missing_title()} body={m.chat_missing_body()} back={{ label: m.nav_home(), href: '/' }} />
{:else if missingProject}
	<ShellError title={m.workspace_project_missing_title()} body={m.workspace_project_missing()} back={{ label: m.nav_projects(), href: '/projects' }} />
{:else if missingWorkspace}
	<ShellError title={m.workspace_missing_title()} body={m.workspace_not_found()} back={{ label: m.settings_workspaces(), href: '/settings/workspaces' }} />
{:else if page.status === 404}
	<ShellError title={m.error_404_title()} body={m.error_404_text()} back={{ label: m.nav_home(), href: '/' }} />
{:else}
	<ShellError title={m.error_500_title()} body={m.error_500_text()} back={{ label: m.nav_home(), href: '/' }} retry />
{/if}
