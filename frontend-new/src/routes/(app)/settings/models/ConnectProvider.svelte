<script lang="ts">
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import type { ProviderDefinition } from '$lib/adapters/api';
	import { catalogSections, isLocal } from '$lib/settings/models';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Checkbox from '$lib/ui/primitives/Checkbox.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Face from '$lib/ui/blocks/Face.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';

	type Props = { open: boolean; catalog: ProviderDefinition[]; connectedIds: string[]; wanted?: string | null; onclose: (added: boolean) => void };
	let { open, catalog, connectedIds, wanted, onclose }: Props = $props();

	const PATH = '/settings/models';
	const id = $props.id();
	let query = $state('');
	let picked = $derived(catalog.find((provider) => provider.id === wanted));
	let secret = $derived(picked?.auth_type === 'custom_endpoint' ? (picked.default_base_url ?? '') : '');
	let busy = $state(false);
	let failed = $state<string>();
	let made = $state<{ id: string; label: string; models: { id: string; label: string }[] }>();
	let shown = $state<string[]>([]);
	const addressed = $derived(picked?.auth_type === 'custom_endpoint');
	const local = $derived(addressed && isLocal(secret || picked?.default_base_url || null));
	const sections = $derived(catalogSections(catalog, connectedIds, query));

	function pick(provider: ProviderDefinition | undefined) {
		failed = undefined;
		picked = provider;
	}

	async function finish(added: boolean) {
		if (made && !added) await settingsAction(PATH, 'disconnect', { id: made.id });
		if (made && added) toasts.show({ kind: 'success', title: m.models_added({ name: made.label }) });
		made = undefined;
		shown = [];
		query = '';
		failed = undefined;
		picked = undefined;
		onclose(added);
	}

	async function act() {
		if (!picked || busy) return;
		busy = true;
		failed = undefined;
		if (made) {
			const answer = shown.length ? await settingsAction(PATH, 'showModels', { connection_id: made.id, models: JSON.stringify(shown) }) : null;
			busy = false;
			if (answer && !answer.ok) return void (failed = answer.problem?.message);
			return void finish(true);
		}
		const answer = await settingsAction(PATH, 'connect', { provider_id: picked.id, ...(addressed ? { base_url: secret } : { api_key: secret }) });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		const connection = answer.data.connection as { id: string; label: string };
		const offered = (answer.data.models as { id: string; label: string | null }[]) ?? [];
		made = { ...connection, models: offered.map((model) => ({ id: model.id, label: model.label ?? model.id })) };
	}
</script>

<Dialog {open} title={picked ? m.models_connect_title({ name: picked.name }) : m.models_connect()} size={picked ? 'sm' : 'md'} onclose={() => !busy && void finish(false)}>
	{#if !picked}
		<div class="cp">
			<Input type="search" placeholder={m.models_search()} bind:value={query} />
			{#each sections as section (section.label)}
				<SettingsGroup title={section.label}>
					{#each section.providers as provider (provider.id)}
						<SettingRow title={provider.name} hint={connectedIds.includes(provider.id) ? m.models_connected() : undefined} onclick={() => pick(provider)}>
							{#snippet media()}<Face name={provider.name} size={28} square />{/snippet}
						</SettingRow>
					{/each}
				</SettingsGroup>
			{:else}
				<p>{m.models_search_none()}</p>
			{/each}
		</div>
	{:else if picked.auth_type === 'oauth'}
		<p>{m.models_oauth({ name: picked.name })}</p>
	{:else}
		<form
			{id}
			class="cp"
			onsubmit={(event) => {
				event.preventDefault();
				void act();
			}}
		>
			{#if made}
				<p>{made.models.length === 1 ? m.models_key_works_one() : m.models_key_works({ count: made.models.length })}</p>
				{#if made.models.length}
					<fieldset>
						<legend>{m.models_show_in_picker()}</legend>
						{#each made.models as model (model.id)}
							<Checkbox label={model.label} checked={shown.includes(model.id)} onchange={(on) => (shown = on ? [...shown, model.id] : shown.filter((one) => one !== model.id))} />
						{/each}
					</fieldset>
				{/if}
				{#if failed}<p class="cp-failed" role="alert">{failed}</p>{/if}
			{:else}
				<Input
					label={addressed ? m.models_address() : m.models_api_key()}
					type={addressed ? 'text' : 'password'}
					inputmode={addressed ? 'url' : undefined}
					autocomplete="off"
					placeholder={addressed ? 'https://…/v1' : m.models_api_key_placeholder()}
					bind:value={secret}
					error={failed}
					helper={local ? m.models_foot_local() : m.models_foot_key()}
				/>
				{#if !addressed && picked.doc_url}<a href={picked.doc_url} target="_blank" rel="noopener noreferrer">{m.models_get_key()}</a>{/if}
			{/if}
		</form>
	{/if}
	{#snippet footer()}
		{#if picked && !made}<Button disabled={busy} onclick={() => pick(undefined)}>{m.phone_models_back()}</Button>{:else}<Button disabled={busy} onclick={() => void finish(false)}>{m.action_cancel()}</Button>{/if}
		{#if picked && picked.auth_type !== 'oauth'}
			<Button variant="primary" type="submit" form={id} loading={busy} disabled={!made && !secret.trim()}>{!made ? m.models_check() : shown.length === 0 ? m.models_done() : shown.length === 1 ? m.models_add_one() : m.models_add({ count: shown.length })}</Button>
		{/if}
	{/snippet}
</Dialog>

<style>
	.cp {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	fieldset {
		display: flex;
		margin: 0;
		flex-direction: column;
		padding: 0;
		border: 0;
	}

	legend,
	p {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--nv-text-2);
	}

	legend {
		padding: 0 0 8px;
		color: var(--nv-text-3);
	}

	.cp-failed {
		color: var(--nv-danger);
	}

	a {
		align-self: flex-start;
		font-size: 13px;
		color: var(--nv-text-2);
		text-underline-offset: 3px;
	}
</style>
