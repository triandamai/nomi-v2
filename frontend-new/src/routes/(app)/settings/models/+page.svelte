<script lang="ts">
	import { goto } from '$app/navigation';
	import { invalidate, settingsPage } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { formatTokens } from '$lib/adapters/shell';
	import { chatChoices, codingChoices, codingValue, providerCards } from '$lib/settings/models';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import Face from '$lib/ui/blocks/Face.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';
	import ConnectProvider from './ConnectProvider.svelte';

	let { data } = $props();

	const PATH = '/settings/models';
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);

	let flipped = $state<Record<string, boolean>>({});
	const cards = $derived(
		providerCards(data.options.groups, data.usage, data.options.current?.key ?? null, data.connections).map((card) => {
			const models = card.models.map((model) => (model.key in flipped ? { ...model, enabled: flipped[model.key] } : model));
			return { ...card, models, shown: models.filter((model) => model.enabled).length };
		}),
	);
	type Card = (typeof cards)[number];
	const provider = $derived(cards.find((card) => card.id === settingsPage.url.searchParams.get('provider')));
	const connecting = $derived(settingsPage.url.searchParams.has('connect'));

	const paidBy = (card: Card) =>
		card.kind === 'included'
			? data.usage
				? m.models_nomi_usage({ plan: data.usage.plan.name, used: formatTokens(data.usage.tokens_used), allowance: formatTokens(data.usage.plan.monthly_tokens) })
				: m.models_nomi_detail()
			: [card.kind === 'local' ? m.models_local() : m.models_your_key(), card.detail].filter(Boolean).join(' · ');

	async function show(key: string, shown: boolean) {
		flipped = { ...flipped, [key]: shown };
		const answer = await settingsAction(PATH, 'setShown', { changes: JSON.stringify([{ key, enabled: shown }]) });
		if (!answer.ok && answer.problem) toasts.show({ kind: 'error', title: m.general_save_failed(), detail: answer.problem.message });
		await invalidate('app:models');
		flipped = Object.fromEntries(Object.entries(flipped).filter(([one]) => one !== key));
	}

	const savedChat = $derived(data.options.current?.key ?? '');
	const savedCoding = $derived(data.models ? codingValue(data.models.coding) : '');
	let chat = $derived(savedChat);
	let coding = $derived(savedCoding);
	async function choose(action: 'setDefault' | 'setCoding', fields: Record<string, string>) {
		const answer = await settingsAction(PATH, action, fields);
		if (!answer.ok) {
			chat = savedChat;
			coding = savedCoding;
			toasts.show({ kind: 'error', title: m.general_save_failed(), detail: answer.problem?.message });
		}
		await invalidate('app:models');
	}

	let disconnecting = $state(false);
	let busy = $state(false);
	async function disconnect() {
		if (!provider?.connectionId) return;
		const name = provider.label;
		busy = true;
		const answer = await settingsAction(PATH, 'disconnect', { id: provider.connectionId });
		busy = false;
		disconnecting = false;
		if (!answer.ok) return void (answer.problem && toasts.show({ kind: 'error', title: answer.problem.message }));
		toasts.show({ kind: 'success', title: m.models_disconnected({ name }) });
		await goto(PATH, { replaceState: true, noScroll: true });
		await invalidate('app:models');
	}

	async function connected(added: boolean) {
		await goto(PATH, { replaceState: true, noScroll: true });
		if (added) await invalidate('app:models');
	}
</script>

<svelte:head><title>{provider?.label ?? m.settings_models_keys()} · {m.app_name()}</title></svelte:head>

{#if provider}
	<SettingsScreen title={provider.label} phone={phone.current} {theme} nested back={{ href: PATH, label: m.settings_models_keys() }}>
		<SettingsGroup title={m.models_show_in_picker()} note={provider.models.length ? undefined : provider.error === 'unreachable' ? m.models_unreachable_status() : m.models_no_models()}>
			{#each provider.models as model (model.key)}
				<SettingRow title={model.label} hint={model.isDefault ? m.models_default_badge() : model.month === '—' ? undefined : m.phone_models_month({ tokens: model.month })}>
					{#snippet control()}<Switch label={model.label} checked={model.enabled} onchange={(on) => void show(model.key, on)} />{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>
		{#if provider.connectionId}
			<SettingsGroup>
				<SettingRow title={m.phone_models_disconnect({ name: provider.label })} hint={m.phone_models_disconnect_body()}>
					{#snippet control()}<Button size="sm" variant="danger" onclick={() => (disconnecting = true)}>{m.models_disconnect()}</Button>{/snippet}
				</SettingRow>
			</SettingsGroup>
		{/if}
	</SettingsScreen>
	<ConfirmDialog
		open={disconnecting}
		title={m.phone_models_disconnect({ name: provider.label })}
		body={m.phone_models_disconnect_body()}
		confirm={m.models_disconnect()}
		danger
		{busy}
		onconfirm={disconnect}
		onclose={() => (disconnecting = false)}
	/>
{:else}
	<SettingsScreen title={m.settings_models_keys()} phone={phone.current} {theme} back={{ href: '/settings', label: m.settings_nav() }}>
		<SettingsGroup title={m.models_defaults()}>
			<SettingRow title={m.models_new_chats()}>
				{#snippet media()}<Mascot agent="nomi" size={32} live />{/snippet}
				{#snippet control()}<span class="mo-pick"><Select ariaLabel={m.models_new_chats()} options={chatChoices(data.options.groups)} bind:value={chat} onchange={(key) => choose('setDefault', { key })} /></span>{/snippet}
			</SettingRow>
			{#if data.models}
				{@const models = data.models}
				<SettingRow title={m.models_coding()}>
					{#snippet media()}<Mascot agent="koda" size={32} live />{/snippet}
					{#snippet control()}<span class="mo-pick"><Select ariaLabel={m.models_coding()} options={codingChoices(models)} bind:value={coding} onchange={(value) => choose('setCoding', { value })} /></span>{/snippet}
				</SettingRow>
			{/if}
		</SettingsGroup>

		<SettingsGroup title={m.models_providers()}>
			{#snippet action()}<Button size="sm" href="{PATH}?connect">{m.models_connect()}</Button>{/snippet}
			{#each cards as card (card.id)}
				<SettingRow title={card.label} hint={paidBy(card)} href="{PATH}?provider={encodeURIComponent(card.id)}">
					{#snippet media()}{#if card.kind === 'included'}<Mascot agent="nomi" size={32} />{:else}<Face name={card.label} square />{/if}{/snippet}
					{#snippet control()}<span class="mo-count">{card.error === 'unreachable' ? m.models_unreachable_status() : m.models_in_picker({ shown: card.shown, total: card.total })}</span>{/snippet}
				</SettingRow>
			{/each}
		</SettingsGroup>

	</SettingsScreen>
{/if}

<ConnectProvider open={connecting} catalog={data.catalog} connectedIds={data.connections.map((one) => one.provider_id)} wanted={settingsPage.url.searchParams.get('connect')} onclose={connected} />

<style>
	.mo-pick {
		width: 240px;
	}

	.mo-count {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	@media (max-width: 767px) {
		.mo-pick {
			width: min(200px, 48vw);
		}
	}
</style>
