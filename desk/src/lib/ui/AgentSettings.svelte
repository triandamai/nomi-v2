<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { Bot, Check, Copy, GitPullRequest, KeyRound, Trash2 } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import type { BoardAutomationSettings, Project } from '$lib/domain/types';
	import type { AgentToken } from '$lib/server/agent-auth';
	import { api, FieldErrors, toast } from '$lib/ui/client.svelte';
	import { timeAgo } from '$lib/ui/ws';

	let { isAdmin, projects }: { isAdmin: boolean; projects: Project[] } = $props();

	type Client = 'claude' | 'cursor' | 'codex' | 'antigravity' | 'shell';

	let tokens = $state<AgentToken[]>([]);
	let loading = $state(true);
	let loadFailed = $state(false);
	let newName = $state('');
	let nameError = $state('');
	let creating = $state(false);
	let fresh = $state<{ name: string; raw: string } | null>(null);
	let confirmRevoke = $state<number | null>(null);
	let client = $state<Client>('claude');
	let automation = $state<BoardAutomationSettings | null>(null);
	let webhookConfigured = $state(false);
	let savingAuto = $state(false);

	const mcpUrl = $derived(`${page.url.origin}/api/mcp`);
	const tokenText = $derived(fresh?.raw ?? 'npt_YOUR_TOKEN');
	const snippet = $derived.by(() => {
		switch (client) {
			case 'claude':
				return `claude mcp add --transport http nomi-portal ${mcpUrl} \\\n  --header "Authorization: Bearer ${tokenText}"`;
			case 'cursor':
				return JSON.stringify({ mcpServers: { 'nomi-portal': { url: mcpUrl, headers: { Authorization: `Bearer ${tokenText}` } } } }, null, 2);
			case 'codex':
				return `# ~/.codex/config.toml\n[mcp_servers.nomi-portal]\nurl = "${mcpUrl}"\nbearer_token_env_var = "NOMI_PORTAL_TOKEN"\n\n# in your shell profile\nexport NOMI_PORTAL_TOKEN=${tokenText}`;
			case 'antigravity':
				return JSON.stringify({ mcpServers: { 'nomi-portal': { serverUrl: mcpUrl, headers: { Authorization: `Bearer ${tokenText}` } } } }, null, 2);
			case 'shell':
				return `export NOMI_PORTAL_URL=${page.url.origin}\nexport NOMI_PORTAL_TOKEN=${tokenText}\n\nscripts/nomi-task.sh start "Retry button for failed checkout payments"\nscripts/nomi-task.sh link-pr KAN-62 https://github.com/triandamai/nomi-v2/pull/612`;
		}
	});
	const clientFile: Record<Client, string> = {
		claude: 'Run once in your terminal',
		cursor: '.cursor/mcp.json',
		codex: '~/.codex/config.toml',
		antigravity: 'Antigravity → MCP servers → mcp_config.json',
		shell: 'Any shell or CI job, no MCP needed',
	};

	async function loadTokens() {
		loading = true;
		loadFailed = false;
		try {
			const res = await fetch('/api/agent-tokens');
			if (!res.ok) throw new Error();
			tokens = (await res.json()).tokens;
		} catch {
			loadFailed = true;
		} finally {
			loading = false;
		}
	}

	async function loadAutomation() {
		const res = await fetch('/api/settings/board-automation').catch(() => null);
		if (res?.ok) {
			const j = await res.json();
			automation = j.settings;
			webhookConfigured = j.webhookConfigured;
		}
	}

	onMount(() => {
		void loadTokens();
		void loadAutomation();
	});

	async function createToken(e: SubmitEvent) {
		e.preventDefault();
		nameError = '';
		creating = true;
		try {
			const res = await api<{ token: AgentToken; raw: string }>('POST', '/api/agent-tokens', { name: newName });
			fresh = { name: res.token.name, raw: res.raw };
			tokens = [res.token, ...tokens];
			newName = '';
		} catch (err) {
			if (err instanceof FieldErrors) nameError = err.errors.name ?? '';
		} finally {
			creating = false;
		}
	}

	async function revoke(id: number) {
		await api('DELETE', `/api/agent-tokens/${id}`, undefined, 'Token revoked. Agents using it are signed out.');
		tokens = tokens.filter((t) => t.id !== id);
		confirmRevoke = null;
	}

	async function copy(text: string, what: string) {
		await navigator.clipboard?.writeText(text);
		toast(`Copied ${what}`);
	}

	async function saveAutomation(patch: Partial<BoardAutomationSettings>) {
		if (!automation) return;
		savingAuto = true;
		try {
			const res = await api<{ settings: BoardAutomationSettings }>('PUT', '/api/settings/board-automation', patch, 'Board automation saved');
			automation = res.settings;
		} finally {
			savingAuto = false;
		}
	}
</script>

<div class="flex max-w-2xl flex-col gap-5">
	<section class="rounded-md border border-border bg-surface p-5">
		<div class="flex items-start gap-3">
			<span class="inline-flex size-10 shrink-0 items-center justify-center rounded-sm bg-accent-bg text-accent"><Bot size={18} /></span>
			<div class="min-w-0 flex-1">
				<h2 class="text-ui font-semibold">Your coding agents on the board</h2>
				<p class="mt-1 text-caption leading-relaxed text-text-2">
					Connect Claude Code, Cursor, Codex or Antigravity to Portal. When an agent starts a task it picks up the matching card (or creates one), moves it to
					<strong class="text-text">In Progress</strong>, links the PR (<strong class="text-text">Review</strong>), and the GitHub webhook moves it to
					<strong class="text-text">Done</strong> on merge.
				</p>
			</div>
		</div>

		<form onsubmit={createToken} class="mt-4 flex flex-wrap items-start gap-2">
			<div class="min-w-0 flex-1">
				<label for="agent-token-name" class="sr-only">Token name</label>
				<input
					id="agent-token-name"
					bind:value={newName}
					maxlength="80"
					placeholder="Name it after the agent and machine, e.g. Claude Code · MacBook"
					aria-invalid={nameError ? 'true' : undefined}
					aria-describedby={nameError ? 'agent-token-error' : undefined}
					class="h-8 w-full rounded-sm border border-border bg-bg px-3 text-ui outline-none focus:border-accent"
				/>
				{#if nameError}<p id="agent-token-error" class="mt-1 text-label text-danger">{nameError}</p>{/if}
			</div>
			<Button type="submit" label="Create token" iconStart={KeyRound} loading={creating} disabled={!newName.trim()} />
		</form>

		{#if fresh}
			<div class="mt-4 rounded-sm border border-accent/40 bg-accent-bg p-3" role="status">
				<p class="text-caption font-medium text-text">Copy the token for “{fresh.name}” now. Portal shows it only once.</p>
				<div class="mt-2 flex items-center gap-2">
					<code class="min-w-0 flex-1 truncate rounded-xs border border-border bg-bg px-2 py-1 font-mono text-label text-text">{fresh.raw}</code>
					<Button variant="secondary" label="Copy" iconStart={Copy} onclick={() => copy(fresh!.raw, 'token')} />
				</div>
				<p class="mt-2 text-label text-text-3">The setup snippets below already include it.</p>
			</div>
		{/if}

		<div class="mt-4 border-t border-border pt-4">
			<h3 class="text-caption font-medium text-text">Active tokens</h3>
			{#if loading}
				<p class="mt-2 text-caption text-text-3">Loading tokens…</p>
			{:else if loadFailed}
				<p class="mt-2 text-caption text-danger">Couldn’t load your tokens. <button type="button" class="underline" onclick={loadTokens}>Try again</button></p>
			{:else}
				<ul class="mt-2 flex flex-col divide-y divide-border rounded-sm border border-border">
					{#each tokens as t (t.id)}
						<li class="flex flex-wrap items-center gap-3 px-3 py-2.5 text-caption">
							<KeyRound size={14} class="shrink-0 text-text-3" />
							<div class="min-w-0 flex-1">
								<p class="truncate font-medium text-text">{t.name}</p>
								<p class="font-mono text-label text-text-3">{t.tokenPrefix}… · {t.lastUsedAt ? `used ${timeAgo(t.lastUsedAt)}` : 'never used'}</p>
							</div>
							{#if confirmRevoke === t.id}
								<span class="text-label text-text-2">Agents using it stop working.</span>
								<Button variant="danger" label="Revoke" onclick={() => revoke(t.id)} />
								<Button variant="ghost" label="Keep" onclick={() => (confirmRevoke = null)} />
							{:else}
								<Button variant="ghost-danger" label="Revoke" iconStart={Trash2} onclick={() => (confirmRevoke = t.id)} />
							{/if}
						</li>
					{:else}
						<li class="px-3 py-4 text-center text-caption text-text-3">No tokens yet. Create one per agent so you can revoke them one by one.</li>
					{/each}
				</ul>
			{/if}
		</div>
	</section>

	<section class="rounded-md border border-border bg-surface p-5">
		<h2 class="text-ui font-semibold">Connect an agent</h2>
		<p class="mt-1 text-caption text-text-3">One MCP server for every agent: <span class="font-mono text-text-2">{mcpUrl}</span></p>
		<div class="mt-4 flex flex-wrap gap-1 border-b border-border" role="tablist" aria-label="Agent">
			{#each [['claude', 'Claude Code'], ['cursor', 'Cursor'], ['codex', 'Codex'], ['antigravity', 'Antigravity'], ['shell', 'Shell / CI']] as [k, l] (k)}
				<button
					type="button"
					role="tab"
					aria-selected={client === k}
					onclick={() => (client = k as Client)}
					class={['-mb-px border-b-2 px-2.5 py-1.5 text-caption', client === k ? 'border-accent font-medium text-text' : 'border-transparent text-text-3 hover:text-text']}
				>
					{l}
				</button>
			{/each}
		</div>
		<div class="mt-3 flex items-center justify-between gap-2">
			<span class="font-mono text-label text-text-3">{clientFile[client]}</span>
			<Button variant="secondary" label="Copy" iconStart={Copy} onclick={() => copy(snippet, 'setup')} />
		</div>
		<pre class="mt-2 overflow-x-auto rounded-sm border border-border bg-bg p-3 font-mono text-label leading-relaxed text-text">{snippet}</pre>
		{#if !fresh}<p class="mt-2 text-label text-text-3">Replace <span class="font-mono">npt_YOUR_TOKEN</span> with a token from above.</p>{/if}
		<p class="mt-3 text-label text-text-3">
			This repo's AGENTS.md and CLAUDE.md already tell agents to call <span class="font-mono">nomi_start_task</span> first, so nobody has to remind them.
		</p>
	</section>

	{#if automation}
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex items-start gap-3">
				<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', webhookConfigured ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
					<GitPullRequest size={18} />
				</span>
				<div class="min-w-0 flex-1">
					<h2 class="text-ui font-semibold">Board automation</h2>
					<p class="mt-1 text-caption text-text-2">
						{#if webhookConfigured}
							<span class="inline-flex items-center gap-1 text-accent"><Check size={12} /> GitHub webhook connected.</span>
						{:else}
							<span class="text-warning">GitHub webhook not set up</span> (set <span class="font-mono">DESK_GITHUB_WEBHOOK_SECRET</span>). Merges won't move cards until it is.
						{/if}
					</p>
				</div>
			</div>
			<div class="mt-4 flex flex-col gap-3.5">
				<label class="flex cursor-pointer items-center justify-between gap-3">
					<span>
						<span class="block text-caption font-medium text-text">Track PRs that name no card</span>
						<span class="block text-label text-text-3">Links a PR into staging or release to the open card it clearly matches, or creates one in the default project.</span>
					</span>
					<input
						type="checkbox"
						class="size-4 accent-accent disabled:opacity-50"
						checked={automation.autoCreateUntrackedPr}
						disabled={!isAdmin || savingAuto}
						onchange={(e) => saveAutomation({ autoCreateUntrackedPr: e.currentTarget.checked })}
					/>
				</label>
				<label class="flex items-center justify-between gap-3 border-t border-border pt-3.5">
					<span>
						<span class="block text-caption font-medium text-text">Default project for new cards</span>
						<span class="block text-label text-text-3">Where agents and untracked PRs add a card when no project is named.</span>
					</span>
					<select
						class="h-8 rounded-sm border border-border bg-bg px-2 font-mono text-caption disabled:opacity-50"
						value={automation.defaultProjectKey}
						disabled={!isAdmin || savingAuto}
						onchange={(e) => saveAutomation({ defaultProjectKey: e.currentTarget.value })}
					>
						{#each projects.filter((p) => !p.archived) as p (p.id)}
							<option value={p.key}>{p.key} · {p.name}</option>
						{/each}
					</select>
				</label>
				<label class="flex cursor-pointer items-center justify-between gap-3 border-t border-border pt-3.5">
					<span>
						<span class="block text-caption font-medium text-text">Post merges to <span class="font-mono">#ship-log</span></span>
						<span class="block text-label text-text-3">One line per merged PR that moves a card to Done.</span>
					</span>
					<input
						type="checkbox"
						class="size-4 accent-accent disabled:opacity-50"
						checked={automation.postShipLogOnMerge}
						disabled={!isAdmin || savingAuto}
						onchange={(e) => saveAutomation({ postShipLogOnMerge: e.currentTarget.checked })}
					/>
				</label>
				{#if !isAdmin}<p class="text-label text-text-3">Only Portal admins can change board automation.</p>{/if}
			</div>
		</section>
	{/if}
</div>
