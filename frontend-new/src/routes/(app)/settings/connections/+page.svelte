<script lang="ts">
	import { onMount, type Component } from 'svelte';
	import { Dumbbell, Mail, type LucideProps } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { invalidate, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { GOOGLE_SERVICES, appsToAdd, connectedApps, serviceName, type AppId, type ConnectedApp } from '$lib/settings/connections';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import GithubMark from '$lib/ds/foundations/GithubMark.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import { builtInMatches } from '$lib/settings/apps';
	import AppsSection from './AppsSection.svelte';
	import DesignToolsMcpSection from './DesignToolsMcpSection.svelte';

	let { data, form } = $props();

	const PATH = '/settings/connections';
	const ORDER: AppId[] = ['google', 'github', 'hevy'];
	const ICONS: Record<AppId, Component<LucideProps>> = { google: Mail, github: GithubMark, hevy: Dumbbell };
	const NAMES: Record<AppId, () => string> = { google: m.connections_name_google, github: m.connections_name_github, hevy: m.connections_name_hevy };
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const listed = new Intl.ListFormat(getLocale(), { type: 'conjunction' });

	const connected = $derived(connectedApps(data.overview, data.github));
	const toAdd = $derived(appsToAdd(data.overview, data.github));

	const connectedApp = (id: AppId) => connected.find((app) => app.id === id);
	const offered = (query: string) => ORDER.flatMap((id) => toAdd.filter((app) => app.id === id && builtInMatches(id, NAMES[id](), query)));

	let adding = $state<AppId | null>(null);
	let leaving = $state<ConnectedApp | null>(null);
	let services = $state<string[]>([...GOOGLE_SERVICES]);
	let secret = $state('');
	let busy = $state(false);
	let failed = $state<string>();

	function add(app: AppId) {
		failed = undefined;
		secret = '';
		services = data.overview?.google.services.length ? [...data.overview.google.services] : [...GOOGLE_SERVICES];
		adding = app;
	}

	async function connect(app: 'github' | 'hevy') {
		busy = true;
		const answer = await settingsAction(PATH, app === 'github' ? 'githubToken' : 'hevy', app === 'github' ? { token: secret } : { api_key: secret });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		adding = null;
		toasts.show({ kind: 'success', title: m.connections_now_connected({ name: NAMES[app]() }) });
		await invalidate('app:connections');
	}

	async function disconnect() {
		if (!leaving) return;
		const app = leaving.id;
		busy = true;
		const answer = await settingsAction(PATH, 'disconnect', { app });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		leaving = null;
		toasts.show({ kind: 'success', title: m.connections_disconnected({ name: NAMES[app]() }) });
		await invalidate('app:connections');
	}

	onMount(() => {
		if (form?.message && form.app !== 'mcp') toasts.show({ kind: 'error', title: form.message });
		const params = settingsPage.url.searchParams;
		const came = params.get('connected');
		const error = params.get('error');
		if (!came && !error) return;
		if (came === 'mcp') toasts.show({ kind: 'success', title: m.connections_tool_connected() });
		else if (came && came in NAMES) toasts.show({ kind: 'success', title: m.connections_now_connected({ name: NAMES[came as AppId]() }) });
		if (error) toasts.show({ kind: 'error', title: error === 'declined' ? m.connections_declined() : m.connections_failed() });
		void goto(PATH, { replaceState: true, noScroll: true, keepFocus: true });
	});
</script>

<svelte:head><title>{m.settings_connections()} · {m.app_name()}</title></svelte:head>

<SettingsScreen title={m.settings_connections()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
	<AppsSection mine={data.myApps} first={data.apps} hasConnected={connected.length > 0} hasBuiltIn={(query) => offered(query).length > 0}>
		{#snippet inUse()}
			{#each ORDER as id (id)}
				{@const on = connectedApp(id)}
				{#if on}
					<SettingRow title={NAMES[id]()} hint="{on.account} · {on.caption}">
						{#snippet media()}<span class="co-mark"><Icon icon={ICONS[id]} size={18} /></span>{/snippet}
						{#snippet control()}
							{#if id === 'google'}<Button size="sm" variant="ghost" onclick={() => add('google')}>{m.connections_change_access()}</Button>{/if}
							<Button size="sm" onclick={() => ((failed = undefined), (leaving = on))}>{m.general_disconnect()}</Button>
						{/snippet}
					</SettingRow>
				{/if}
			{/each}
		{/snippet}
		{#snippet builtIn(query: string)}
			{#each offered(query) as off (off.id)}
				<SettingRow title={NAMES[off.id]()} hint={off.caption}>
					{#snippet media()}<span class="co-mark"><Icon icon={ICONS[off.id]} size={18} /></span>{/snippet}
					{#snippet control()}
						{#if off.available}<Button size="sm" ariaLabel={m.connections_add({ name: NAMES[off.id]() })} onclick={() => add(off.id)}>{m.general_connect()}</Button>{:else}<span class="co-quiet">{m.connections_not_set_up()}</span>{/if}
					{/snippet}
				</SettingRow>
			{/each}
		{/snippet}
	</AppsSection>

	<DesignToolsMcpSection servers={data.mcpServers} recommended={data.mcpRecommended} callable={data.mcpCallable} initialError={form?.app === 'mcp' ? form.message : null} />
</SettingsScreen>

<Dialog open={adding === 'google'} title={m.connections_google_title()} subtitle={m.connections_google_body()} size="sm" onclose={() => (adding = null)}>
	<form id="google-form" class="co-form" method="POST" action="{PATH}?/google">
		<input type="hidden" name="resume" value={data.resume ?? ''} />
		{#each GOOGLE_SERVICES as service (service)}
			<Checkbox name="service" value={service} label={serviceName(service)} checked={services.includes(service)} onchange={(on) => (services = on ? [...services, service] : services.filter((one) => one !== service))} />
		{/each}
	</form>
	{#snippet footer()}
		<Button onclick={() => (adding = null)}>{m.action_cancel()}</Button>
		<Button variant="primary" type="submit" form="google-form" disabled={!services.length}>{m.connections_google_go()}</Button>
	{/snippet}
</Dialog>

<Dialog open={adding === 'github' || adding === 'hevy'} title={adding === 'hevy' ? m.connections_hevy_title() : m.connections_github_title()} subtitle={adding === 'hevy' ? m.connections_hevy_body() : m.connections_github_body()} size="sm" onclose={() => (adding = null)}>
	<div class="co-form">
		{#if adding === 'github' && data.github?.oauth}
			<form method="POST" action="{PATH}?/github">
				<input type="hidden" name="resume" value={data.resume ?? ''} />
				<Button variant="primary" width="full" type="submit"><Icon icon={GithubMark} size={16} />{m.connections_github_go()}</Button>
			</form>
			<span class="co-or">{m.connections_or()}</span>
		{/if}
		<form
			id="key-form"
			onsubmit={(event) => {
				event.preventDefault();
				if (adding === 'github' || adding === 'hevy') void connect(adding);
			}}
		>
			<Input label={adding === 'hevy' ? m.connections_hevy_key_label() : m.connections_github_token_label()} type="password" autocomplete="off" bind:value={secret} error={failed} />
		</form>
	</div>
	{#snippet footer()}
		<Button onclick={() => (adding = null)}>{m.action_cancel()}</Button>
		<Button variant={adding === 'github' && data.github?.oauth ? 'secondary' : 'primary'} type="submit" form="key-form" loading={busy} disabled={!secret.trim()}>{adding === 'hevy' ? m.connections_check_connect() : m.connections_github_token_go()}</Button>
	{/snippet}
</Dialog>

<ConfirmDialog
	open={leaving !== null}
	title={m.phone_models_disconnect({ name: leaving ? NAMES[leaving.id]() : '' })}
	body={leaving ? m.connections_leave_body({ name: leaving.usedBy.map((one) => one.name).join(', '), things: listed.format(leaving.can) }) : undefined}
	confirm={m.general_disconnect()}
	danger
	{busy}
	error={failed}
	onconfirm={disconnect}
	onclose={() => (leaving = null)}
/>

<style>
	.co-mark {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		color: var(--nv-text-2);
	}

	.co-quiet,
	.co-or {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.co-or {
		text-align: center;
	}

	.co-form {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
</style>
