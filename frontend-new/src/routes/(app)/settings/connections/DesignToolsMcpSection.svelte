<script lang="ts">
	import '$lib/ui/tokens.css';
	import { ChevronDown, Link2, Plus, RefreshCw, Unplug } from '@lucide/svelte';
	import { invalidate } from '$app/navigation';
	import { pageAction } from '$lib/pageAction';
	import {
		getMcpStatusMeta,
		mcpErrorMessage,
		mergeDesignMcpPresets,
		type McpServer,
		type RecommendedMcpServer,
	} from '$lib/settings/mcpConnections';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Mascot from '$lib/ds/agents/Mascot.svelte';
	import Icon from '$lib/ds/foundations/Icon.svelte';
	import Badge from '$lib/ui/primitives/Badge.svelte';
	import Button from '$lib/ui/primitives/Button.svelte';
	import Card from '$lib/ui/primitives/Card.svelte';
	import Input from '$lib/ui/primitives/Input.svelte';
	import StateBanner from '$lib/ui/blocks/StateBanner.svelte';

	type Props = {
		servers?: McpServer[];
		recommended?: RecommendedMcpServer[];
		callable?: boolean;
		theme?: string;
		loading?: boolean;
		initialError?: string | null;
	};

	let {
		servers = [],
		recommended = [],
		callable = true,
		theme = 'system',
		loading = false,
		initialError = null,
	}: Props = $props();

	const PATH = '/settings/connections';

	const merged = $derived(mergeDesignMcpPresets(recommended, servers));
	const connectedCount = $derived(
		merged.presets.filter((p) => p.status === 'built_in' || p.status === 'connected').length +
			merged.customServers.filter((c) => c.status === 'connected').length,
	);

	let disclosureOpen = $state(false);
	let customName = $state('');
	let customUrl = $state('');
	let customNameError = $state<string | undefined>();
	let customUrlError = $state<string | undefined>();
	let sectionError = $state<string | null>(null);
	let busyId = $state<string | null>(null);
	let busyCustomAdd = $state(false);
	let busyOAuthKey = $state<string | null>(null);

	const activeError = $derived(sectionError ?? initialError);

	function clearErrors() {
		sectionError = null;
		customNameError = undefined;
		customUrlError = undefined;
	}

	function validateCustom(): boolean {
		customNameError = undefined;
		customUrlError = undefined;
		const name = customName.trim();
		const url = customUrl.trim();
		let valid = true;
		if (!name) {
			customNameError = mcpErrorMessage('missing_name');
			valid = false;
		}
		if (!url) {
			customUrlError = mcpErrorMessage('missing_url');
			valid = false;
		} else if (!/^https?:\/\//i.test(url)) {
			customUrlError = mcpErrorMessage('invalid_url');
			valid = false;
		}
		return valid;
	}

	async function disconnectServer(server: McpServer, label: string) {
		clearErrors();
		busyId = server.id;
		const result = await pageAction(PATH, 'mcpRemove', { id: server.id });
		busyId = null;
		if (!result.ok) {
			sectionError = result.message || mcpErrorMessage();
			return;
		}
		toasts.show({ kind: 'success', title: `${label} disconnected` });
		await invalidate('app:connections');
	}

	async function addCustomWithoutSignIn() {
		clearErrors();
		if (!validateCustom()) return;
		busyCustomAdd = true;
		const result = await pageAction(PATH, 'mcpAdd', {
			name: customName.trim(),
			url: customUrl.trim(),
		});
		busyCustomAdd = false;
		if (!result.ok) {
			sectionError = result.message || mcpErrorMessage();
			return;
		}
		const addedName = customName.trim();
		customName = '';
		customUrl = '';
		disclosureOpen = false;
		toasts.show({ kind: 'success', title: `${addedName} connected` });
		await invalidate('app:connections');
	}

	function onCustomOAuthSubmit(event: SubmitEvent) {
		clearErrors();
		if (!validateCustom()) {
			event.preventDefault();
			return;
		}
		busyOAuthKey = 'custom';
	}
</script>

<section
	class="mcp-root"
	data-nv-root
	data-theme={theme}
	aria-labelledby="design-tools-title"
>
	<header class="mcp-heading">
		<div class="mcp-heading-top">
			<Mascot agent="sora" size={20} live={false} />
			<h2 id="design-tools-title" class="mcp-title">Design tools</h2>
			<span class="mcp-count">{connectedCount}</span>
		</div>
		<p class="mcp-subtitle">
			Visual libraries and Figma frames Sora can read while designing with you.
		</p>
		{#if !callable}
			<p class="mcp-note">Saved for when Sora is turned on.</p>
		{/if}
	</header>

	{#if activeError}
		<div class="mcp-banner">
			<StateBanner
				kind="error"
				title="Couldn’t update design tools"
				detail={activeError}
				actionLabel="Dismiss"
				onAction={() => {
					sectionError = null;
				}}
			/>
		</div>
	{/if}

	{#if loading}
		<StateBanner kind="loading" />
	{:else}
		<div class="mcp-grid">
			{#each merged.presets as preset (preset.key)}
				{@const meta = getMcpStatusMeta(preset.status)}
				<Card elevation="flat" padding="none">
					<div class="mcp-card">
						<div class="mcp-card-head">
							<div class="mcp-card-top">
								<div class="mcp-brand">
									<Mascot agent="sora" size={20} live={false} />
									<span class="mcp-name">{preset.label}</span>
								</div>
								<Badge tone={meta.tone} dot={meta.dot}>{meta.label}</Badge>
							</div>
							<p class="mcp-desc">{preset.description}</p>
							{#if !preset.builtIn}
								<p class="mcp-host">{preset.url}</p>
							{/if}
						</div>

						{#if !preset.builtIn}
							<div class="mcp-card-foot">
								{#if preset.status === 'connected' && preset.server}
									<Button
										variant="secondary"
										size="sm"
										loading={busyId === preset.server.id}
										onclick={() => preset.server && void disconnectServer(preset.server, preset.label)}
									>
										<Icon icon={Unplug} size={14} />
										<span>Disconnect</span>
									</Button>
								{:else if preset.status === 'expired' && preset.server}
									<Button
										variant="secondary"
										size="sm"
										loading={busyId === preset.server.id}
										onclick={() => preset.server && void disconnectServer(preset.server, preset.label)}
									>
										<Icon icon={Unplug} size={14} />
										<span>Disconnect</span>
									</Button>
									<form
										class="mcp-inline-form"
										method="POST"
										action="?/mcpOAuth"
										onsubmit={() => {
											busyOAuthKey = preset.key;
										}}
									>
										<input type="hidden" name="name" value={preset.name} />
										<input type="hidden" name="url" value={preset.url} />
										<Button
											type="submit"
											variant="primary"
											size="sm"
											loading={busyOAuthKey === preset.key}
										>
											<Icon icon={RefreshCw} size={14} />
											<span>Reconnect</span>
										</Button>
									</form>
								{:else}
									<form
										class="mcp-inline-form"
										method="POST"
										action="?/mcpOAuth"
										onsubmit={() => {
											busyOAuthKey = preset.key;
										}}
									>
										<input type="hidden" name="name" value={preset.name} />
										<input type="hidden" name="url" value={preset.url} />
										<Button
											type="submit"
											variant="primary"
											size="sm"
											loading={busyOAuthKey === preset.key}
										>
											<Icon icon={Link2} size={14} />
											<span>Connect</span>
										</Button>
									</form>
								{/if}
							</div>
						{/if}
					</div>
				</Card>
			{/each}

			{#each merged.customServers as item (item.server.id)}
				{@const meta = getMcpStatusMeta(item.status)}
				<Card elevation="flat" padding="none">
					<div class="mcp-card">
						<div class="mcp-card-head">
							<div class="mcp-card-top">
								<div class="mcp-brand">
									<Mascot agent="sora" size={20} live={false} />
									<span class="mcp-name">{item.server.name}</span>
								</div>
								<Badge tone={meta.tone} dot={meta.dot}>{meta.label}</Badge>
							</div>
							<p class="mcp-desc">
								{item.server.auth_kind === 'oauth' ? 'Signed in with OAuth.' : 'Added without sign-in.'}
							</p>
							<p class="mcp-host">{item.server.url}</p>
						</div>

						<div class="mcp-card-foot">
							<Button
								variant="secondary"
								size="sm"
								loading={busyId === item.server.id}
								onclick={() => void disconnectServer(item.server, item.server.name)}
							>
								<Icon icon={Unplug} size={14} />
								<span>Disconnect</span>
							</Button>
							{#if item.status === 'expired' && item.server.auth_kind === 'oauth'}
								<form
									class="mcp-inline-form"
									method="POST"
									action="?/mcpOAuth"
									onsubmit={() => {
										busyOAuthKey = item.server.id;
									}}
								>
									<input type="hidden" name="name" value={item.server.name} />
									<input type="hidden" name="url" value={item.server.url} />
									<Button
										type="submit"
										variant="primary"
										size="sm"
										loading={busyOAuthKey === item.server.id}
									>
										<Icon icon={RefreshCw} size={14} />
										<span>Reconnect</span>
									</Button>
								</form>
							{/if}
						</div>
					</div>
				</Card>
			{/each}
		</div>

		<Card elevation="flat" padding="none">
			<div class="mcp-disclosure">
				<button
					type="button"
					class="mcp-disclosure-trigger"
					aria-expanded={disclosureOpen}
					onclick={() => {
						disclosureOpen = !disclosureOpen;
					}}
				>
					<span class="mcp-trigger-label">
						<Icon icon={Plus} size={15} />
						<span>Add custom MCP server</span>
					</span>
					<span class="mcp-chevron" data-open={disclosureOpen ? 'true' : undefined} aria-hidden="true">
						<Icon icon={ChevronDown} size={16} />
					</span>
				</button>

				{#if disclosureOpen}
					<form
						class="mcp-custom-form"
						method="POST"
						action="?/mcpOAuth"
						onsubmit={onCustomOAuthSubmit}
					>
						<div class="mcp-custom-body">
							{#if merged.customServers.length === 0}
								<p class="mcp-empty-hint">
									No custom servers added yet. Paste a remote https:// address to give Sora another design source.
								</p>
							{/if}
							<div class="mcp-fields">
								<Input
									name="name"
									label="Tool name"
									placeholder="Studio Tokens"
									maxlength={80}
									bind:value={customName}
									error={customNameError}
								/>
								<Input
									name="url"
									label="Server address"
									placeholder="https://example.com/mcp"
									inputmode="url"
									autocomplete="off"
									bind:value={customUrl}
									error={customUrlError}
								/>
							</div>
						</div>
						<div class="mcp-custom-foot">
							<Button
								type="button"
								variant="secondary"
								size="md"
								loading={busyCustomAdd}
								disabled={busyOAuthKey === 'custom'}
								onclick={() => void addCustomWithoutSignIn()}
							>
								<span>Add without sign-in</span>
							</Button>
							<Button
								type="submit"
								variant="primary"
								size="md"
								loading={busyOAuthKey === 'custom'}
								disabled={busyCustomAdd}
							>
								<Icon icon={Link2} size={14} />
								<span>Connect with OAuth</span>
							</Button>
						</div>
					</form>
				{/if}
			</div>
		</Card>
	{/if}
</section>

<style>
	.mcp-root {
		display: flex;
		flex-direction: column;
		gap: 14px;
		background: transparent;
		container-type: inline-size;
	}

	.mcp-heading {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.mcp-heading-top {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	.mcp-title {
		margin: 0;
		font-size: var(--nv-text-title);
		font-weight: 600;
		color: var(--nv-text);
		line-height: 1.3;
	}

	.mcp-count {
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		font-variant-numeric: tabular-nums;
	}

	.mcp-subtitle {
		margin: 0;
		font-size: var(--nv-text-body);
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.mcp-note {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
	}

	.mcp-banner {
		width: 100%;
	}

	.mcp-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 290px), 1fr));
		gap: 14px;
	}

	.mcp-card {
		display: flex;
		height: 100%;
		flex-direction: column;
		justify-content: space-between;
		container-type: inline-size;
	}

	.mcp-card-head {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 16px;
	}

	.mcp-card-top {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 10px;
	}

	.mcp-brand {
		display: flex;
		min-width: 0;
		align-items: center;
		gap: 8px;
	}

	.mcp-name {
		font-size: var(--nv-text-title);
		font-weight: 600;
		color: var(--nv-text);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcp-desc {
		margin: 0;
		font-size: var(--nv-text-body);
		line-height: 1.45;
		color: var(--nv-text-2);
		text-wrap: pretty;
	}

	.mcp-host {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.mcp-card-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 10px 14px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
		border-bottom-left-radius: calc(var(--nv-r-lg) - 1px);
		border-bottom-right-radius: calc(var(--nv-r-lg) - 1px);
	}

	.mcp-inline-form {
		display: contents;
	}

	.mcp-disclosure {
		container-type: inline-size;
	}

	.mcp-disclosure-trigger {
		display: flex;
		width: 100%;
		min-height: 48px;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding: 12px 16px;
		border: 0;
		background: transparent;
		color: var(--nv-text);
		font: inherit;
		font-size: var(--nv-text-control);
		font-weight: 600;
		cursor: pointer;
		touch-action: manipulation;
		user-select: none;
		-webkit-user-select: none;
		-webkit-touch-callout: none;
		-webkit-tap-highlight-color: transparent;
		border-radius: var(--nv-r-lg);
		transition: background var(--nv-dur-fast) ease;
	}

	@media (hover: hover) and (pointer: fine) {
		.mcp-disclosure-trigger:hover {
			background: var(--nv-surface-hover);
		}
	}

	.mcp-disclosure-trigger:focus-visible {
		outline: 2px solid var(--nv-accent);
		outline-offset: -2px;
	}

	.mcp-disclosure-trigger:active {
		transform: scale(0.99);
	}

	.mcp-trigger-label {
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}

	.mcp-chevron {
		display: inline-flex;
		color: var(--nv-text-3);
		transition: transform var(--nv-dur-base) var(--nv-ease-out);
	}

	.mcp-chevron[data-open='true'] {
		transform: rotate(180deg);
	}

	.mcp-custom-form {
		display: flex;
		flex-direction: column;
		border-top: 1px solid var(--nv-border);
	}

	.mcp-custom-body {
		display: flex;
		flex-direction: column;
		gap: 12px;
		padding: 16px;
	}

	.mcp-empty-hint {
		margin: 0;
		font-size: var(--nv-text-meta);
		color: var(--nv-text-3);
		text-wrap: pretty;
	}

	.mcp-fields {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 12px;
	}

	.mcp-custom-foot {
		display: flex;
		align-items: center;
		justify-content: flex-end;
		gap: 8px;
		padding: 12px 16px;
		border-top: 1px solid var(--nv-border);
		background: var(--nv-rail);
		border-bottom-left-radius: calc(var(--nv-r-lg) - 1px);
		border-bottom-right-radius: calc(var(--nv-r-lg) - 1px);
	}

	@container (max-width: 440px) {
		.mcp-card-top {
			flex-wrap: wrap;
		}

		.mcp-card-foot {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
			padding: 12px;
		}

		.mcp-card-foot :global(.nv-btn) {
			width: 100%;
			height: auto;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
		}

		.mcp-fields {
			grid-template-columns: minmax(0, 1fr);
		}

		.mcp-custom-body :global(.nv-input) {
			min-height: 44px;
			font-size: 16px;
		}

		.mcp-custom-foot {
			display: grid;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
			gap: 8px;
			padding: 12px;
		}

		.mcp-custom-foot :global(.nv-btn) {
			width: 100%;
			height: auto;
			min-height: 44px;
			font-size: var(--nv-text-control);
			border-radius: var(--nv-r-md);
			padding-inline: 10px;
			white-space: normal;
			text-align: center;
		}
	}

	@container (max-width: 340px) {
		.mcp-custom-foot {
			grid-auto-flow: row;
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.mcp-chevron,
		.mcp-disclosure-trigger {
			transition: none;
		}
	}
</style>
