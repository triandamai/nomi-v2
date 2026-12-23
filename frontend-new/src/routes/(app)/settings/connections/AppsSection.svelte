<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { invalidate, refreshInBackground } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { appIcon, notBuiltIn, type BrowsedApp, type MyApp } from '$lib/settings/apps';
	import type { AppPage } from '$lib/server/connections';
	import { m } from '$lib/paraglide/messages';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';

	type Props = { mine: MyApp[]; first: AppPage; inUse: Snippet; hasConnected: boolean; builtIn: Snippet<[string]>; hasBuiltIn: (query: string) => boolean };

	let { mine, first, inUse, hasConnected, builtIn, hasBuiltIn }: Props = $props();

	const PATH = '/settings/connections';
	const WAIT_MS = 250;
	const CHECK_MS = 3_000;

	let query = $state('');
	let category = $state('');
	let found = $state.raw<AppPage | null>(null);
	let asked = 0;
	let looking = $state(false);
	let busy = $state('');
	let leaving = $state<MyApp | null>(null);
	let failed = $state<string>();
	let timer: ReturnType<typeof setTimeout>;

	const shown = $derived(found ?? first);
	const taken = $derived(new Set(mine.map((one) => one.app)));
	const apps = $derived(notBuiltIn(shown.apps).filter((app) => !taken.has(app.slug)));
	const waiting = $derived(mine.some((one) => one.status === 'pending'));
	const categories = $derived([{ value: '', label: m.apps_all() }, ...first.categories.map((one) => ({ value: one.slug, label: one.name }))]);
	const said = (one: MyApp) => (one.status === 'pending' ? m.apps_waiting() : one.status === 'attention' ? m.apps_attention() : undefined);

	async function look(offset = 0) {
		const turn = ++asked;
		if (!offset && !query.trim() && !category) return void (found = null);
		looking = true;
		const response = await fetch(`${PATH}/apps?${new URLSearchParams({ q: query.trim(), category, offset: String(offset) })}`).catch(() => null);
		if (turn !== asked) return;
		looking = false;
		if (!response?.ok) return void toasts.show({ kind: 'error', title: m.action_failed() });
		const page = (await response.json()) as AppPage;
		found = offset ? { ...page, apps: [...shown.apps, ...page.apps] } : page;
	}

	function soon() {
		clearTimeout(timer);
		timer = setTimeout(() => void look(), WAIT_MS);
	}

	async function connect(slug: string, name: string) {
		const tab = window.open('', '_blank');
		if (!tab) return void toasts.show({ kind: 'error', title: m.apps_popup_blocked() });
		tab.opener = null;
		busy = slug;
		const answer = await settingsAction(PATH, 'appConnect', { app: slug });
		busy = '';
		if (!answer.ok) {
			tab.close();
			return void toasts.show({ kind: 'error', title: m.apps_open_failed({ name }) });
		}
		tab.location.replace(String(answer.data.url));
		await invalidate('app:connections');
	}

	async function disconnect() {
		if (!leaving) return;
		busy = leaving.id;
		const answer = await settingsAction(PATH, 'appDisconnect', { id: leaving.id });
		busy = '';
		if (!answer.ok) return void (failed = answer.problem?.message);
		toasts.show({ kind: 'success', title: m.connections_disconnected({ name: leaving.app_name }) });
		leaving = null;
		await invalidate('app:connections');
	}

	$effect(() => {
		if (!waiting) return;
		const check = setInterval(() => document.visibilityState === 'visible' && void refreshInBackground('app:connections'), CHECK_MS);
		return () => clearInterval(check);
	});

	onMount(() => () => clearTimeout(timer));
</script>

{#snippet logo(slug: string)}
	<span class="as-logo"><img src={appIcon(slug)} alt="" loading="lazy" onerror={(event) => ((event.currentTarget as HTMLImageElement).hidden = true)} /></span>
{/snippet}

{#if hasConnected || mine.length}
	<SettingsGroup title={m.apps_yours()} note={mine.length ? m.apps_note() : undefined}>
		{@render inUse()}
		{#each mine as one (one.id)}
			<SettingRow title={one.app_name} hint={said(one)}>
				{#snippet media()}{@render logo(one.app)}{/snippet}
				{#snippet control()}
					{#if one.status !== 'active'}<Button size="sm" variant="ghost" loading={busy === one.app} onclick={() => void connect(one.app, one.app_name)}>{m.apps_again()}</Button>{/if}
					<Button size="sm" onclick={() => ((failed = undefined), (leaving = one))}>{one.status === 'pending' ? m.action_cancel() : m.general_disconnect()}</Button>
				{/snippet}
			</SettingRow>
		{/each}
	</SettingsGroup>
{/if}

<div class="as-find">
	{#if first.set_up}
		<div class="as-tools" role="search">
			<Input type="search" placeholder={m.apps_search()} bind:value={query} oninput={soon} />
			<Select ariaLabel={m.apps_all()} options={categories} bind:value={category} onchange={() => void look()} />
		</div>
	{/if}
	<div aria-busy={looking}>
		<SettingsGroup title={query.trim() || category ? undefined : m.apps_find()}>
			{#if !category}{@render builtIn(query)}{/if}
			{#each apps as app (app.slug)}
				<SettingRow title={app.name} hint={app.description}>
					{#snippet media()}{@render logo(app.slug)}{/snippet}
					{#snippet control()}
						{#if app.connectable}<Button size="sm" loading={busy === app.slug} ariaLabel={m.apps_connect_named({ name: app.name })} onclick={() => void connect(app.slug, app.name)}>{m.general_connect()}</Button>{:else}<span class="as-quiet">{m.apps_soon()}</span>{/if}
					{/snippet}
				</SettingRow>
			{/each}
			{#if !apps.length && (category || !hasBuiltIn(query))}<p class="as-none">{m.apps_none()}</p>{/if}
		</SettingsGroup>
	</div>
	{#if shown.apps.length < shown.total}<div class="as-more"><Button size="sm" loading={looking} onclick={() => void look(shown.apps.length)}>{m.apps_more()}</Button></div>{/if}
</div>

<ConfirmDialog
	open={leaving !== null}
	title={m.phone_models_disconnect({ name: leaving?.app_name ?? '' })}
	body={m.apps_leave_body({ name: leaving?.app_name ?? '' })}
	confirm={m.general_disconnect()}
	danger
	busy={busy !== ''}
	error={failed}
	onconfirm={disconnect}
	onclose={() => (leaving = null)}
/>

<style>
	.as-find {
		display: flex;
		flex-direction: column;
		gap: 24px;
	}

	.as-tools {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 168px;
		gap: 8px;
	}

	.as-logo {
		display: inline-flex;
		width: 32px;
		height: 32px;
		flex-shrink: 0;
		align-items: center;
		justify-content: center;
		border: 1px solid var(--nv-border-strong);
		border-radius: var(--nv-r-sm);
		background: #fff;
	}

	img {
		width: 20px;
		height: 20px;
		object-fit: contain;
	}

	.as-quiet {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.as-none {
		margin: 0;
		padding: 24px 16px;
		text-align: center;
		font-size: 13.5px;
		color: var(--nv-text-2);
	}

	.as-more {
		display: flex;
		justify-content: center;
	}

	[aria-busy='true'] {
		opacity: 0.6;
	}
</style>
