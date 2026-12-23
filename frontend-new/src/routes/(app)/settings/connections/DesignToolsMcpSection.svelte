<script lang="ts">
	import { Palette } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { invalidate } from '$lib/settings/popup.svelte';
	import { settingsAction } from '$lib/settings/action';
	import { m } from '$lib/paraglide/messages';
	import { mcpErrorMessage, mergeDesignMcpPresets, type McpServer, type McpStatusKind, type RecommendedMcpServer } from '$lib/settings/mcpConnections';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Dialog from '$lib/ui/primitives/Dialog.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import ConfirmDialog from '$lib/ui/blocks/ConfirmDialog.svelte';
	import SettingRow from '$lib/ui/blocks/SettingRow.svelte';
	import SettingsGroup from '$lib/ui/blocks/SettingsGroup.svelte';

	type Props = { servers: McpServer[]; recommended: RecommendedMcpServer[]; callable: boolean; initialError?: string | null };
	let { servers, recommended, callable, initialError = null }: Props = $props();

	const PATH = '/settings/connections';
	const HINTS: Record<string, () => string> = { 'internet-aesthetics': m.mcp_hint_aesthetics, getdesign: m.mcp_hint_getdesign, figma: m.mcp_hint_figma };

	type Tool = { key: string; name: string; label: string; url: string; hint: string; status: McpStatusKind; signsIn: boolean; server: McpServer | null };
	const tools = $derived.by((): Tool[] => {
		const merged = mergeDesignMcpPresets(recommended, servers);
		return [
			...merged.presets.map((preset) => ({ ...preset, hint: HINTS[preset.name]?.() ?? preset.description, signsIn: true })),
			...merged.customServers.map(({ server, status }) => ({ key: server.id, name: server.name, label: server.name, url: server.url, hint: server.url, status, signsIn: server.auth_kind === 'oauth', server })),
		];
	});

	let adding = $state(untrack(() => !!initialError));
	let name = $state('');
	let url = $state('');
	let nameError = $state<string>();
	let urlError = $state<string>();
	let failed = $state<string | undefined>(untrack(() => initialError ?? undefined));
	let busy = $state(false);
	let leaving = $state<Tool | null>(null);

	function valid(): boolean {
		nameError = name.trim() ? undefined : mcpErrorMessage('missing_name');
		urlError = !url.trim() ? mcpErrorMessage('missing_url') : /^https?:\/\//i.test(url.trim()) ? undefined : mcpErrorMessage('invalid_url');
		failed = undefined;
		return !nameError && !urlError;
	}

	async function signIn(tool: { name: string; url: string }) {
		busy = true;
		const answer = await settingsAction(PATH, 'mcpOAuth', tool);
		if (!answer.ok && answer.left) return;
		busy = false;
		failed = answer.ok ? undefined : answer.problem?.message;
		if (failed && !adding) toasts.show({ kind: 'error', title: failed });
	}

	async function addOpen() {
		if (!valid()) return;
		busy = true;
		const answer = await settingsAction(PATH, 'mcpAdd', { name: name.trim(), url: url.trim() });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		adding = false;
		toasts.show({ kind: 'success', title: m.connections_now_connected({ name: name.trim() }) });
		await invalidate('app:connections');
	}

	async function disconnect() {
		if (!leaving?.server) return;
		busy = true;
		const answer = await settingsAction(PATH, 'mcpRemove', { id: leaving.server.id });
		busy = false;
		if (!answer.ok) return void (failed = answer.problem?.message);
		toasts.show({ kind: 'success', title: m.connections_disconnected({ name: leaving.label }) });
		leaving = null;
		await invalidate('app:connections');
	}

	function start() {
		name = '';
		url = '';
		nameError = undefined;
		urlError = undefined;
		failed = undefined;
		adding = true;
	}
</script>

<SettingsGroup title={m.mcp_title()} note={callable ? undefined : m.mcp_saved_for_later()}>
	{#snippet action()}<Button size="sm" onclick={start}>{m.mcp_add()}</Button>{/snippet}
	{#each tools as tool (tool.key)}
		<SettingRow title={tool.label} hint={tool.status === 'expired' ? m.mcp_expired() : tool.hint}>
			{#snippet media()}<span class="mt-mark"><Icon icon={Palette} size={18} /></span>{/snippet}
			{#snippet control()}
				{#if tool.status === 'built_in'}<span class="mt-quiet">{m.mcp_built_in()}</span>{/if}
				{#if tool.server}<Button size="sm" variant={tool.status === 'expired' ? 'ghost' : 'secondary'} onclick={() => ((failed = undefined), (leaving = tool))}>{m.general_disconnect()}</Button>{/if}
				{#if tool.status === 'not_connected' || (tool.status === 'expired' && tool.signsIn)}
					<Button size="sm" disabled={busy} ariaLabel={m.connections_add({ name: tool.label })} onclick={() => void signIn({ name: tool.name, url: tool.url })}>{tool.status === 'expired' ? m.mcp_reconnect() : m.general_connect()}</Button>
				{/if}
			{/snippet}
		</SettingRow>
	{/each}
</SettingsGroup>

<Dialog open={adding} title={m.mcp_add_title()} subtitle={m.mcp_add_body()} size="sm" onclose={() => !busy && (adding = false)}>
	<form
		id="mcp-form"
		class="mt-form"
		onsubmit={(event) => {
			event.preventDefault();
			if (valid()) void signIn({ name: name.trim(), url: url.trim() });
		}}
	>
		<Input label={m.mcp_name()} placeholder="Studio Tokens" maxlength={80} bind:value={name} error={nameError} />
		<Input label={m.mcp_address()} placeholder="https://example.com/mcp" inputmode="url" autocomplete="off" bind:value={url} error={urlError} />
		{#if failed}<p role="alert">{failed}</p>{/if}
	</form>
	{#snippet footer()}
		<Button disabled={busy} onclick={() => void addOpen()}>{m.mcp_without_sign_in()}</Button>
		<Button variant="primary" type="submit" form="mcp-form" loading={busy}>{m.mcp_sign_in()}</Button>
	{/snippet}
</Dialog>

<ConfirmDialog
	open={leaving !== null}
	title={m.phone_models_disconnect({ name: leaving?.label ?? '' })}
	body={m.mcp_leave_body({ name: leaving?.label ?? '' })}
	confirm={m.general_disconnect()}
	danger
	{busy}
	error={leaving ? failed : undefined}
	onconfirm={disconnect}
	onclose={() => (leaving = null)}
/>

<style>
	.mt-mark {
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

	.mt-quiet {
		font-size: 12.5px;
		color: var(--nv-text-3);
	}

	.mt-form {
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
