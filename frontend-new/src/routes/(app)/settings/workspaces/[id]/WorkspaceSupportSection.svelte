<script lang="ts">
	import { invalidate } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import type { CreatedOrgSupportKey, OrgSupportKey } from '$lib/server/workspaces';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Select from '$lib/ui/primitives/Select.svelte';
	import Switch from '$lib/ui/primitives/Switch.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';

	type Props = { path: string; canManage: boolean; keys: OrgSupportKey[] };
	let { path, canManage, keys }: Props = $props();

	const KNOWLEDGE = [
		{ value: 'markdown', label: m.support_source_text() },
		{ value: 'llms_txt', label: 'llms.txt' },
		{ value: 'url', label: m.support_source_page() },
		{ value: 'kb_articles', label: m.support_source_articles() },
	];
	const CATALOG = KNOWLEDGE.slice(0, 3);
	const sourceName = (value: string) => KNOWLEDGE.find((one) => one.value === value)?.label ?? value;

	const blank = { name: '', product_name: '', gen_ui_enabled: false, gen_ui_source_type: 'markdown', gen_ui_catalog: '', gen_ui_url: '', kb_source_type: 'markdown', kb_markdown: '', kb_url: '', webhook_url: '', rotate_webhook_secret: false };
	let open = $state(false);
	let editing = $state<OrgSupportKey | null>(null);
	let draft = $state({ ...blank });
	const filled = (source: string, text: string, address: string) => source === 'kb_articles' || !!(source === 'markdown' ? text : address).trim();
	const ready = $derived(
		!!draft.name.trim() &&
			filled(draft.kb_source_type, draft.kb_markdown, draft.kb_url) &&
			(!draft.gen_ui_enabled || filled(draft.gen_ui_source_type, draft.gen_ui_catalog, draft.gen_ui_url)),
	);
	let busy = $state(false);
	let failed = $state<string>();
	let created = $state<CreatedOrgSupportKey | null>(null);
	let revoking = $state<OrgSupportKey | null>(null);

	function edit(key: OrgSupportKey | null) {
		editing = key;
		failed = undefined;
		draft = key
			? {
					name: key.name,
					product_name: key.product_name,
					gen_ui_enabled: key.gen_ui_enabled,
					gen_ui_source_type: key.gen_ui_source_type ?? 'markdown',
					gen_ui_catalog: key.gen_ui_catalog,
					gen_ui_url: key.gen_ui_url ?? '',
					kb_source_type: key.kb_source_type,
					kb_markdown: key.kb_markdown,
					kb_url: key.kb_url,
					webhook_url: key.webhook_url,
					rotate_webhook_secret: false,
				}
			: { ...blank };
		open = true;
	}

	async function save() {
		busy = true;
		failed = undefined;
		const fields = Object.fromEntries(Object.entries(draft).map(([key, value]) => [key, String(value)]));
		const answer = await settingsAction(path, editing ? 'supportUpdate' : 'supportCreate', editing ? { ...fields, key_id: editing.id } : fields);
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		open = false;
		if (!editing) created = (answer.data.created as CreatedOrgSupportKey | undefined) ?? null;
		await invalidate('app:workspace');
	}

	async function revoke() {
		if (!revoking) return;
		busy = true;
		const answer = await settingsAction(path, 'supportRevoke', { key_id: revoking.id });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		revoking = null;
		await invalidate('app:workspace');
	}

	async function copy(value: string) {
		const done = await navigator.clipboard?.writeText(value).then(
			() => true,
			() => false,
		);
		toasts.show(done ? { kind: 'success', title: m.support_copied() } : { kind: 'error', title: m.support_copy_failed() });
	}
</script>

<SettingsGroup title={m.support_keys()} note={keys.length ? undefined : m.support_none()}>
	{#snippet action()}{#if canManage}<Button size="sm" onclick={() => edit(null)}>{m.support_new()}</Button>{/if}{/snippet}
	{#each keys as key (key.id)}
		<SettingRow title={key.name} hint={[`${key.prefix}…`, key.product_name, key.revoked_at ? m.support_revoked() : sourceName(key.kb_source_type)].filter(Boolean).join(' · ')}>
			{#snippet control()}
				{#if key.parent_session_id}<Button size="sm" variant="ghost" href="/chat/{key.parent_session_id}">{m.support_chats()}</Button>{/if}
				{#if canManage && !key.revoked_at}
					<Button size="sm" variant="ghost" ariaLabel="{m.gen_ui_edit()}: {key.name}" onclick={() => edit(key)}>{m.gen_ui_edit()}</Button>
					<Button size="sm" variant="ghost" ariaLabel="{m.support_revoke()}: {key.name}" onclick={() => ((failed = undefined), (revoking = key))}>{m.support_revoke()}</Button>
				{/if}
			{/snippet}
		</SettingRow>
	{/each}
</SettingsGroup>

<Dialog {open} title={editing?.name ?? m.support_new()} subtitle={m.support_billed()} size="md" onclose={() => !busy && (open = false)}>
	<form
		id="support-form"
		class="su-form"
		onsubmit={(event) => {
			event.preventDefault();
			void save();
		}}
	>
		{#if failed}<p class="su-failed" role="alert">{failed}</p>{/if}
		<Input label={m.support_name()} placeholder="Portfolio" bind:value={draft.name} />
		<Input label={m.support_product()} placeholder="Kedai Senja" bind:value={draft.product_name} />
		<Select label={m.support_knowledge()} options={KNOWLEDGE} bind:value={draft.kb_source_type} />
		{#if draft.kb_source_type === 'markdown'}
			<Textarea label={m.support_knowledge_text()} rows={5} bind:value={draft.kb_markdown} />
		{:else if draft.kb_source_type !== 'kb_articles'}
			<Input label={m.support_address()} inputmode="url" placeholder="https://" bind:value={draft.kb_url} />
		{/if}
		<div class="su-switch"><span>{m.support_gen_ui()}</span><Switch label={m.support_gen_ui()} bind:checked={draft.gen_ui_enabled} /></div>
		{#if draft.gen_ui_enabled}
			<Select label={m.support_catalog()} options={CATALOG} bind:value={draft.gen_ui_source_type} />
			{#if draft.gen_ui_source_type === 'markdown'}
				<Textarea label={m.support_catalog_text()} rows={4} bind:value={draft.gen_ui_catalog} />
			{:else}
				<Input label={m.support_address()} inputmode="url" placeholder="https://" bind:value={draft.gen_ui_url} />
			{/if}
		{/if}
		<Input label={m.support_webhook()} inputmode="url" placeholder="https://" bind:value={draft.webhook_url} helper={m.support_webhook_hint()} />
		{#if editing?.webhook_url}
			<div class="su-switch"><span>{m.support_rotate()}</span><Switch label={m.support_rotate()} bind:checked={draft.rotate_webhook_secret} /></div>
			{#if editing.webhook_secret}{@const secret = editing.webhook_secret}<div><Button size="sm" onclick={() => copy(secret)}>{m.support_copy_secret()}</Button></div>{/if}
		{/if}
	</form>
	{#snippet footer()}
		<Button disabled={busy} onclick={() => (open = false)}>{m.action_cancel()}</Button>
		<Button variant="primary" type="submit" form="support-form" loading={busy} disabled={!ready}>{editing ? m.gen_ui_save() : m.support_create()}</Button>
	{/snippet}
</Dialog>

<Dialog open={created !== null} title={m.support_created()} subtitle={m.support_created_body()} size="md" onclose={() => (created = null)}>
	{#if created}
		{@const made = created}
		<SettingsGroup>
			{#each [{ label: m.support_key(), value: made.secret }, { label: m.support_secret(), value: made.webhook_secret }] as row (row.label)}
				<SettingRow title={row.label} hint={row.value}>{#snippet control()}<Button size="sm" ariaLabel="{m.support_copy()}: {row.label}" onclick={() => copy(row.value)}>{m.support_copy()}</Button>{/snippet}</SettingRow>
			{/each}
		</SettingsGroup>
	{/if}
	{#snippet footer()}<Button variant="primary" onclick={() => (created = null)}>{m.support_done()}</Button>{/snippet}
</Dialog>

<ConfirmDialog
	open={revoking !== null}
	title={m.support_revoke_title({ name: revoking?.name ?? '' })}
	body={m.support_revoke_body()}
	confirm={m.support_revoke()}
	danger
	{busy}
	error={revoking ? failed : undefined}
	onconfirm={revoke}
	onclose={() => (revoking = null)}
/>

<style>
	.su-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.su-switch {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		font-size: 13px;
		color: var(--nv-text);
	}

	.su-failed {
		margin: 0;
		font-size: 13px;
		color: var(--nv-danger);
	}
</style>
