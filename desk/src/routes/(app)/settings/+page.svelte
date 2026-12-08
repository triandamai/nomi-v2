<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		Bell,
		BellOff,
		Check,
		Cloud,
		GitPullRequest,
		Keyboard,
		Moon,
		PanelLeft,
		RefreshCw,
		Send,
		Sparkles,
		Sun,
		Unlink,
		Volume2,
	} from '@lucide/svelte';
	import Button from '$ds/actions/Button.svelte';
	import { SOUND_PRESETS } from '$lib/domain/notify';
	import type { ChatNotificationScope, ChatSoundPreset, PortalAiSettings } from '$lib/domain/types';
	import AgentSettings from '$lib/ui/AgentSettings.svelte';
	import PageHeader from '$lib/ui/PageHeader.svelte';
	import { chatUi, loadNotifyPrefs, saveNotifyPrefs } from '$lib/ui/chat/chat.svelte';
	import { playNotificationSound } from '$lib/ui/chat/notify-sound';
	import {
		disablePushOnThisDevice,
		enableBrowserAndPushNotifications,
		getCurrentPushSubscription,
		getNotificationPermission,
	} from '$lib/ui/chat/push-client';
	import { api, setDensity, toast, toggleSidebar, ui } from '$lib/ui/client.svelte';
	import { applyDeskTheme, themeState } from '$lib/ui/theme.svelte';

	type TabKey = 'notifications' | 'ai' | 'agents' | 'integrations' | 'appearance' | 'general';

	let { data } = $props();
	const pm = $derived(data.pm);
	const user = $derived(data.user);
	const isAdmin = $derived(user.role === 'admin');

	let tab = $state<TabKey>('notifications');
	let syncingPrs = $state(false);

	// Push & notification state
	let pushConfigured = $state(false);
	let vapidPublicKey = $state<string | null>(null);
	let subscribedCount = $state(0);
	let deviceSubscribed = $state(false);
	let permission = $state<NotificationPermission | 'unsupported'>('default');
	let pushBusy = $state(false);
	let dndStart = $state('');
	let dndEnd = $state('');

	// Admin Portal AI model state
	type GatewayModel = { id: string; label: string; provider: string; model_id: string; is_default: boolean };
	let aiLoading = $state(true);
	let aiConfigured = $state(false);
	let aiGatewayUrl = $state('');
	let aiDefaultModel = $state<{ provider: string; model_id: string } | null>(null);
	let aiModels = $state<GatewayModel[]>([]);
	let aiSettings = $state<PortalAiSettings>({ adminModelId: null, modelLabel: '', chatEnabled: true });
	let selectedModelId = $state<string>('');
	let chatAiEnabled = $state(true);
	let savingAi = $state(false);
	let testingAi = $state(false);
	let aiTestResult = $state<null | { ok: boolean; text: string }>(null);

	$effect(() => {
		const t = page.url.searchParams.get('tab') as TabKey | null;
		if (t && ['notifications', 'ai', 'agents', 'integrations', 'appearance', 'general'].includes(t)) {
			tab = t;
		}
		const g = page.url.searchParams.get('google');
		if (g === 'connected') {
			tab = 'integrations';
			toast('Google Drive connected');
		} else if (g === 'unconfigured') {
			tab = 'integrations';
			toast('Set GOOGLE_CLIENT_ID & GOOGLE_CLIENT_SECRET on the server to enable OAuth');
		} else if (g === 'denied') {
			tab = 'integrations';
			toast('Google authorization cancelled');
		} else if (g === 'error' || g === 'invalid') {
			tab = 'integrations';
			toast('Google connection failed. Try again.');
		}
	});

	async function loadPushState() {
		permission = getNotificationPermission();
		const [cfgRes, sub] = await Promise.all([
			fetch('/api/push/config')
				.then((r) => (r.ok ? r.json() : null))
				.catch(() => null),
			getCurrentPushSubscription(),
		]);
		if (cfgRes) {
			pushConfigured = Boolean(cfgRes.configured);
			vapidPublicKey = cfgRes.vapidPublicKey ?? null;
			subscribedCount = Number(cfgRes.subscribedCount ?? 0);
		}
		deviceSubscribed = Boolean(sub);
	}

	async function loadAiState() {
		aiLoading = true;
		try {
			const res = await fetch('/api/settings/ai');
			if (res.ok) {
				const j = (await res.json()) as {
					configured: boolean;
					gatewayUrl: string;
					settings: PortalAiSettings;
					defaultModel: { provider: string; model_id: string } | null;
					models: GatewayModel[];
				};
				aiConfigured = j.configured;
				aiGatewayUrl = j.gatewayUrl;
				aiDefaultModel = j.defaultModel;
				aiModels = j.models ?? [];
				aiSettings = j.settings;
				selectedModelId = j.settings.adminModelId ?? '';
				chatAiEnabled = j.settings.chatEnabled !== false;
			}
		} finally {
			aiLoading = false;
		}
	}

	onMount(() => {
		void loadNotifyPrefs().then(() => {
			dndStart = chatUi.notifyPrefs.dndStart ?? '';
			dndEnd = chatUi.notifyPrefs.dndEnd ?? '';
		});
		void loadPushState();
		void loadAiState();
	});

	async function pickSound(preset: ChatSoundPreset) {
		await saveNotifyPrefs({ soundPreset: preset, soundEnabled: preset !== 'off' });
		if (preset !== 'off') playNotificationSound(preset, { force: true });
		toast(preset === 'off' ? 'Notification sounds muted' : `Sound set to ${preset}`);
	}

	async function pickScope(scope: ChatNotificationScope) {
		await saveNotifyPrefs({ notifyScope: scope });
		toast('Notification scope updated');
	}

	async function toggleMuteActive() {
		await saveNotifyPrefs({ muteActiveChannel: !chatUi.notifyPrefs.muteActiveChannel });
	}

	async function saveQuietHours() {
		await saveNotifyPrefs({
			dndStart: dndStart.trim() || null,
			dndEnd: dndEnd.trim() || null,
		});
		toast(dndStart && dndEnd ? `Quiet hours saved (${dndStart}–${dndEnd} WIB)` : 'Quiet hours cleared');
	}

	async function enablePush() {
		pushBusy = true;
		try {
			const res = await enableBrowserAndPushNotifications(vapidPublicKey);
			permission = res.permission;
			if (res.permission === 'granted') {
				playNotificationSound(chatUi.notifyPrefs.soundPreset, { force: true });
				await loadPushState();
				toast(res.subscribed ? 'Background push enabled on this device' : 'Desktop notifications enabled');
			} else if (res.error) {
				toast(res.error);
			}
		} finally {
			pushBusy = false;
		}
	}

	async function disablePush() {
		pushBusy = true;
		try {
			await disablePushOnThisDevice();
			await loadPushState();
			toast('Background push disabled on this device');
		} finally {
			pushBusy = false;
		}
	}

	async function testPush() {
		pushBusy = true;
		try {
			playNotificationSound(chatUi.notifyPrefs.soundPreset, { force: true });
			const res = await fetch('/api/push/test', { method: 'POST' });
			const j = (await res.json().catch(() => ({}))) as { sent?: number; configured?: boolean };
			if (j.sent && j.sent > 0) {
				toast(`Sent test push to ${j.sent} device${j.sent === 1 ? '' : 's'}`);
			} else if (permission === 'granted' && 'Notification' in window) {
				new Notification('Nomi Portal', { body: 'Desktop notifications & sound are active.', icon: '/favicon.svg' });
				toast('Sent local desktop test notification');
			} else {
				toast('Enable browser notifications first to preview OS alerts.');
			}
		} finally {
			pushBusy = false;
		}
	}

	async function saveAiConfig() {
		if (!isAdmin) return;
		savingAi = true;
		aiTestResult = null;
		try {
			const picked = aiModels.find((m) => m.id === selectedModelId);
			const modelLabel = picked ? `${picked.label} (${picked.provider}/${picked.model_id})` : '';
			const res = await fetch('/api/settings/ai', {
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					adminModelId: selectedModelId || null,
					modelLabel,
					chatEnabled: chatAiEnabled,
				}),
			});
			if (!res.ok) {
				const err = (await res.json().catch(() => ({}))) as { message?: string };
				toast(err.message ?? 'Could not save Portal AI settings.');
				return;
			}
			const j = (await res.json()) as { settings: PortalAiSettings };
			aiSettings = j.settings;
			toast('Portal AI settings saved');
		} finally {
			savingAi = false;
		}
	}

	async function testAiModel() {
		if (!isAdmin) return;
		testingAi = true;
		aiTestResult = null;
		try {
			const res = await fetch('/api/settings/ai', { method: 'POST' });
			const j = (await res.json().catch(() => ({}))) as {
				ok?: boolean;
				provider?: string;
				modelId?: string;
				latencyMs?: number;
				reply?: string;
				message?: string;
			};
			if (!res.ok) {
				aiTestResult = { ok: false, text: j.message ?? 'Model test failed.' };
				return;
			}
			aiTestResult = {
				ok: true,
				text: `${j.provider}/${j.modelId} responded in ${j.latencyMs}ms: “${j.reply}”`,
			};
		} finally {
			testingAi = false;
		}
	}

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
</script>

<PageHeader title="Settings" sub="Manage notifications, Portal AI model, coding agents, Google Drive, appearance, and account preferences." />

<div class="mb-6 flex items-center gap-1 overflow-x-auto border-b border-border">
	{#each [
		['notifications', 'Notifications & Sound'],
		['ai', 'Nomi AI Model'],
		['agents', 'Agents & MCP'],
		['integrations', 'Google Drive & GitHub'],
		['appearance', 'Appearance & Layout'],
		['general', 'Profile & Shortcuts'],
	] as [k, l] (k)}
		<button
			type="button"
			onclick={() => (tab = k as TabKey)}
			class={[
				'-mb-px shrink-0 border-b-2 px-3 py-2 text-caption transition-colors',
				tab === k ? 'border-accent font-medium text-text' : 'border-transparent text-text-3 hover:text-text',
			]}
		>
			{l}
		</button>
	{/each}
</div>

{#if tab === 'notifications'}
	<div class="flex max-w-2xl flex-col gap-5">
		<!-- Sound Presets -->
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex flex-wrap items-start justify-between gap-3">
				<div class="flex items-start gap-3">
					<span class="inline-flex size-10 shrink-0 items-center justify-center rounded-sm bg-accent-bg text-accent">
						<Volume2 size={18} strokeWidth={1.75} />
					</span>
					<div>
						<h2 class="text-ui font-semibold">Chat notification sound</h2>
						<p class="mt-1 text-caption text-text-2">Plays a crisp Slack-style sound when new messages, DMs, or <span class="font-mono">@mentions</span> arrive.</p>
					</div>
				</div>
				<Button
					variant="secondary"
					iconStart={Volume2}
					label="Play test"
					disabled={chatUi.notifyPrefs.soundPreset === 'off'}
					onclick={() => playNotificationSound(chatUi.notifyPrefs.soundPreset, { force: true })}
				/>
			</div>

			<div class="mt-4 grid gap-2.5 sm:grid-cols-2">
				{#each SOUND_PRESETS as preset (preset.id)}
					{@const active = chatUi.notifyPrefs.soundPreset === preset.id}
					<button
						type="button"
						onclick={() => pickSound(preset.id)}
						class={[
							'flex items-start justify-between gap-2 rounded-sm border p-3 text-left transition-colors',
							active ? 'border-accent bg-accent-bg/20' : 'border-border bg-bg hover:border-border-strong',
						]}
					>
						<div>
							<p class="text-caption font-semibold text-text">{preset.label}</p>
							<p class="mt-0.5 text-label text-text-3">{preset.description}</p>
						</div>
						{#if active}<Check size={14} class="mt-0.5 shrink-0 text-accent" />{/if}
					</button>
				{/each}
			</div>

			<div class="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-4">
				<div>
					<p class="text-caption font-medium text-text">Notify me for</p>
					<p class="text-label text-text-3">Applies to sound, in-app banners, and background push alerts.</p>
				</div>
				<div class="inline-flex rounded-sm border border-border bg-bg p-0.5 text-caption">
					{#each [
						['all', 'All messages'],
						['mentions_dms', 'DMs & @mentions'],
						['nothing', 'Paused'],
					] as [k, l] (k)}
						<button
							type="button"
							onclick={() => pickScope(k as ChatNotificationScope)}
							class={['rounded-xs px-2.5 py-1 transition-colors', chatUi.notifyPrefs.notifyScope === k ? 'bg-surface-2 font-medium text-text' : 'text-text-3 hover:text-text']}
						>
							{l}
						</button>
					{/each}
				</div>
			</div>

			<label class="mt-4 flex cursor-pointer items-center justify-between gap-3 border-t border-border pt-4">
				<div>
					<p class="text-caption font-medium text-text">Silence sound while viewing the active channel</p>
					<p class="text-label text-text-3">Avoids chimes when your tab is focused right on the conversation.</p>
				</div>
				<input
					type="checkbox"
					checked={chatUi.notifyPrefs.muteActiveChannel}
					onchange={toggleMuteActive}
					class="size-4 accent-accent"
				/>
			</label>
		</section>

		<!-- Browser & Mobile Push -->
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex items-start gap-3">
				<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', permission === 'granted' ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
					{#if permission === 'denied'}<BellOff size={18} />{:else}<Bell size={18} />{/if}
				</span>
				<div class="min-w-0 flex-1">
					<h2 class="text-ui font-semibold">Desktop &amp; mobile lock-screen push</h2>
					<p class="mt-1 text-caption leading-relaxed text-text-2">
						Receive OS notifications when Portal is in a background tab, and true lock-screen Web Push even when your browser is closed.
					</p>
				</div>
			</div>

			<div class="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-sm border border-border bg-bg px-4 py-3">
				<div class="text-caption">
					{#if permission === 'denied'}
						<span class="text-danger">Notifications blocked in browser settings.</span> Allow notifications for this site to enable alerts.
					{:else if permission === 'granted'}
						<span class="font-medium text-accent">Allowed on this browser.</span>
						{#if pushConfigured}
							<span class="text-text-3"> · {subscribedCount} subscribed device{subscribedCount === 1 ? '' : 's'}.</span>
						{:else}
							<span class="text-text-3"> · Set <span class="font-mono">VAPID_PUBLIC_KEY</span> &amp; <span class="font-mono">VAPID_PRIVATE_KEY</span> on server for closed-tab push.</span>
						{/if}
					{:else}
						<span class="text-text-3">Not enabled on this device yet.</span>
					{/if}
				</div>
				<div class="flex items-center gap-2">
					{#if deviceSubscribed}
						<Button variant="secondary" label="Disable on device" disabled={pushBusy} onclick={disablePush} />
					{:else}
						<Button iconStart={Bell} label={pushBusy ? 'Enabling…' : 'Enable on this device'} disabled={pushBusy || permission === 'denied'} onclick={enablePush} />
					{/if}
					<Button variant="secondary" iconStart={Send} label="Test alert" disabled={pushBusy} onclick={testPush} />
				</div>
			</div>

			<p class="mt-3 text-label text-text-3">
				<strong class="text-text-2">iPhone / Android tip:</strong> Open <span class="font-mono">portal.nomi.build</span> in Safari/Chrome → tap <strong class="text-text-2">Share → Add to Home Screen</strong>, then launch Nomi Portal from your home screen and click <strong class="text-text-2">Enable on this device</strong> for mobile push notifications.
			</p>
		</section>

		<!-- Quiet Hours -->
		<section class="rounded-md border border-border bg-surface p-5">
			<h2 class="text-ui font-semibold">Quiet hours (WIB · Asia/Jakarta)</h2>
			<p class="mt-1 text-caption text-text-3">Pause sounds and push alerts automatically overnight (leave empty to receive alerts anytime).</p>
			<div class="mt-4 flex flex-wrap items-end gap-3">
				<div>
					<label for="dnd-start" class="mb-1 block text-label text-text-3">From</label>
					<input id="dnd-start" type="time" bind:value={dndStart} class="rounded-sm border border-border bg-bg px-2.5 py-1.5 font-mono text-caption outline-none focus:border-accent" />
				</div>
				<div>
					<label for="dnd-end" class="mb-1 block text-label text-text-3">Until</label>
					<input id="dnd-end" type="time" bind:value={dndEnd} class="rounded-sm border border-border bg-bg px-2.5 py-1.5 font-mono text-caption outline-none focus:border-accent" />
				</div>
				<Button variant="secondary" label="Save quiet hours" onclick={saveQuietHours} />
				{#if dndStart || dndEnd}
					<button
						type="button"
						onclick={() => {
							dndStart = '';
							dndEnd = '';
							void saveQuietHours();
						}}
						class="h-8 px-2 text-caption text-text-3 hover:text-text"
					>
						Clear
					</button>
				{/if}
			</div>
		</section>
	</div>
{:else if tab === 'ai'}
	<div class="flex max-w-2xl flex-col gap-5">
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex items-start gap-3">
				<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', aiConfigured ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
					<Sparkles size={18} strokeWidth={1.75} />
				</span>
				<div class="min-w-0 flex-1">
					<h2 class="text-ui font-semibold">Nomi AI model for Portal</h2>
					<p class="mt-1 text-caption leading-relaxed text-text-2">
						Choose which model configured in <strong class="text-text">Nomi Admin</strong> powers both the <strong class="text-text">Ask Nomi</strong> assistant and <span class="font-mono">@nomi</span> mentions inside Team Chat. Provider keys never leave the backend.
					</p>
				</div>
			</div>

			{#if aiLoading}
				<p class="mt-4 text-caption text-text-3">Loading configured models…</p>
			{:else}
				<div class="mt-4 space-y-4 rounded-sm border border-border bg-bg p-4">
					<div class="flex flex-wrap items-center justify-between gap-2 text-caption">
						<span class="text-text-3">Gateway status</span>
						{#if aiConfigured}
							<span class="inline-flex items-center gap-1.5 font-mono text-label text-accent">
								<Check size={12} /> Connected ({aiGatewayUrl})
							</span>
						{:else}
							<span class="font-mono text-label text-warning">Not connected (set NOMI_API_URL &amp; NOMI_SUPPORT_KEY)</span>
						{/if}
					</div>

					<div>
						<label for="portal-ai-model" class="mb-1.5 block text-caption font-medium text-text">Active Portal model</label>
						{#if isAdmin}
							<select
								id="portal-ai-model"
								bind:value={selectedModelId}
								class="w-full rounded-sm border border-border bg-surface px-3 py-2 text-ui text-text outline-none focus:border-accent"
							>
								<option value="">
									Use Nomi Admin default{aiDefaultModel ? ` (${aiDefaultModel.provider}/${aiDefaultModel.model_id})` : ''}
								</option>
								{#each aiModels as m (m.id)}
									<option value={m.id}>
										{m.label} — {m.provider}/{m.model_id}{m.is_default ? ' (Default)' : ''}
									</option>
								{/each}
							</select>
							{#if aiConfigured && aiModels.length === 0}
								<p class="mt-1.5 text-label text-text-3">
									No extra models returned yet — add models in Nomi Admin → Models (or deploy the latest backend for <span class="font-mono">/api/support/v1/llm/models</span>).
								</p>
							{/if}
						{:else}
							<p class="rounded-sm border border-border bg-surface px-3 py-2 font-mono text-caption text-text-2">
								{aiSettings.modelLabel || (aiDefaultModel ? `${aiDefaultModel.provider}/${aiDefaultModel.model_id} (Nomi Admin default)` : 'Nomi Admin default')}
							</p>
							<p class="mt-1 text-label text-text-3">Only Portal admins can change the active AI model.</p>
						{/if}
					</div>

					<label class="flex cursor-pointer items-center justify-between gap-3 border-t border-border pt-3.5">
						<div>
							<p class="text-caption font-medium text-text">Allow <span class="font-mono">@nomi</span> mentions in Team Chat</p>
							<p class="text-label text-text-3">Teammates can tag <span class="font-mono">@nomi</span> in any channel or thread to summarize discussions, check Wiki/Brain, or triage work.</p>
						</div>
						<input
							type="checkbox"
							bind:checked={chatAiEnabled}
							disabled={!isAdmin}
							class="size-4 accent-accent disabled:opacity-50"
						/>
					</label>

					{#if isAdmin}
						<div class="flex flex-wrap items-center gap-2 border-t border-border pt-3.5">
							<Button label={savingAi ? 'Saving…' : 'Save AI settings'} disabled={savingAi} onclick={saveAiConfig} />
							<Button variant="secondary" iconStart={Sparkles} label={testingAi ? 'Testing…' : 'Test model'} disabled={testingAi || !aiConfigured} onclick={testAiModel} />
						</div>
					{/if}

					{#if aiTestResult}
						<p class={['rounded-sm border px-3 py-2 text-caption', aiTestResult.ok ? 'border-accent/50 bg-accent-bg/20 text-text' : 'border-danger/50 bg-danger-bg/20 text-danger']}>
							{aiTestResult.text}
						</p>
					{/if}
				</div>
			{/if}
		</section>
	</div>
{:else if tab === 'agents'}
	<AgentSettings {isAdmin} projects={pm.projects} />
{:else if tab === 'integrations'}
	<div class="flex max-w-2xl flex-col gap-5">
		<section class="rounded-md border border-border bg-surface p-5">
			<div class="flex flex-wrap items-start justify-between gap-4">
				<div class="flex items-start gap-3">
					<span class={['inline-flex size-10 shrink-0 items-center justify-center rounded-sm', pm.google.connected ? 'bg-accent-bg text-accent' : 'bg-surface-2 text-text-2']}>
						<Cloud size={20} strokeWidth={1.75} />
					</span>
					<div>
						<h2 class="text-ui font-semibold">Google Drive (Personal Gmail &amp; Google Accounts)</h2>
						<p class="mt-1 text-caption leading-relaxed text-text-2">
							Connect your personal <span class="font-mono">@gmail.com</span> (or any Google account) to upload documents into your Drive, create Google Docs / Sheets / Slides in 1 click, and share them smoothly across Projects and Chat.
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
							Not connected yet. Uses least-privilege <span class="font-mono">drive.file</span> scope (only files created or uploaded through Portal).
						{:else}
							Server OAuth env vars (<span class="font-mono">GOOGLE_CLIENT_ID</span>, <span class="font-mono">GOOGLE_CLIENT_SECRET</span>) are not set yet. Direct Drive/Docs/Sheets/Slides URL linking still works everywhere.
						{/if}
					</div>
					<a
						href="/api/auth/google/connect?next=/settings?tab=integrations"
						class="inline-flex h-8 items-center gap-1.5 rounded-sm bg-accent px-3 text-caption font-medium text-accent-ink hover:opacity-90"
					>
						<Cloud size={14} /> Connect Google Account
					</a>
				{/if}
			</div>

			<div class="mt-4 rounded-sm border border-border/70 bg-bg/60 p-3.5 text-caption text-text-3">
				<p class="font-medium text-text-2">Admin setup (Personal Gmail / External OAuth):</p>
				<ol class="mt-1.5 list-decimal space-y-1 pl-4">
					<li>In Google Cloud Console → OAuth consent screen, choose <strong class="text-text">External</strong> and add your team's personal <span class="font-mono">@gmail.com</span> addresses under <strong class="text-text">Test users</strong>.</li>
					<li>Enable the <strong class="text-text">Google Drive API</strong>, create an OAuth 2.0 Web Client, and add redirect URI <span class="font-mono">https://portal.nomi.build/api/auth/google/callback</span>.</li>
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
			<h2 class="text-ui font-semibold">List density &amp; sidebar</h2>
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
