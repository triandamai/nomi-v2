<script lang="ts">
	import { onMount } from 'svelte';
	import { Check, Copy, RotateCcw, Server } from '@lucide/svelte';
	import { invalidateAll } from '$app/navigation';
	import { m } from '$lib/paraglide/messages';
	import type { GoogleSetupStatus, GoogleSetupStep } from '$lib/admin/api';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Dialog from '$lib/ds/overlays/Dialog.svelte';
	import Status from '$lib/ds/status/Status.svelte';

	const ENDPOINT = '/admin/configuration/google-setup';
	const POLL_MS = 4000;
	const COPIED_MS = 2000;

	let { canManage }: { canManage: boolean } = $props();

	let status = $state<GoogleSetupStatus | null>(null);
	let unreadable = $state(false);
	let starting = $state(false);
	let asking = $state(false);
	let refused = $state<string | null>(null);
	let size = $state('small');
	let registryKey = $state('');
	let copied = $state<'allow' | 'revoke' | null>(null);

	async function load() {
		const wasRunning = status?.state === 'running';
		const response = await fetch(ENDPOINT).catch(() => null);
		if (response?.ok) status = (await response.json()) as GoogleSetupStatus;
		unreadable = !response?.ok && !status;
		if (wasRunning) await invalidateAll();
	}

	async function start() {
		asking = false;
		starting = true;
		refused = null;
		const response = await fetch(ENDPOINT, {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ database: size, registry_key: registryKey }),
		}).catch(() => null);
		const answer = (await response?.json().catch(() => null)) as GoogleSetupStatus | { error?: string } | null;
		if (response?.ok && answer && 'state' in answer) {
			status = answer;
			registryKey = '';
		} else {
			refused = (answer && 'error' in answer && answer.error) || m.admin_google_setup_not_started();
		}
		starting = false;
	}

	async function copy(which: 'allow' | 'revoke', command: string) {
		await navigator.clipboard.writeText(command).catch(() => null);
		copied = which;
		setTimeout(() => (copied = null), COPIED_MS);
	}

	onMount(() => void load());

	$effect(() => {
		if (status?.state !== 'running') return;
		const id = setInterval(() => void load(), POLL_MS);
		return () => clearInterval(id);
	});

	const LOOK = {
		not_started: { kind: 'idle', label: m.admin_cfg_relay_production_not_set_up, action: m.admin_google_setup_action },
		running: { kind: 'attention', label: m.admin_cfg_relay_production_setting_up, action: m.admin_cfg_relay_production_setting_up },
		ready: { kind: 'live', label: m.admin_cfg_check_ready, action: m.admin_google_setup_again },
		failed: { kind: 'failed', label: m.admin_google_setup_stopped, action: m.admin_google_setup_continue },
	} as const;
	const STEPS: { id: GoogleSetupStep; label: () => string }[] = [
		{ id: 'address', label: m.admin_cfg_check_address },
		{ id: 'builds', label: m.admin_cfg_check_build },
		{ id: 'registry', label: m.admin_cfg_check_registry },
		{ id: 'database', label: m.admin_cfg_check_database },
		{ id: 'relay', label: m.admin_cfg_check_relay },
	];

	const look = $derived(LOOK[status?.state ?? 'not_started']);
	const reached = $derived(STEPS.findIndex((step) => step.id === status?.step));
	const stepState = (at: number) => {
		if (status?.state === 'ready' || (reached >= 0 && at < reached)) return { kind: 'live', label: m.admin_cfg_check_ready() } as const;
		if (at !== reached) return { kind: 'idle', label: m.admin_google_setup_waiting() } as const;
		return status?.state === 'failed'
			? ({ kind: 'failed', label: m.admin_google_setup_stopped() } as const)
			: ({ kind: 'attention', label: m.admin_google_setup_working() } as const);
	};
	const missing = $derived(
		!status
			? null
			: !status.google_configured
				? m.admin_google_setup_needs_google()
				: !status.cloudflare_configured
					? m.admin_google_setup_needs_cloudflare()
					: !status.relay_images_configured
						? m.admin_google_setup_needs_relay()
						: null,
	);
	const sizes = $derived([
		{ value: 'small', label: m.admin_google_setup_size_small() },
		{ value: 'standard', label: m.admin_google_setup_size_standard() },
	]);
	const canStart = $derived(!!status && !missing && status.state !== 'running' && !starting && (!status.needs_registry_key || registryKey.trim() !== ''));
</script>

{#snippet command(which: 'allow' | 'revoke', text: string)}
	<div class="flex flex-col gap-2 sm:flex-row sm:items-start">
		<pre
			class="max-h-24 min-w-0 flex-1 overflow-auto rounded-sm border border-border bg-bg p-3 font-mono text-label whitespace-pre-wrap break-all text-text-2"
			data-command={which}>{text}</pre>
		<Button
			label={copied === which ? m.admin_google_setup_copied() : m.admin_google_setup_copy()}
			variant="secondary"
			iconStart={copied === which ? Check : Copy}
			onclick={() => void copy(which, text)}
		/>
	</div>
{/snippet}

<section aria-label={m.admin_google_setup_title()} aria-busy={!status && !unreadable} class="flex flex-col gap-4 rounded-sm border border-border bg-surface p-4">
	<div class="flex flex-col gap-1">
		<div class="flex flex-wrap items-center gap-2">
			<h3 class="text-ui font-medium text-text">{m.admin_google_setup_title()}</h3>
			{#if status}
				<Status kind={look.kind} label={look.label()} small />
			{/if}
		</div>
		<p class="text-caption text-pretty text-text-2">{m.admin_google_setup_desc()}</p>
	</div>

	{#if unreadable}
		<Notice kind="error" text={m.admin_google_setup_unreadable()} />
		<div><Button label={m.admin_retry()} variant="secondary" iconStart={RotateCcw} onclick={() => void load()} /></div>
	{:else if missing}
		<Notice kind="info" text={missing} />
	{:else if status}
		{#if status.state !== 'not_started'}
			<ul aria-label={m.admin_google_setup_steps()} class="flex flex-col divide-y divide-border rounded-sm border border-border">
				{#each STEPS as step, at (step.id)}
					{@const now = stepState(at)}
					<li class="flex items-center justify-between gap-3 p-3">
						<span class="text-ui text-text">{step.label()}</span>
						<Status kind={now.kind} label={now.label} small />
					</li>
				{/each}
			</ul>
		{/if}
		{#if status.state === 'running'}
			<p class="text-caption text-text-2">{m.admin_google_setup_patience()}</p>
		{/if}
		{#if status.state === 'failed' && status.error}
			<Notice kind="error" text={m.admin_google_setup_failed()} detail={status.error} />
		{/if}

		{#if canManage && status.state !== 'running'}
			{#if status.state !== 'ready' && status.allow_command}
				<div class="flex flex-col gap-2">
					<p class="text-caption text-pretty text-text-2">{m.admin_google_setup_allow()}</p>
					{@render command('allow', status.allow_command)}
				</div>
			{/if}
			{#if status.state === 'ready' && status.revoke_command}
				<div class="flex flex-col gap-2">
					<p class="text-caption text-pretty text-text-2">{m.admin_google_setup_revoke()}</p>
					{@render command('revoke', status.revoke_command)}
				</div>
			{/if}
			{#if status.needs_registry_key || status.needs_database}
				<div class="grid gap-4 sm:grid-cols-2">
					{#if status.needs_registry_key}
						<TextField
							label={m.admin_google_setup_registry_key()}
							type="password"
							bind:value={registryKey}
							helper={m.admin_google_setup_registry_key_hint()}
							autocomplete="off"
							mono
						/>
					{/if}
					{#if status.needs_database}
						<Select label={m.admin_google_setup_size()} options={sizes} value={size} onchange={(next) => (size = next)} helper={m.admin_google_setup_size_hint()} />
					{/if}
				</div>
			{/if}
			{#if refused}
				<Notice kind="error" text={refused} />
			{/if}
			<div class="flex max-sm:flex-col sm:justify-end">
				<Button
					label={look.action()}
					variant={status.state === 'ready' ? 'secondary' : 'primary'}
					iconStart={Server}
					loading={starting}
					disabled={!canStart}
					onclick={() => (asking = true)}
				/>
			</div>
		{/if}
	{/if}
</section>

<Dialog bind:open={asking} title={m.admin_google_setup_confirm_title()} description={m.admin_google_setup_confirm_body()}>
	{#snippet actions()}
		<Button label={m.admin_cancel()} variant="ghost" onclick={() => (asking = false)} />
		<Button label={m.admin_google_setup_action()} variant="primary" onclick={() => void start()} />
	{/snippet}
</Dialog>
