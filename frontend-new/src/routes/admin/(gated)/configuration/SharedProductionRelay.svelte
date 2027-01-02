<script lang="ts">
	import { RotateCcw, Server } from '@lucide/svelte';
	import { m } from '$lib/paraglide/messages';
	import type { SharedProductionRelayStatus } from '$lib/admin/api';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import Status from '$lib/ds/status/Status.svelte';

	const ENDPOINT = '/admin/configuration/relay-production';
	const POLL_MS = 3000;

	let { canManage }: { canManage: boolean } = $props();

	let status = $state<SharedProductionRelayStatus | null>(null);
	let unreadable = $state(false);
	let starting = $state(false);
	let refused = $state<string | null>(null);

	async function load() {
		const response = await fetch(ENDPOINT).catch(() => null);
		if (response?.ok) status = (await response.json()) as SharedProductionRelayStatus;
		unreadable = !response?.ok && !status;
	}

	async function start() {
		starting = true;
		refused = null;
		const response = await fetch(ENDPOINT, { method: 'POST' }).catch(() => null);
		const answer = (await response?.json().catch(() => null)) as SharedProductionRelayStatus | { error?: string } | null;
		if (response?.ok && answer && 'state' in answer) status = answer;
		else refused = (answer && 'error' in answer && answer.error) || m.admin_cfg_relay_dev_failed();
		starting = false;
	}

	$effect(() => {
		void load();
	});

	$effect(() => {
		if (status?.state !== 'creating') return;
		const id = setInterval(() => void load(), POLL_MS);
		return () => clearInterval(id);
	});

	const LOOK = {
		ready: { kind: 'live', label: m.admin_cfg_relay_dev_status_ready, action: m.admin_cfg_relay_dev_reprovision },
		creating: { kind: 'attention', label: m.admin_cfg_relay_dev_status_creating, action: m.admin_cfg_relay_dev_provisioning },
		failed: { kind: 'failed', label: m.admin_cfg_relay_dev_status_failed, action: m.admin_cfg_relay_dev_retry },
		not_provisioned: { kind: 'idle', label: m.admin_cfg_relay_dev_status_not_provisioned, action: m.admin_cfg_relay_dev_provision },
	} as const;

	const look = $derived(LOOK[status?.state ?? 'not_provisioned']);
	const missing = $derived(
		!status
			? null
			: !status.google_configured
				? m.admin_cfg_relay_production_needs_google()
				: !status.database_configured
					? m.admin_cfg_relay_production_needs_database()
					: !status.images_configured
						? m.admin_cfg_relay_dev_needs_images()
						: null,
	);
	const facts = $derived(
		[
			{ label: m.admin_cfg_relay_dev_url_label(), value: status?.url },
			{ label: m.admin_cfg_relay_dev_version_label(), value: status?.version },
			{ label: m.admin_cfg_relay_production_projects(), value: status?.url ? String(status.projects) : null },
			{ label: m.admin_cfg_relay_dev_step_label(), value: status?.step },
		].filter((fact) => fact.value),
	);
</script>

<div role="region" aria-label={m.admin_cfg_relay_production_title()} class="flex flex-col gap-3 border-t border-border pt-4" aria-busy={!status && !unreadable}>
	<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3 sm:flex-row sm:items-start sm:justify-between">
		<div class="flex min-w-0 flex-1 flex-col gap-1">
			<div class="flex flex-wrap items-center gap-2">
				<span class="text-ui font-medium text-text">{m.admin_cfg_relay_production_title()}</span>
				{#if status}
					<Status kind={look.kind} label={look.label()} small />
				{/if}
			</div>
			<p class="text-caption text-text-2">{m.admin_cfg_relay_production_desc()}</p>
			{#if facts.length > 0}
				<dl class="mt-2 grid gap-x-6 gap-y-1 text-caption sm:grid-cols-2">
					{#each facts as fact (fact.label)}
						<div class="min-w-0">
							<dt class="text-text-3">{fact.label}</dt>
							<dd class="truncate font-mono text-text" title={fact.value}>{fact.value}</dd>
						</div>
					{/each}
				</dl>
			{/if}
		</div>

		{#if unreadable}
			<Button label={m.admin_retry()} variant="secondary" iconStart={RotateCcw} onclick={() => void load()} />
		{:else if canManage}
			<Button
				label={look.action()}
				variant={status?.state === 'ready' ? 'secondary' : 'primary'}
				iconStart={Server}
				disabled={!status?.can_provision || status.state === 'creating' || starting}
				onclick={() => void start()}
			/>
		{/if}
	</div>

	{#if unreadable}
		<Notice kind="error" text={m.admin_cfg_relay_production_unreadable()} />
	{:else if missing}
		<Notice kind="info" text={missing} />
	{/if}
	{#if status?.state === 'failed' && status.error}
		<Notice kind="error" text={m.admin_cfg_relay_production_setup_failed()} detail={status.error} />
	{/if}
	{#if refused}
		<Notice kind="error" text={refused} />
	{/if}
</div>
