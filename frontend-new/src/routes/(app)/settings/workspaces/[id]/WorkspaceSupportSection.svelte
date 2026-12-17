<script lang="ts">
	import { Copy, KeyRound, MessageSquare, Pencil, Plus, RefreshCw, Sparkles, Trash2, Webhook } from '@lucide/svelte';
	import { invalidate } from '$app/navigation';
	import { pageAction } from '$lib/pageAction';
	import type { CreatedOrgSupportKey, GenUiSourceType, KbSourceType, OrgSupportKey } from '$lib/server/workspaces';
	import { toasts } from '$lib/ds/overlays/toasts.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import IconButton from '$lib/ds/actions/IconButton.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import Select from '$lib/ds/inputs/Select.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Toggle from '$lib/ds/inputs/Toggle.svelte';
	import Tag from '$lib/ds/status/Tag.svelte';

	type Props = {
		path: string;
		canManage: boolean;
		keys: OrgSupportKey[];
	};
	let { path, canManage, keys }: Props = $props();

	const KB_OPTIONS: { value: KbSourceType; label: string }[] = [
		{ value: 'markdown', label: 'Markdown' },
		{ value: 'llms_txt', label: 'llms.txt URL' },
		{ value: 'url', label: 'Web page URL' },
		{ value: 'kb_articles', label: 'Platform KB articles' },
	];

	const GEN_UI_OPTIONS: { value: GenUiSourceType; label: string }[] = [
		{ value: 'markdown', label: 'Markdown catalog' },
		{ value: 'llms_txt', label: 'llms.txt URL' },
		{ value: 'url', label: 'Web page URL' },
	];

	const kbLabel = (kind: KbSourceType) => KB_OPTIONS.find((o) => o.value === kind)?.label ?? kind;
	const genUiLabel = (kind: GenUiSourceType) => GEN_UI_OPTIONS.find((o) => o.value === kind)?.label ?? kind;

	// Create / edit dialog state.
	let editorOpen = $state(false);
	let editing = $state<OrgSupportKey | null>(null);
	let saving = $state(false);
	let formError = $state<string>();

	let name = $state('');
	let productName = $state('');
	let genUiEnabled = $state(false);
	let genUiSourceType = $state<GenUiSourceType>('markdown');
	let genUiCatalog = $state('');
	let genUiUrl = $state('');
	let kbSourceType = $state<KbSourceType>('markdown');
	let kbMarkdown = $state('');
	let kbUrl = $state('');
	let webhookUrl = $state('');
	let rotateWebhookSecret = $state(false);

	// One-time secret reveal dialog after creation.
	let created = $state<CreatedOrgSupportKey | null>(null);

	// Revoke confirmation dialog.
	let revoking = $state<OrgSupportKey | null>(null);
	let revokingBusy = $state(false);

	function openCreate() {
		editing = null;
		formError = undefined;
		name = '';
		productName = '';
		genUiEnabled = true;
		genUiSourceType = 'markdown';
		genUiCatalog = '';
		genUiUrl = '';
		kbSourceType = 'markdown';
		kbMarkdown = '';
		kbUrl = '';
		webhookUrl = '';
		rotateWebhookSecret = false;
		editorOpen = true;
	}

	function openEdit(key: OrgSupportKey) {
		editing = key;
		formError = undefined;
		name = key.name;
		productName = key.product_name;
		genUiEnabled = key.gen_ui_enabled;
		genUiSourceType = key.gen_ui_source_type ?? 'markdown';
		genUiCatalog = key.gen_ui_catalog;
		genUiUrl = key.gen_ui_url ?? '';
		kbSourceType = key.kb_source_type;
		kbMarkdown = key.kb_markdown;
		kbUrl = key.kb_url;
		webhookUrl = key.webhook_url;
		rotateWebhookSecret = false;
		editorOpen = true;
	}

	async function saveKey() {
		saving = true;
		formError = undefined;
		const fields: Record<string, string> = {
			name,
			product_name: productName,
			gen_ui_enabled: genUiEnabled ? 'true' : 'false',
			gen_ui_source_type: genUiSourceType,
			gen_ui_catalog: genUiCatalog,
			gen_ui_url: genUiUrl,
			kb_source_type: kbSourceType,
			kb_markdown: kbMarkdown,
			kb_url: kbUrl,
			webhook_url: webhookUrl,
		};
		if (editing) {
			fields.key_id = editing.id;
			fields.rotate_webhook_secret = rotateWebhookSecret ? 'true' : 'false';
		}

		const result = await pageAction(path, editing ? 'supportUpdate' : 'supportCreate', fields);
		saving = false;
		if (!result.ok) {
			formError = result.message || 'Could not save support key';
			return;
		}
		editorOpen = false;
		if (!editing) {
			const payload = result.data as { created?: CreatedOrgSupportKey };
			if (payload?.created) created = payload.created;
			toasts.show({ kind: 'success', title: 'Support key created' });
		} else {
			toasts.show({ kind: 'success', title: 'Support key updated' });
		}
		await invalidate('app:workspace');
	}

	async function confirmRevoke() {
		if (!revoking) return;
		revokingBusy = true;
		const result = await pageAction(path, 'supportRevoke', { key_id: revoking.id });
		revokingBusy = false;
		if (!result.ok) {
			toasts.show({ kind: 'error', title: 'Could not revoke key', detail: result.message });
			return;
		}
		revoking = null;
		toasts.show({ kind: 'success', title: 'Support key revoked' });
		await invalidate('app:workspace');
	}

	async function copyText(value: string, label: string) {
		const ok = await navigator.clipboard?.writeText(value).then(() => true, () => false);
		toasts.show(ok ? { kind: 'success', title: `${label} copied` } : { kind: 'error', title: `Could not copy ${label}`, detail: value });
	}
</script>

<section aria-labelledby="support-keys-title" class="flex flex-col gap-3">
	<header class="flex flex-wrap items-start justify-between gap-3">
		<div class="flex flex-col gap-0.5">
			<h2 id="support-keys-title" class="text-body font-medium text-text">Support integration</h2>
			<p class="text-caption text-text-3">
				Generate support API keys billed to your account with GenUI component catalogs, custom knowledge bases, webhook delivery, and automatic session tracking.
			</p>
		</div>
		{#if canManage}
			<Button variant="secondary" iconStart={Plus} label="New support key" onclick={openCreate} />
		{/if}
	</header>

	{#if keys.length === 0}
		<div class="flex flex-col items-start gap-2 rounded-sm border border-border bg-surface p-4">
			<p class="text-ui text-text-2">No support keys yet.</p>
			<p class="text-caption text-text-3">
				Create a key to embed Nomi Support in your website or portfolio. Each key creates a parent chat session and logs every visitor conversation as a sub-session.
			</p>
		</div>
	{:else}
		<ul class="flex flex-col gap-2.5">
			{#each keys as key (key.id)}
				{@const revoked = key.revoked_at !== null}
				<li class={['flex flex-col gap-3 rounded-sm border border-border bg-surface p-4', revoked && 'opacity-65']}>
					<div class="flex flex-wrap items-start justify-between gap-3">
						<div class="flex min-w-0 flex-col gap-1">
							<div class="flex flex-wrap items-center gap-2">
								<KeyRound size={15} class="shrink-0 text-text-3" />
								<span class="text-ui font-medium text-text">{key.name}</span>
								<span class="font-mono text-label text-text-3">{key.prefix}…</span>
								<Tag kind={revoked ? 'neutral' : 'go'} label={revoked ? 'Revoked' : 'Active'} />
							</div>
							{#if key.product_name}
								<p class="text-caption text-text-3">Product: {key.product_name}</p>
							{/if}
						</div>

						{#if canManage && !revoked}
							<div class="flex items-center gap-1">
								<IconButton variant="ghost" icon={Pencil} label="Edit {key.name}" onclick={() => openEdit(key)} />
								<IconButton variant="ghost" icon={Trash2} label="Revoke {key.name}" onclick={() => (revoking = key)} />
							</div>
						{/if}
					</div>

					<div class="flex flex-wrap items-center gap-2">
						<Tag
							kind={key.gen_ui_enabled ? 'go' : 'neutral'}
							label={key.gen_ui_enabled ? `GenUI: ${genUiLabel(key.gen_ui_source_type ?? 'markdown')}` : 'Text only'}
						/>
						<Tag kind="neutral" label="KB: {kbLabel(key.kb_source_type)}" />
						{#if key.webhook_url}
							<Tag kind="go" label="Webhook async" />
						{:else}
							<Tag kind="neutral" label="Sync response" />
						{/if}
						{#if key.parent_session_id}
							<a
								href="/chat/{key.parent_session_id}"
								class="inline-flex items-center gap-1 rounded-xs px-2 py-0.5 text-caption text-text-2 underline-offset-2 hover:text-text hover:underline"
							>
								<MessageSquare size={12} />
								Parent session
							</a>
						{/if}
					</div>

					{#if key.webhook_url}
						<div class="flex flex-wrap items-center justify-between gap-2 rounded-xs border border-border bg-bg px-3 py-2">
							<div class="flex min-w-0 items-center gap-2">
								<Webhook size={14} class="shrink-0 text-text-3" />
								<span class="truncate font-mono text-label text-text-2">{key.webhook_url}</span>
							</div>
							{#if canManage && key.webhook_secret}
								<button
									type="button"
									class="inline-flex cursor-pointer items-center gap-1 text-caption text-text-2 hover:text-text"
									onclick={() => void copyText(key.webhook_secret, 'Webhook secret')}
								>
									<Copy size={12} />
									Copy signing secret
								</button>
							{/if}
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</section>

<Dialog
	bind:open={editorOpen}
	wide
	title={editing ? `Edit ${editing.name}` : 'New support key'}
	description="Requests made with this key are billed to your creator account and logged under this key's parent session."
>
	<form
		id="workspace-support-key-form"
		class="flex max-h-120 flex-col gap-4 overflow-y-auto pt-2 pr-1"
		onsubmit={(event) => {
			event.preventDefault();
			void saveKey();
		}}
	>
		<div class="grid gap-3 sm:grid-cols-2">
			<TextField label="Key name" placeholder="Portfolio AI widget" bind:value={name} required />
			<TextField label="Product / site name" placeholder="My Portfolio" bind:value={productName} />
		</div>

		<div class="flex flex-col gap-2.5 rounded-sm border border-border bg-surface p-3">
			<div class="flex items-center justify-between gap-3">
				<div class="flex items-center gap-2">
					<Sparkles size={15} class="text-text-2" />
					<div class="flex flex-col">
						<span class="text-caption font-medium text-text">GenUI responses</span>
						<span class="text-label text-text-3">Return structured UI blocks matching your web app's component catalog.</span>
					</div>
				</div>
				<Toggle label="Enable GenUI" bind:checked={genUiEnabled} />
			</div>

			{#if genUiEnabled}
				<Select
					label="GenUI catalog source"
					options={GEN_UI_OPTIONS}
					value={genUiSourceType}
					onchange={(val) => (genUiSourceType = val as GenUiSourceType)}
				/>

				{#if genUiSourceType === 'markdown'}
					<div class="flex flex-col gap-1">
						<label for="gen-ui-catalog" class="text-caption font-medium text-text-2">GenUI component catalog</label>
						<textarea
							id="gen-ui-catalog"
							bind:value={genUiCatalog}
							rows="5"
							placeholder={'Example:\n- ProjectCard { title, summary, techStack[], liveUrl }\n- ContactCTA { label, email }\n- FollowUpChips { prompts: string[] }'}
							class="w-full rounded-xs border border-border-strong bg-bg px-3 py-2 font-mono text-caption text-text outline-offset-1 focus-visible:outline-2 focus-visible:outline-focus"
						></textarea>
						<p class="text-label text-text-3">Describe the component types and props your frontend knows how to render.</p>
					</div>
				{:else}
					<TextField
						label={genUiSourceType === 'llms_txt' ? 'GenUI llms.txt URL' : 'GenUI catalog URL'}
						type="url"
						mono
						placeholder={genUiSourceType === 'llms_txt' ? 'https://yoursite.com/llms.txt' : 'https://yoursite.com/ui-catalog.md'}
						bind:value={genUiUrl}
						helper="Fetched and cached on save so support replies follow your UI catalog."
					/>
				{/if}
			{/if}
		</div>

		<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3">
			<Select
				label="Knowledge base source"
				options={KB_OPTIONS}
				value={kbSourceType}
				onchange={(val) => (kbSourceType = val as KbSourceType)}
			/>

			{#if kbSourceType === 'markdown'}
				<div class="flex flex-col gap-1">
					<label for="kb-markdown" class="text-caption font-medium text-text-2">Knowledge base (Markdown)</label>
					<textarea
						id="kb-markdown"
						bind:value={kbMarkdown}
						rows="6"
						placeholder="# About Me&#10;Paste your bio, projects, services, and FAQ in Markdown..."
						class="w-full rounded-xs border border-border-strong bg-bg px-3 py-2 font-mono text-caption text-text outline-offset-1 focus-visible:outline-2 focus-visible:outline-focus"
					></textarea>
				</div>
			{:else if kbSourceType === 'llms_txt' || kbSourceType === 'url'}
				<TextField
					label={kbSourceType === 'llms_txt' ? 'llms.txt URL' : 'Web page URL'}
					type="url"
					mono
					placeholder={kbSourceType === 'llms_txt' ? 'https://yoursite.com/llms.txt' : 'https://yoursite.com/about'}
					bind:value={kbUrl}
					helper="Fetched on demand when answering visitor questions."
				/>
			{:else}
				<p class="text-caption text-text-3">Uses published platform knowledge base articles.</p>
			{/if}
		</div>

		<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3">
			<TextField
				label="Webhook URL (optional)"
				type="url"
				mono
				placeholder="https://yoursite.com/api/nomi-support-webhook"
				bind:value={webhookUrl}
				helper="If set, /api/support/v1/ask returns 202 Accepted and POSTs the signed answer + GenUI payload here."
			/>

			{#if editing}
				<div class="flex items-center justify-between gap-3 border-t border-border pt-2.5">
					<div class="flex items-center gap-2">
						<RefreshCw size={14} class="text-text-3" />
						<span class="text-caption text-text-2">Rotate webhook signing secret (`X-Nomi-Signature`)</span>
					</div>
					<Toggle label="Rotate webhook secret" bind:checked={rotateWebhookSecret} />
				</div>
			{/if}
		</div>

		{#if formError}
			<p class="text-caption text-danger">{formError}</p>
		{/if}
	</form>

	{#snippet actions()}
		<Button variant="secondary" label="Cancel" onclick={() => (editorOpen = false)} />
		<Button
			variant="inverse"
			label={editing ? 'Save changes' : 'Create key'}
			loading={saving}
			onclick={() => void saveKey()}
		/>
	{/snippet}
</Dialog>

<Dialog
	bind:open={() => created !== null, (open) => !open && (created = null)}
	wide
	title="Save your support credentials"
	description="Copy the API key now — for security, it won't be shown again."
>
	{#if created}
		{@const creds = created}
		<div class="flex flex-col gap-3 pt-2">
			<div class="flex flex-col gap-1">
				<span class="text-caption font-medium text-text-2">Support API Key (`Authorization: Bearer ...`)</span>
				<div class="flex items-center justify-between gap-2 rounded-xs border border-border bg-surface px-3 py-2">
					<code class="truncate font-mono text-caption text-text">{creds.secret}</code>
					<Button variant="secondary" iconStart={Copy} label="Copy" onclick={() => void copyText(creds.secret, 'API key')} />
				</div>
			</div>

			<div class="flex flex-col gap-1">
				<span class="text-caption font-medium text-text-2">Webhook Signing Secret (`X-Nomi-Signature: sha256=...`)</span>
				<div class="flex items-center justify-between gap-2 rounded-xs border border-border bg-surface px-3 py-2">
					<code class="truncate font-mono text-caption text-text">{creds.webhook_secret}</code>
					<Button variant="secondary" iconStart={Copy} label="Copy" onclick={() => void copyText(creds.webhook_secret, 'Webhook secret')} />
				</div>
			</div>

			<p class="text-caption text-text-3">
				Send visitor questions to <code class="font-mono">POST /api/support/v1/ask</code> with a stable <code class="font-mono">session_id</code> so each visitor gets their own sub-session.
			</p>
		</div>
	{/if}
	{#snippet actions()}
		<Button variant="inverse" label="Done" onclick={() => (created = null)} />
	{/snippet}
</Dialog>

<Dialog
	bind:open={() => revoking !== null, (open) => !open && (revoking = null)}
	title="Revoke {revoking?.name ?? 'support key'}?"
	description="Requests using this key will immediately fail with 401 Unauthorized. Existing chat sessions remain readable."
>
	{#snippet actions()}
		<Button variant="secondary" label="Cancel" onclick={() => (revoking = null)} />
		<Button variant="danger" label="Revoke key" loading={revokingBusy} onclick={() => void confirmRevoke()} />
	{/snippet}
</Dialog>
