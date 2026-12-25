<script lang="ts">
	import { invalidate } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { getLocale } from '$lib/paraglide/runtime';
	import { dayMonth } from '$lib/settings/profile';
	import { phoneView } from '$lib/phone.svelte';
	import { getThemeContext } from '$lib/themeContext';
	import type { GenUiSourceDetail, GenUiSourceKind, GenUiSourceSummary } from '$lib/server/genUiSources';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import Segmented from '$lib/ui/primitives/Segmented.svelte';
	import Textarea from '$lib/ui/primitives/Textarea.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';
	import SettingsScreen from '$lib/ui/blocks/SettingsScreen.svelte';

	let { data } = $props();

	const PATH = '/settings/gen-ui';
	const language = getLocale();
	const guess = () => data.phone;
	const phone = phoneView(guess());
	const themes = getThemeContext();
	const theme = $derived(themes?.theme ?? data.theme);
	const KINDS: Record<GenUiSourceKind, () => string> = { llms_txt: m.gen_ui_kind_llms_txt, url: m.gen_ui_kind_url, markdown: m.gen_ui_kind_markdown };
	const kinds = (['llms_txt', 'url', 'markdown'] as const).map((value) => ({ value, label: KINDS[value]() }));
	const maxKb = $derived(Math.round(data.max_content_bytes / 1024));

	let selected = $derived<string | null>(data.selected_id);
	let choosing = $state(false);
	async function choose(id: string | null) {
		const before = selected;
		selected = id;
		choosing = true;
		const answer = await settingsAction(PATH, 'select', { source_id: id ?? '' });
		choosing = false;
		if (!answer.ok) {
			selected = before;
			return void (answer.problem && toasts.show({ kind: 'error', title: answer.problem.message }));
		}
		await invalidate('app:gen-ui');
	}

	let open = $state(false);
	let editing = $state<GenUiSourceDetail | null>(null);
	let kind = $state<string>('llms_txt');
	let name = $state('');
	let url = $state('');
	let content = $state('');
	let busy = $state<'save' | 'refresh' | null>(null);
	let failed = $state<{ field?: string; message: string }>();
	const failure = (field: string) => (failed?.field === field ? failed.message : undefined);

	function show(source: GenUiSourceDetail | null) {
		editing = source;
		kind = source?.kind ?? 'llms_txt';
		name = source?.name ?? '';
		url = source?.source_url ?? '';
		content = source?.kind === 'markdown' ? source.content : '';
		failed = undefined;
		open = true;
	}

	let opening = $state<string | null>(null);
	async function edit(source: GenUiSourceSummary) {
		opening = source.id;
		const answer = await settingsAction(PATH, 'loadDetail', { id: source.id });
		opening = null;
		if (answer.ok && answer.data.detail) show(answer.data.detail as GenUiSourceDetail);
		else toasts.show({ kind: 'error', title: m.action_failed() });
	}

	async function save() {
		busy = 'save';
		const fields = { name: name.trim(), ...(kind === 'markdown' ? { content } : { source_url: url.trim() }) };
		const answer = await settingsAction(PATH, editing ? 'update' : 'create', editing ? { id: editing.id, ...fields } : { kind, select: 'true', ...fields });
		busy = null;
		if (!answer.ok) return void (failed = answer.problem);
		open = false;
		await invalidate('app:gen-ui');
	}

	async function refresh() {
		if (!editing) return;
		busy = 'refresh';
		const answer = await settingsAction(PATH, 'refresh', { id: editing.id });
		busy = null;
		if (!answer.ok) return void (failed = { message: answer.problem?.message ?? m.gen_ui_err_fetch_failed() });
		toasts.show({ kind: 'success', title: m.gen_ui_refreshed() });
		await invalidate('app:gen-ui');
	}

	let removing = $state<GenUiSourceSummary | null>(null);
	let gone = $state(false);
	async function remove() {
		if (!removing) return;
		gone = true;
		const answer = await settingsAction(PATH, 'remove', { id: removing.id });
		gone = false;
		if (!answer.ok) return void (answer.problem && toasts.show({ kind: 'error', title: answer.problem.message }));
		removing = null;
		await invalidate('app:gen-ui');
	}
</script>

<svelte:head><title>{m.settings_gen_ui()} · {m.app_name()}</title></svelte:head>

{#snippet use(id: string | null, label: string)}
	{#if selected === id}<span class="gu-quiet">{m.gen_ui_active_badge()}</span>{:else}<Button size="sm" disabled={choosing} ariaLabel="{m.gen_ui_use()}: {label}" onclick={() => choose(id)}>{m.gen_ui_use()}</Button>{/if}
{/snippet}

<SettingsScreen title={m.settings_gen_ui()} phone={phone.current} {theme} nested back={{ href: '/settings/models', label: m.settings_models_keys() }}>
	<SettingsGroup title={m.gen_ui_count({ count: data.sources.length, max: data.max_sources })}>
		{#snippet action()}<Button size="sm" disabled={data.sources.length >= data.max_sources} onclick={() => show(null)}>{m.gen_ui_add()}</Button>{/snippet}
		<SettingRow title={m.gen_ui_default_name()} hint={m.gen_ui_default_desc()}>{#snippet control()}{@render use(null, m.gen_ui_default_name())}{/snippet}</SettingRow>
		{#each data.sources as source (source.id)}
			<SettingRow title={source.name} hint="{KINDS[source.kind]()} · {source.fetched_at ? m.gen_ui_fetched_on({ date: dayMonth(new Date(source.fetched_at), language) }) : m.gen_ui_updated_on({ date: dayMonth(new Date(source.updated_at), language) })}">
				{#snippet control()}
					{@render use(source.id, source.name)}
					<Button size="sm" variant="ghost" loading={opening === source.id} ariaLabel="{m.gen_ui_edit()}: {source.name}" onclick={() => edit(source)}>{m.gen_ui_edit()}</Button>
					<Button size="sm" variant="ghost" ariaLabel={m.gen_ui_remove_aria({ name: source.name })} onclick={() => (removing = source)}>{m.gen_ui_remove()}</Button>
				{/snippet}
			</SettingRow>
		{/each}
	</SettingsGroup>
</SettingsScreen>

<Dialog {open} title={editing ? m.gen_ui_edit_title() : m.gen_ui_add_title()} size="md" onclose={() => !busy && (open = false)}>
	<form
		id="gen-ui-form"
		class="gu-form"
		onsubmit={(event) => {
			event.preventDefault();
			void save();
		}}
	>
		{#if !editing}<Segmented options={kinds} bind:value={kind} ariaLabel={m.gen_ui_kind_label()} onchange={() => (failed = undefined)} />{/if}
		<Input label={m.gen_ui_name_label()} placeholder={m.gen_ui_name_placeholder()} bind:value={name} error={failure('name')} />
		{#if kind === 'markdown'}
			<Textarea label={m.gen_ui_markdown_label()} placeholder={m.gen_ui_markdown_placeholder()} rows={10} bind:value={content} error={failure('content')} />
		{:else}
			<Input
				label={kind === 'llms_txt' ? m.gen_ui_llms_url_label() : m.gen_ui_url_label()}
				placeholder={kind === 'llms_txt' ? m.gen_ui_llms_url_placeholder() : m.gen_ui_url_placeholder()}
				inputmode="url"
				bind:value={url}
				error={failure('source_url')}
				helper={editing ? m.gen_ui_edit_url_hint() : kind === 'llms_txt' ? m.gen_ui_llms_url_hint({ maxKb }) : m.gen_ui_url_hint({ maxKb })}
			/>
		{/if}
		{#if failed && !failed.field}<p role="alert">{failed.message}</p>{/if}
	</form>
	{#snippet footer()}
		{#if editing && editing.kind !== 'markdown'}<Button loading={busy === 'refresh'} disabled={busy !== null} onclick={refresh}>{m.gen_ui_refresh()}</Button>{:else}<Button disabled={busy !== null} onclick={() => (open = false)}>{m.action_cancel()}</Button>{/if}
		<Button variant="primary" type="submit" form="gen-ui-form" loading={busy === 'save'} disabled={busy !== null || !name.trim()}>{m.gen_ui_save()}</Button>
	{/snippet}
</Dialog>

<ConfirmDialog
	open={removing !== null}
	title={m.gen_ui_delete_title()}
	body={m.gen_ui_delete_confirm({ name: removing?.name ?? '' })}
	confirm={m.gen_ui_remove()}
	danger
	busy={gone}
	onconfirm={remove}
	onclose={() => (removing = null)}
/>

<style>
	.gu-quiet {
		font-size: 13px;
		color: var(--nv-text-3);
	}

	.gu-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	p {
		margin: 0;
		font-size: 13px;
		color: var(--nv-danger);
	}
</style>
