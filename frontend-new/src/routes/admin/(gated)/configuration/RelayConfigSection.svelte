<script lang="ts">
	import { Server } from '@lucide/svelte';
	import { enhance } from '$app/forms';
	import { m } from '$lib/paraglide/messages';
	import type { ConfigField, ConfigSection, SharedDevRelayStatus } from '$lib/admin/api';
	import { fieldLabel, sectionLabel } from '$lib/admin/configuration';
	import FormSection from '$lib/ds/admin/FormSection.svelte';
	import Notice from '$lib/ds/admin/Notice.svelte';
	import SecretField from '$lib/ds/admin/SecretField.svelte';
	import Select from '$lib/ds/admin/Select.svelte';
	import Button from '$lib/ds/actions/Button.svelte';
	import TextField from '$lib/ds/inputs/TextField.svelte';
	import Status from '$lib/ds/status/Status.svelte';
	import SharedProductionRelay from './SharedProductionRelay.svelte';

	type Feedback = { ok: true; detail?: string } | { ok: false; detail?: string } | null;

	type Props = {
		section: ConfigSection;
		canManage: boolean;
		sharedDevRelay: SharedDevRelayStatus | null;
		feedback: Feedback;
		provisionFeedback: Feedback;
	};
	let { section, canManage, sharedDevRelay, feedback, provisionFeedback }: Props = $props();

	const label = $derived(sectionLabel(section.name));
	let liveStatus = $state<SharedDevRelayStatus | null>(null);
	const status = $derived(liveStatus ?? sharedDevRelay);

	$effect(() => {
		liveStatus = sharedDevRelay;
	});

	$effect(() => {
		if (status?.state !== 'creating') return;
		let cancelled = false;
		const poll = async () => {
			try {
				const res = await fetch('/admin/configuration/relay-dev');
				if (!res.ok || cancelled) return;
				const next = (await res.json()) as SharedDevRelayStatus;
				if (!cancelled) liveStatus = next;
			} catch {
				return;
			}
		};
		const id = setInterval(() => void poll(), 3000);
		return () => {
			cancelled = true;
			clearInterval(id);
		};
	});

	const statusKind = $derived<'live' | 'attention' | 'failed' | 'idle'>(
		status?.state === 'ready'
			? 'live'
			: status?.state === 'creating'
				? 'attention'
				: status?.state === 'failed'
					? 'failed'
					: 'idle',
	);

	const statusLabel = $derived(
		status?.state === 'ready'
			? m.admin_cfg_relay_dev_status_ready()
			: status?.state === 'creating'
				? m.admin_cfg_relay_dev_status_creating()
				: status?.state === 'failed'
					? m.admin_cfg_relay_dev_status_failed()
					: m.admin_cfg_relay_dev_status_not_provisioned(),
	);

	const provisionLabel = $derived(
		status?.state === 'creating'
			? m.admin_cfg_relay_dev_provisioning()
			: status?.state === 'failed'
				? m.admin_cfg_relay_dev_retry()
				: status?.state === 'ready'
					? m.admin_cfg_relay_dev_reprovision()
					: m.admin_cfg_relay_dev_provision(),
	);

	const source = (field: ConfigField) =>
		field.source === 'saved'
			? m.admin_config_from_saved()
			: field.source === 'environment'
				? m.admin_config_from_env({ env: field.env ?? '' })
				: m.admin_config_from_none();

	const secretStatus = (field: ConfigField) =>
		field.source === 'saved'
			? m.admin_config_secret_saved()
			: field.source === 'environment'
				? m.admin_config_secret_env({ env: field.env ?? '' })
				: m.admin_config_secret_none();
</script>

{#snippet footer()}
	<Button label={m.admin_save()} variant="inverse" type="submit" />
{/snippet}

<form method="POST" action="?/save" use:enhance={() => ({ update }) => update({ reset: false })}>
	<input type="hidden" name="section" value={section.name} />
	<FormSection title={label.title} description={label.description} footer={canManage ? footer : undefined}>
		{#snippet aside()}
			{#if status}
				<Status kind={statusKind} label={statusLabel} />
			{/if}
		{/snippet}

		<div class="grid gap-4 sm:grid-cols-2">
			{#each section.fields as field (field.name)}
				{#if field.kind === 'secret'}
					<SecretField label={fieldLabel(section.name, field.name)} name="value_{field.name}" set={field.set} status={secretStatus(field)} disabled={!canManage} />
				{:else if field.kind === 'choice'}
					<Select
						label={fieldLabel(section.name, field.name)}
						name="value_{field.name}"
						value={field.source === 'saved' ? (field.value ?? '') : ''}
						options={[
							{
								value: '',
								label: field.source === 'environment' && field.value ? m.admin_config_env_value({ value: field.value }) : m.admin_config_choice_default(),
							},
							...(field.choices ?? []).map((choice) => ({ value: choice, label: choice })),
						]}
						helper={source(field)}
						mono
						disabled={!canManage}
					/>
				{:else}
					<TextField
						label={fieldLabel(section.name, field.name)}
						name="value_{field.name}"
						value={field.source === 'saved' ? (field.value ?? '') : ''}
						placeholder={field.source === 'environment' ? (field.value ?? undefined) : undefined}
						helper={source(field)}
						mono={field.kind !== 'text'}
						disabled={!canManage}
						autocomplete="off"
					/>
				{/if}
			{/each}
		</div>

		{#if feedback}
			<Notice
				kind={feedback.ok ? 'success' : 'error'}
				text={feedback.ok ? m.admin_config_saved() : m.admin_config_save_failed()}
				detail={!feedback.ok ? feedback.detail : undefined}
			/>
		{/if}

		{#if status}
			<div role="region" aria-label={m.admin_cfg_relay_dev_title()} class="flex flex-col gap-3 border-t border-border pt-4">
				<div class="flex flex-col gap-3 rounded-sm border border-border bg-surface p-3 sm:flex-row sm:items-start sm:justify-between">
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<div class="flex flex-wrap items-center gap-2">
							<span class="text-ui font-medium text-text">{m.admin_cfg_relay_dev_title()}</span>
							<Status kind={statusKind} label={statusLabel} small />
						</div>
						<p class="text-caption text-text-2">{m.admin_cfg_relay_dev_desc()}</p>

						{#if status.state === 'ready' || status.state === 'creating' || status.state === 'failed'}
							<dl class="mt-2 grid gap-x-6 gap-y-1 text-caption sm:grid-cols-2">
								{#if status.url}
									<div class="min-w-0">
										<dt class="text-text-3">{m.admin_cfg_relay_dev_url_label()}</dt>
										<dd class="truncate font-mono text-text" title={status.url}>{status.url}</dd>
									</div>
								{/if}
								<div class="min-w-0">
									<dt class="text-text-3">{m.admin_cfg_relay_dev_app_label()}</dt>
									<dd class="truncate font-mono text-text">{status.shipyard_org}/{status.shipyard_app}</dd>
								</div>
								{#if status.version}
									<div class="min-w-0">
										<dt class="text-text-3">{m.admin_cfg_relay_dev_version_label()}</dt>
										<dd class="truncate font-mono text-text">{status.version}</dd>
									</div>
								{/if}
								{#if status.step}
									<div class="min-w-0">
										<dt class="text-text-3">{m.admin_cfg_relay_dev_step_label()}</dt>
										<dd class="text-text">{status.step}</dd>
									</div>
								{/if}
							</dl>
						{/if}
					</div>

					{#if canManage}
						<Button
							label={provisionLabel}
							variant={status.state === 'ready' ? 'secondary' : 'primary'}
							iconStart={Server}
							disabled={!status.can_provision || status.state === 'creating'}
							onclick={(event) => {
								const owner = (event.currentTarget as HTMLElement).closest('form');
								owner?.requestSubmit(owner.querySelector<HTMLButtonElement>('button[data-provision-relay-dev]'));
							}}
						/>
					{/if}
				</div>

				{#if !status.shipyard_configured}
					<Notice kind="info" text={m.admin_cfg_relay_dev_needs_shipyard()} />
				{:else if !status.images_configured}
					<Notice kind="info" text={m.admin_cfg_relay_dev_needs_images()} />
				{/if}

				{#if status.state === 'failed' && status.error}
					<Notice kind="error" text={m.admin_cfg_relay_dev_status_failed()} detail={status.error} />
				{/if}

				{#if provisionFeedback}
					<Notice
						kind={provisionFeedback.ok ? 'success' : 'error'}
						text={provisionFeedback.ok ? m.admin_cfg_relay_dev_started() : m.admin_cfg_relay_dev_failed()}
						detail={!provisionFeedback.ok ? provisionFeedback.detail : undefined}
					/>
				{/if}
			</div>
		{/if}

		<SharedProductionRelay {canManage} />

		<button type="submit" formaction="?/provisionRelayDev" data-provision-relay-dev hidden tabindex="-1" aria-hidden="true"></button>
	</FormSection>
</form>
