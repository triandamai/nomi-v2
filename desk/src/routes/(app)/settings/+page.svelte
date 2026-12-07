<script lang="ts">
	import { page } from '$app/state';
	import { Check, Cloud, GitPullRequest, Keyboard, Moon, PanelLeft, RefreshCw, Sun, Unlink } from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import { api, setDensity, toast, toggleSidebar, ui } from '$lib/ui/client.svelte';
	import { applyDeskTheme, themeState } from '$lib/ui/theme.svelte';

	let { data } = $props();
	const pm = $derived(data.pm);
	const user = $derived(data.user);

	let tab = $state<'general' | 'appearance' | 'integrations'>('integrations');
	let syncingPrs = $state(false);

	async function syncPrs() {
		if (syncingPrs) return;
		syncingPrs = true;
		try {
			const res = await api<{ scanned: number; matched: number; updated: number }>('POST', '/api/github/sync');
			toast(res.updated ? `Synced ${res.updated} issue${res.updated === 1 ? '' : 's'} from ${res.scanned} PRs` : `Scanned ${res.scanned} PRs · already up to date`);
		} finally {
			syncingPrs = false;
		}
	}

	$effect(() => {
		const g = page.url.searchParams.get('google');
		if (g === 'connected') toast('Google Drive connected');
		else if (g === 'unconfigured') toast('Set GOOGLE_CLIENT_ID & GOOGLE_CLIENT_SECRET on the server to enable OAuth');
		else if (g === 'denied') toast('Google authorization cancelled');
		else if (g === 'error' || g === 'invalid') toast('Google connection failed. Try again.');
	});
</script>

<PageHeader title="Settings" sub="Manage your Nomi Portal preferences, appearance, and connected Google Drive account." />

<div class="mb-6 flex items-center gap-1 border-b border-border">
	{#each [
		['integrations', 'Google Drive & Accounts'],
		['appearance', 'Appearance & Layout'],
		['general', 'Profile & Shortcuts'],
	] as [k, l] (k)}
		<button
			type="button"
			onclick={() => (tab = k as typeof tab)}
			class={[
				'-mb-px border-b-2 px-3 py-2 text-caption transition-colors',
				tab === k ? 'border-accent font-medium text-text' : 'border-transparent text-text-3 hover:text-text',
			]}
		>
			{l}
		</button>
	{/each}
</div>

{#if tab === 'integrations'}
	<div class="flex max-w-2xl flex-col gap-5">
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex flex-wrap items-start justify-between gap-4">
				<div class="flex items-start gap-3">
					<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', pm.google.connected ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
						<Cloud size={20} strokeWidth={1.75} />
					</span>
					<div>
						<h2 class="text-ui font-semibold">Google Drive (Per-Member Storage)</h2>
						<p class="mt-1 text-caption leading-relaxed text-text-2">
							Connect your <span class="font-mono">@nomi.build</span> Google account to upload files directly into your own Drive, create new Google Docs / Sheets / Slides in 1 click, and remove files from Project <span class="font-medium">Files</span> or Issue Drawers.
						</p>
					</div>
				</div>
			</div>

			<div class="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-sm border border-border bg-bg px-4 py-3">
				{#if pm.google.connected}
					<div class="flex items-center gap-2 text-caption">
						<Check size={14} class="text-accent" />
						<span>Connected as <strong class="font-medium text-text">{pm.google.googleEmail}</strong></span>
					</div>
					<Button
						variant="secondary"
						iconStart={Unlink}
						label="Disconnect"
						onclick={() => api('POST', '/api/auth/google/disconnect', undefined, 'Disconnected Google Drive')}
					/>
				{:else}
					<div class="text-caption text-text-3">
						{#if pm.google.configured}
							Not connected yet. Uses least-privilege <span class="font-mono">drive.file</span> scope.
						{:else}
							Server OAuth env vars (<span class="font-mono">GOOGLE_CLIENT_ID</span>, <span class="font-mono">GOOGLE_CLIENT_SECRET</span>) are not set yet. Direct Drive/Docs/Sheets/Slides URL linking still works everywhere.
						{/if}
					</div>
					<a
						href="/api/auth/google/connect?next=/settings"
						class="inline-flex h-8 items-center gap-1.5 rounded-sm bg-accent px-3 text-caption font-medium text-accent-ink hover:opacity-90"
					>
						<Cloud size={14} /> Connect Google Account
					</a>
				{/if}
			</div>

			<div class="mt-4 rounded-sm border border-border/70 bg-bg/60 p-3.5 text-caption text-text-3">
				<p class="font-medium text-text-2">Admin setup (Google Workspace Internal OAuth):</p>
				<ol class="mt-1.5 list-decimal space-y-1 pl-4">
					<li>Create an <strong class="text-text">Internal</strong> OAuth 2.0 Web Client in Google Cloud Console (no Google review needed for <span class="font-mono">@nomi.build</span>).</li>
					<li>Enable the <strong class="text-text">Google Drive API</strong> and add redirect URI <span class="font-mono">/api/auth/google/callback</span>.</li>
					<li>Set <span class="font-mono">GOOGLE_CLIENT_ID</span>, <span class="font-mono">GOOGLE_CLIENT_SECRET</span>, and <span class="font-mono">DESK_TOKEN_SECRET</span> on Portal deployment.</li>
				</ol>
			</div>
		</section>

		<!-- Smart GitHub PR Sync -->
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex items-start gap-3">
				<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', pm.githubSyncConfigured ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
					<GitPullRequest size={20} strokeWidth={1.75} />
				</span>
				<div>
					<h2 class="text-ui font-semibold">Smart GitHub PR ↔ Issue Auto-Sync</h2>
					<p class="mt-1 text-caption leading-relaxed text-text-2">
						Zero manual linking. Mention any issue key (like <span class="font-mono">KAN-44</span>) in your Git branch name, PR title, or PR body (<span class="font-mono">Closes KAN-44</span>) and Portal automatically links the PR and advances status (<span class="font-mono">Draft → In Progress</span>, <span class="font-mono">Open → Review</span>, <span class="font-mono">Merged → Done</span>).
					</p>
				</div>
			</div>

			<div class="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-sm border border-border bg-bg px-4 py-3">
				<div class="text-caption text-text-3">
					{#if pm.githubSyncConfigured}
						<span class="text-accent">GitHub token connected.</span> Click Sync anytime or enable the real-time webhook below.
					{:else}
						Set <span class="font-mono">DESK_GITHUB_TOKEN</span> (with Pull requests: Read) to enable 1-click PR backfill, or configure the real-time webhook below.
					{/if}
				</div>
				<Button variant="secondary" iconStart={RefreshCw} label={syncingPrs ? 'Syncing…' : 'Sync PRs now'} disabled={syncingPrs} onclick={syncPrs} />
			</div>

			<div class="mt-4 rounded-sm border border-border/70 bg-bg/60 p-3.5 text-caption text-text-3">
				<p class="font-medium text-text-2">Real-time GitHub Webhook (optional, instant sync):</p>
				<ol class="mt-1.5 list-decimal space-y-1 pl-4">
					<li>In GitHub Repo → Settings → Webhooks → Add webhook: Payload URL <span class="font-mono">https://portal.nomi.build/api/webhooks/github</span>, Content type <span class="font-mono">application/json</span>.</li>
					<li>Subscribe to <strong class="text-text">Pull requests</strong> events and set the same secret in <span class="font-mono">DESK_GITHUB_WEBHOOK_SECRET</span>.</li>
				</ol>
			</div>
		</section>
	</div>
{:else if tab === 'appearance'}
	<div class="flex max-w-2xl flex-col gap-6">
		<section class="rounded-md border border-border bg-surface p-5">
			<h2 class="text-ui font-semibold">Theme</h2>
			<p class="mt-1 text-caption text-text-3">Nomi Portal follows Nomi’s warm editorial surfaces with Mint accent restraint in both themes.</p>
			<div class="mt-4 grid gap-3 sm:grid-cols-2">
				<button
					type="button"
					onclick={() => applyDeskTheme('light')}
					class={[
						'flex items-center gap-3 rounded-md border p-4 text-left transition-colors',
						themeState.current === 'light' ? 'border-accent bg-accent-bg/20' : 'border-border bg-bg hover:border-border-strong',
					]}
				>
					<Sun size={18} />
					<div>
						<p class="text-ui font-medium">Light</p>
						<p class="text-caption text-text-3">Warm paper surfaces</p>
					</div>
				</button>
				<button
					type="button"
					onclick={() => applyDeskTheme('dark')}
					class={[
						'flex items-center gap-3 rounded-md border p-4 text-left transition-colors',
						themeState.current === 'dark' ? 'border-accent bg-accent-bg/20' : 'border-border bg-bg hover:border-border-strong',
					]}
				>
					<Moon size={18} />
					<div>
						<p class="text-ui font-medium">Dark</p>
						<p class="text-caption text-text-3">Obsidian neutral surfaces</p>
					</div>
				</button>
			</div>
		</section>

		<section class="rounded-md border border-border bg-surface p-5">
			<h2 class="text-ui font-semibold">List density & sidebar</h2>
			<div class="mt-4 flex flex-wrap items-center justify-between gap-4 border-b border-border pb-4">
				<div>
					<p class="text-ui font-medium">Issue row density</p>
					<p class="text-caption text-text-3">Switch between breathable rows and compact high-density scanning.</p>
				</div>
				<div class="inline-flex rounded-sm border border-border bg-bg p-0.5 text-caption">
					<button type="button" onclick={() => setDensity('comfortable')} class={['rounded-xs px-3 py-1', ui.density === 'comfortable' ? 'bg-surface-2 font-medium text-text' : 'text-text-3']}>Comfortable</button>
					<button type="button" onclick={() => setDensity('compact')} class={['rounded-xs px-3 py-1', ui.density === 'compact' ? 'bg-surface-2 font-medium text-text' : 'text-text-3']}>Compact</button>
				</div>
			</div>
			<div class="mt-4 flex flex-wrap items-center justify-between gap-4">
				<div>
					<p class="text-ui font-medium">Collapsible sidebar</p>
					<p class="text-caption text-text-3">Press <kbd class="font-mono">[</kbd> anywhere to collapse or expand the navigation rail.</p>
				</div>
				<Button variant="secondary" iconStart={PanelLeft} label={ui.sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'} onclick={toggleSidebar} />
			</div>
		</section>
	</div>
{:else}
	<div class="flex max-w-2xl flex-col gap-5">
		<section class="rounded-md border border-border bg-surface p-5">
			<h2 class="text-ui font-semibold">Account</h2>
			<dl class="mt-3 grid grid-cols-[120px_minmax(0,1fr)] gap-y-2 text-caption">
				<dt class="text-text-3">Name</dt>
				<dd class="font-medium text-text">{user.name}</dd>
				<dt class="text-text-3">Email</dt>
				<dd class="font-mono text-text-2">{user.email}</dd>
				<dt class="text-text-3">Role</dt>
				<dd class="text-text-2">{user.role}{user.isFounder ? ' · Founder' : ''}</dd>
				<dt class="text-text-3">Wiki editing</dt>
				<dd class="text-text-2">{user.canEditWiki ? 'Enabled' : 'Read-only'}</dd>
			</dl>
		</section>

		<section class="flex items-center justify-between rounded-md border border-border bg-surface p-5">
			<div>
				<h2 class="text-ui font-semibold">Keyboard shortcuts</h2>
				<p class="mt-0.5 text-caption text-text-3">Navigate Nomi Portal without touching the mouse.</p>
			</div>
			<Button variant="secondary" iconStart={Keyboard} label="View shortcuts (?)" onclick={() => (ui.shortcuts = true)} />
		</section>
	</div>
{/if}
